//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x5c0aa6 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c0aa6(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C0AA6, 0);
        let mut pc = 0x5C0AA6u32;
        loop {
            match pc {
            0x5C0AA6 => {
                ecx = self.m.r32(esp.wrapping_add(4));
                eax = self.m.r32(0x695018);
                self.m.w32(0x695018, (ecx));
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c0aed (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c0aed(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C0AED, 0);
        let mut pc = 0x5C0AEDu32;
        loop {
            match pc {
            0x5C0AED => {
                fl_a = self.m.r32(ecx.wrapping_add(4)); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5C0AFA; continue; }
                pc = 0x5C0AF3;
                continue;
            }
            0x5C0AF3 => {
                eax = self.m.r32(ecx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(eax.wrapping_add(4));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C0AFA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C0AFA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C0AED, 0x5C0AFA);
                pc = 0x5C0AFA;
                continue;
            }
            0x5C0AFA => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c0bad (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c0bad(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C0BAD, 0);
        let mut pc = 0x5C0BADu32;
        loop {
            match pc {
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
                self.m.ctx = (0x5C0BAD, 0x5C0BC6);
                return Err(Gap::Insn(0x5C0BC6));
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c0bc7 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c0bc7(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C0BC7, 0);
        let mut pc = 0x5C0BC7u32;
        loop {
            match pc {
            0x5C0BC7 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6800B0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(4), (0x695218));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C0BE0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8c87(&mut r) { self.gen_bt.push(0x5C0BE0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C0BC7, 0x5C0BE0);
                return Err(Gap::Insn(0x5C0BE0));
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c0be1 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c0be1(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C0BE1, 0);
        let mut pc = 0x5C0BE1u32;
        loop {
            match pc {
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
                self.m.ctx = (0x5C0BE1, 0x5C0BFA);
                return Err(Gap::Insn(0x5C0BFA));
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c0bfb (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c0bfb(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C0BFB, 0);
        let mut pc = 0x5C0BFBu32;
        loop {
            match pc {
            0x5C0BFB => {
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x6099D3;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C0C07);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d957a(&mut r) { self.gen_bt.push(0x5C0C07); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C0BFB, 0x5C0C07);
                { let v = 0x104; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C0C11);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ccfbd(&mut r) { self.gen_bt.push(0x5C0C11); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C0BFB, 0x5C0C11);
                ecx = eax;
                self.m.w32(ebp.wrapping_sub(0x10), (ecx));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = eax;
                self.m.w32(ebp.wrapping_sub(4), (eax));
                if fl_a == fl_b { pc = 0x5C0C24; continue; }
                pc = 0x5C0C1F;
                continue;
            }
            0x5C0C1F => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C0C24);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c7d41(&mut r) { self.gen_bt.push(0x5C0C24); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C0BFB, 0x5C0C24);
                pc = 0x5C0C24;
                continue;
            }
            0x5C0C24 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C0C29);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9619(&mut r) { self.gen_bt.push(0x5C0C29); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C0BFB, 0x5C0C29);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c0c49 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c0c49(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C0C49, 0);
        let mut pc = 0x5C0C49u32;
        loop {
            match pc {
            0x5C0C49 => {
                eax = ecx;
                self.m.w32(eax.wrapping_add(4), (1));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c0d08 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c0d08(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C0D08, 0);
        let mut pc = 0x5C0D08u32;
        loop {
            match pc {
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
                self.m.ctx = (0x5C0D08, 0x5C0BFA);
                return Err(Gap::Insn(0x5C0BFA));
            }
            0x5C0D08 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A3DC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C0D10);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C0D10); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C0D08, 0x5C0D10);
                { let v = 0x5C0BFB; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x6B1B7C;
                edi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C0D21);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cd543(&mut r) { self.gen_bt.push(0x5C0D21); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C0D08, 0x5C0D21);
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5C0D2C; continue; }
                pc = 0x5C0D27;
                continue;
            }
            0x5C0D27 => {
                pc = 0x5C0BE1;
                continue;
            }
            0x5C0D2C => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A2F4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C0D33);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C0D33); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C0D08, 0x5C0D33);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi.wrapping_add(0x10);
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

    /// WA 0x5c0d39 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c0d39(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C0D39, 0);
        let mut pc = 0x5C0D39u32;
        loop {
            match pc {
            0x5C0D39 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                { let v = (self.m.r32(esi.wrapping_add(4)) & 0); self.m.w32(esi.wrapping_add(4), v); }
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C0D45);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0d08(&mut r) { self.gen_bt.push(0x5C0D45); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C0D39, 0x5C0D45);
                ecx = self.m.r32(eax);
                self.m.w32(esi, (ecx));
                self.m.w32(eax, (esi));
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

    /// WA 0x5c0d4f (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c0d4f(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C0D4F, 0);
        let mut pc = 0x5C0D4Fu32;
        loop {
            match pc {
            0x5C0D4F => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C0D56);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0d08(&mut r) { self.gen_bt.push(0x5C0D56); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C0D4F, 0x5C0D56);
                edi = eax;
                esi = self.m.r32(edi);
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5C0D6E; continue; }
                pc = 0x5C0D5E;
                continue;
            }
            0x5C0D5E => {
                ecx = self.m.r32(esi.wrapping_add(4));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5C0D6A; continue; }
                pc = 0x5C0D65;
                continue;
            }
            0x5C0D65 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C0D6A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0aed(&mut r) { self.gen_bt.push(0x5C0D6A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C0D4F, 0x5C0D6A);
                pc = 0x5C0D6A;
                continue;
            }
            0x5C0D6A => {
                eax = self.m.r32(esi);
                self.m.w32(edi, (eax));
                pc = 0x5C0D6E;
                continue;
            }
            0x5C0D6E => {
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

    /// WA 0x5c0e02 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c0e02(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C0E02, 0);
        let mut pc = 0x5C0E02u32;
        loop {
            match pc {
            0x5C0E02 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C0E0A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0c49(&mut r) { self.gen_bt.push(0x5C0E0A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C0E02, 0x5C0E0A);
                { let v = (self.m.r32(esi.wrapping_add(8)) & 0); self.m.w32(esi.wrapping_add(8), v); }
                fl_a = self.m.r32(esi.wrapping_add(8)); fl_b = 0;
                self.m.w32(esi, (0x61C2FC));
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

    /// WA 0x5c0e18 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c0e18(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C0E18, 0);
        let mut pc = 0x5C0E18u32;
        loop {
            match pc {
            0x5C0E18 => {
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x6099F7;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C0E24);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d957a(&mut r) { self.gen_bt.push(0x5C0E24); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C0E18, 0x5C0E24);
                { let v = 0xC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C0E2B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ab8(&mut r) { self.gen_bt.push(0x5C0E2B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C0E18, 0x5C0E2B);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = eax;
                self.m.w32(ebp.wrapping_sub(0x10), (ecx));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = eax;
                self.m.w32(ebp.wrapping_sub(4), (eax));
                if fl_a == fl_b { pc = 0x5C0E3F; continue; }
                pc = 0x5C0E3A;
                continue;
            }
            0x5C0E3A => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C0E3F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0e02(&mut r) { self.gen_bt.push(0x5C0E3F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C0E18, 0x5C0E3F);
                pc = 0x5C0E3F;
                continue;
            }
            0x5C0E3F => {
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = (self.m.r32(ebp.wrapping_sub(4)) | 0xFFFFFFFF); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                self.m.w32(eax.wrapping_add(8), (ecx));
                self.m.w32(ebp.wrapping_add(8), (eax));
                { let v = 0x680138; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_add(8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C0E5A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8c87(&mut r) { self.gen_bt.push(0x5C0E5A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C0E18, 0x5C0E5A);
                return Err(Gap::Insn(0x5C0E5A));
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c0f07 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c0f07(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C0F07, 0);
        let mut pc = 0x5C0F07u32;
        loop {
            match pc {
            0x5C0F07 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x98;
                esp = esp.wrapping_sub(0x98);
                eax = self.m.r32(0x696330);
                eax = eax ^ ebp;
                fl_a = eax; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(4), (eax));
                { let v = 0x90; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x94);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C0F2D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5C0F2D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C0F07, 0x5C0F2D);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                eax = ebp.wrapping_sub(0x98);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(0x98), (0x94));
                let tgt = self.m.r32(0x61A2F8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C0F47);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C0F47); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C0F07, 0x5C0F47);
                ecx = self.m.r32(ebp.wrapping_sub(4));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_sub(0x88)); fl_b = 2;
                eax = (eax & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                ecx = ecx ^ ebp;
                fl_a = ecx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C0F5D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d956b(&mut r) { self.gen_bt.push(0x5C0F5D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C0F07, 0x5C0F5D);
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c0f61 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c0f61(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C0F61, 0);
        let mut pc = 0x5C0F61u32;
        loop {
            match pc {
            0x5C0F61 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(0x6B19D4); fl_b = ebx;
                if fl_a == fl_b { pc = 0x5C0F79; continue; }
                pc = 0x5C0F6C;
                continue;
            }
            0x5C0F6C => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(0x6B19C8); fl_b = ebx;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5C0F79 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C0F80);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0f07(&mut r) { self.gen_bt.push(0x5C0F80); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C0F61, 0x5C0F80);
                { let v = 0x61C420; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(0x6B19D8, (eax));
                let tgt = self.m.r32(0x61A2E0);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C0F90);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C0F90); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C0F61, 0x5C0F90);
                edi = eax;
                fl_a = edi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5C1028; continue; }
                pc = 0x5C0F9A;
                continue;
            }
            0x5C0F9A => {
                esi = self.m.r32(0x61A2E4);
                { let v = 0x61C40C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C0FA8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C0FA8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C0F61, 0x5C0FA8);
                fl_a = eax; fl_b = ebx;
                self.m.w32(0x6B19B8, (eax));
                if fl_a == fl_b { pc = 0x5C1028; continue; }
                pc = 0x5C0FB1;
                continue;
            }
            0x5C0FB1 => {
                { let v = 0x61C3F8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C0FB9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C0FB9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C0F61, 0x5C0FB9);
                fl_a = eax; fl_b = ebx;
                self.m.w32(0x6B19BC, (eax));
                if fl_a == fl_b { pc = 0x5C1028; continue; }
                pc = 0x5C0FC2;
                continue;
            }
            0x5C0FC2 => {
                { let v = 0x66AF10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C0FCA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C0FCA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C0F61, 0x5C0FCA);
                fl_a = eax; fl_b = ebx;
                self.m.w32(0x6B19C0, (eax));
                if fl_a == fl_b { pc = 0x5C1028; continue; }
                pc = 0x5C0FD3;
                continue;
            }
            0x5C0FD3 => {
                { let v = 0x61C3E4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C0FDB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C0FDB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C0F61, 0x5C0FDB);
                fl_a = eax; fl_b = ebx;
                self.m.w32(0x6B19C4, (eax));
                if fl_a == fl_b { pc = 0x5C1028; continue; }
                pc = 0x5C0FE4;
                continue;
            }
            0x5C0FE4 => {
                { let v = 0x61C3D0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C0FEC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C0FEC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C0F61, 0x5C0FEC);
                fl_a = eax; fl_b = ebx;
                self.m.w32(0x6B19CC, (eax));
                if fl_a == fl_b { pc = 0x5C1028; continue; }
                pc = 0x5C0FF5;
                continue;
            }
            0x5C0FF5 => {
                { let v = 0x61B794; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C0FFD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C0FFD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C0F61, 0x5C0FFD);
                fl_a = eax; fl_b = ebx;
                self.m.w32(0x6B19C8, (eax));
                if fl_a == fl_b { pc = 0x5C1028; continue; }
                pc = 0x5C1006;
                continue;
            }
            0x5C1006 => {
                { let v = 0x61C3BC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C100E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C100E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C0F61, 0x5C100E);
                fl_a = eax; fl_b = ebx;
                self.m.w32(0x6B19D0, (eax));
                if fl_a == fl_b { pc = 0x5C1028; continue; }
                pc = 0x5C1017;
                continue;
            }
            0x5C1017 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x5C101A;
                continue;
            }
            0x5C101A => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(0x6B19D4, (1));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5C1028 => {
                self.m.w32(0x6B19B8, (ebx));
                self.m.w32(0x6B19BC, (ebx));
                self.m.w32(0x6B19C0, (ebx));
                self.m.w32(0x6B19C4, (ebx));
                self.m.w32(0x6B19C8, (ebx));
                self.m.w32(0x6B19CC, (ebx));
                self.m.w32(0x6B19D0, (ebx));
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C101A;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c1056 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c1056(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C1056, 0);
        let mut pc = 0x5C1056u32;
        loop {
            match pc {
            0x5C1056 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C105B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0f61(&mut r) { self.gen_bt.push(0x5C105B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1056, 0x5C105B);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C1065; continue; }
                pc = 0x5C105F;
                continue;
            }
            0x5C105F => {
                pc = self.m.r32(0x6B19C0);
                continue;
            }
            0x5C1065 => {
                fl_a = (((self.m.r8(esp.wrapping_add(8)) as u32) & 3) & 0xFF); fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != 0 { pc = 0x5C1098; continue; }
                pc = 0x5C106E;
                continue;
            }
            0x5C106E => {
                esi = self.m.r32(esp.wrapping_add(0xC));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(8)); fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5C1094; continue; }
                pc = 0x5C1079;
                continue;
            }
            0x5C1079 => {
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5C1094; continue; }
                pc = 0x5C107E;
                continue;
            }
            0x5C107E => {
                edi = self.m.r32(0x61A5F8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1087);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C1087); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1056, 0x5C1087);
                fl_a = self.m.r32(esi); fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5C1094; continue; }
                pc = 0x5C108B;
                continue;
            }
            0x5C108B => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C108F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C108F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1056, 0x5C108F);
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5C1098; continue; }
                pc = 0x5C1094;
                continue;
            }
            0x5C1094 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C109D;
                continue;
            }
            0x5C1098 => {
                eax = 0x12340042;
                pc = 0x5C109D;
                continue;
            }
            0x5C109D => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c10a2 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c10a2(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C10A2, 0);
        let mut pc = 0x5C10A2u32;
        loop {
            match pc {
            0x5C10A2 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x2C;
                esp = esp.wrapping_sub(0x2C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C10AD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0f61(&mut r) { self.gen_bt.push(0x5C10AD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C10A2, 0x5C10AD);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C10BF; continue; }
                pc = 0x5C10B1;
                continue;
            }
            0x5C10B1 => {
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x6B19BC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C10BD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C10BD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C10A2, 0x5C10BD);
                pc = 0x5C1109;
                continue;
            }
            0x5C10BF => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0xC)) as u32) & 3) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5C10CC; continue; }
                pc = 0x5C10C5;
                continue;
            }
            0x5C10C5 => {
                eax = 0x12340042;
                pc = 0x5C1109;
                continue;
            }
            0x5C10CC => {
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A568);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C10D5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C10D5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C10A2, 0x5C10D5);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C10E8; continue; }
                pc = 0x5C10D9;
                continue;
            }
            0x5C10D9 => {
                eax = ebp.wrapping_sub(0x2C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A470);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C10E6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C10E6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C10A2, 0x5C10E6);
                pc = 0x5C10F5;
                continue;
            }
            0x5C10E8 => {
                eax = ebp.wrapping_sub(0x10);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A620);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C10F5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C10F5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C10A2, 0x5C10F5);
                pc = 0x5C10F5;
                continue;
            }
            0x5C10F5 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C1107; continue; }
                pc = 0x5C10F9;
                continue;
            }
            0x5C10F9 => {
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x10);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1105);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c1056(&mut r) { self.gen_bt.push(0x5C1105); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C10A2, 0x5C1105);
                pc = 0x5C1109;
                continue;
            }
            0x5C1107 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C1109;
                continue;
            }
            0x5C1109 => {
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c110d (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c110d(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C110D, 0);
        let mut pc = 0x5C110Du32;
        loop {
            match pc {
            0x5C110D => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1118);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0f61(&mut r) { self.gen_bt.push(0x5C1118); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C110D, 0x5C1118);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C112A; continue; }
                pc = 0x5C111C;
                continue;
            }
            0x5C111C => {
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x6B19C8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1128);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C1128); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C110D, 0x5C1128);
                pc = 0x5C11A2;
                continue;
            }
            0x5C112A => {
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = 0x12340042;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x5C119E; continue; }
                pc = 0x5C1135;
                continue;
            }
            0x5C1135 => {
                ebx = self.m.r32(ebp.wrapping_add(0xC));
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebx; fl_b = esi;
                if fl_a == fl_b { pc = 0x5C119E; continue; }
                pc = 0x5C113E;
                continue;
            }
            0x5C113E => {
                fl_a = self.m.r32(ebx); fl_b = 0x28;
                if fl_a < fl_b { pc = 0x5C119E; continue; }
                pc = 0x5C1143;
                continue;
            }
            0x5C1143 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x10);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x30; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A64C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1151);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C1151); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C110D, 0x5C1151);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C119E; continue; }
                pc = 0x5C1155;
                continue;
            }
            0x5C1155 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebx.wrapping_add(4), (esi));
                self.m.w32(ebx.wrapping_add(8), (esi));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(0x61A5F8);
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1165);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C1165); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C110D, 0x5C1165);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebx.wrapping_add(0xC), (eax));
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C116C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C116C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C110D, 0x5C116C);
                edi = ebx.wrapping_add(0x14);
                esi = ebp.wrapping_sub(0x10);
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                esi = 0;
                fl_a = 0; fl_b = 0;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                fl_a = self.m.r32(ebx); fl_b = 0x48;
                self.m.w32(ebx.wrapping_add(0x10), (eax));
                self.m.w32(ebx.wrapping_add(0x24), (esi));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a < fl_b { pc = 0x5C119A; continue; }
                pc = 0x5C1185;
                continue;
            }
            0x5C1185 => {
                { let v = 0x1F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x61C314; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x28;
                ebx = ebx.wrapping_add(0x28);
                fl_a = ebx; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1197);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d224a(&mut r) { self.gen_bt.push(0x5C1197); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C110D, 0x5C1197);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x5C119A;
                continue;
            }
            0x5C119A => {
                eax = esi;
                pc = 0x5C11A0;
                continue;
            }
            0x5C119E => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C11A0;
                continue;
            }
            0x5C11A0 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5C11A2;
                continue;
            }
            0x5C11A2 => {
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c17d2 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c17d2(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C17D2, 0);
        let mut pc = 0x5C17D2u32;
        loop {
            match pc {
            0x5C17D2 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C17DA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c68cc(&mut r) { self.gen_bt.push(0x5C17DA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C17D2, 0x5C17DA);
                eax = self.m.r32(esp.wrapping_add(8));
                self.m.w32(esi, (0x61C694));
                self.m.w32(esi.wrapping_add(0x30), (0x61C604));
                self.m.w32(esi.wrapping_add(0x34), (0x61C678));
                self.m.w32(esi.wrapping_add(0x20), (eax));
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w8(esi.wrapping_add(0x24), ((eax & 0xFF)) as u8);
                self.m.w32(esi.wrapping_add(0x2C), (eax));
                self.m.w32(esi.wrapping_add(0x38), (eax));
                self.m.w32(esi.wrapping_add(0x3C), (eax));
                self.m.w32(esi.wrapping_add(0x40), (eax));
                self.m.w32(esi.wrapping_add(0x44), (eax));
                self.m.w32(esi.wrapping_add(0x48), (eax));
                self.m.w32(esi.wrapping_add(0x4C), (eax));
                self.m.w32(esi.wrapping_add(0x50), (eax));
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

    /// WA 0x5c1818 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c1818(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C1818, 0);
        let mut pc = 0x5C1818u32;
        loop {
            match pc {
            0x5C1818 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A650);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1827);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C1827); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1818, 0x5C1827);
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                ecx = !ecx;
                ecx = ecx & eax;
                fl_a = ecx; fl_b = 0;
                ecx = ecx | self.m.r32(ebp.wrapping_add(0x14));
                fl_a = ecx; fl_b = 0;
                fl_a = eax; fl_b = ecx;
                if fl_a != fl_b { pc = 0x5C1839; continue; }
                pc = 0x5C1835;
                continue;
            }
            0x5C1835 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C1864;
                continue;
            }
            0x5C1839 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A654);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1846);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C1846); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1818, 0x5C1846);
                eax = self.m.r32(ebp.wrapping_add(0x18));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = ecx;
                if fl_a == fl_b { pc = 0x5C1861; continue; }
                pc = 0x5C184F;
                continue;
            }
            0x5C184F => {
                eax = eax | 0x17;
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A550);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1861);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C1861); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1818, 0x5C1861);
                pc = 0x5C1861;
                continue;
            }
            0x5C1861 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x5C1864;
                continue;
            }
            0x5C1864 => {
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

    /// WA 0x5c1882 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c1882(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C1882, 0);
        let mut pc = 0x5C1882u32;
        loop {
            match pc {
            0x5C1882 => {
                { let v = self.m.r32(esp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xFFFFFFEC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1899);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c1818(&mut r) { self.gen_bt.push(0x5C1899); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1882, 0x5C1899);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c189c (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c189c(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C189C, 0);
        let mut pc = 0x5C189Cu32;
        loop {
            match pc {
            0x5C189C => {
                fl_a = self.m.r32(ecx.wrapping_add(0x20)); fl_b = 0;
                eax = self.m.r32(ecx);
                if fl_a == fl_b { pc = 0x5C18A7; continue; }
                pc = 0x5C18A4;
                continue;
            }
            0x5C18A4 => {
                pc = self.m.r32(eax.wrapping_add(0x60));
                continue;
            }
            0x5C18A7 => {
                pc = self.m.r32(eax.wrapping_add(0x114));
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c18ad (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c18ad(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C18AD, 0);
        let mut pc = 0x5C18ADu32;
        loop {
            match pc {
            0x5C18AD => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi.wrapping_add(0x40));
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C18DC; continue; }
                pc = 0x5C18BA;
                continue;
            }
            0x5C18BA => {
                eax = self.m.r32(esi);
                let tgt = self.m.r32(eax.wrapping_add(0xF0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C18C2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C18C2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C18AD, 0x5C18C2);
                eax = self.m.r32(eax);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C18DC; continue; }
                pc = 0x5C18C8;
                continue;
            }
            0x5C18C8 => {
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A438);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C18DA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C18DA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C18AD, 0x5C18DA);
                pc = 0x5C18EF;
                continue;
            }
            0x5C18DC => {
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A490);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C18EF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C18EF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C18AD, 0x5C18EF);
                pc = 0x5C18EF;
                continue;
            }
            0x5C18EF => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c18f4 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c18f4(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C18F4, 0);
        let mut pc = 0x5C18F4u32;
        loop {
            match pc {
            0x5C18F4 => {
                eax = ecx.wrapping_add(0x40);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c18f8 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c18f8(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C18F8, 0);
        let mut pc = 0x5C18F8u32;
        loop {
            match pc {
            0x5C18F8 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1900);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x5C1900); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C18F8, 0x5C1900);
                eax = self.m.r32(eax.wrapping_add(0x38));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C190E; continue; }
                pc = 0x5C1907;
                continue;
            }
            0x5C1907 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C190E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C190E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C18F8, 0x5C190E);
                pc = 0x5C190E;
                continue;
            }
            0x5C190E => {
                eax = 0;
                fl_a = 0; fl_b = 0;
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

    /// WA 0x5c1914 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c1914(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C1914, 0);
        let mut pc = 0x5C1914u32;
        loop {
            match pc {
            0x5C1914 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ecx;
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebx.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1929);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cdbc5(&mut r) { self.gen_bt.push(0x5C1929); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1914, 0x5C1929);
                edi = eax;
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x5C197D; continue; }
                pc = 0x5C192F;
                continue;
            }
            0x5C192F => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A494);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1937);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C1937); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1914, 0x5C1937);
                esi = self.m.r32(ebp.wrapping_add(0x10));
                fl_a = esi & esi; fl_b = 0;
                eax = (eax & 0xFFFF);
                self.m.w32(ebp.wrapping_add(0xC), (eax));
                if fl_a == 0 { pc = 0x5C1977; continue; }
                pc = 0x5C1944;
                continue;
            }
            0x5C1944 => {
                fl_a = self.m.r32(esi); fl_b = 0x28;
                if fl_a < fl_b { pc = 0x5C1977; continue; }
                pc = 0x5C1949;
                continue;
            }
            0x5C1949 => {
                eax = self.m.r32(ebx.wrapping_add(0x20));
                { let v = (self.m.r32(esi.wrapping_add(4)) | 1); self.m.w32(esi.wrapping_add(4), v); }
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = 0;
                { let v = (self.m.r32(esi.wrapping_add(0x24)) | 0xFFFFFFFF); self.m.w32(esi.wrapping_add(0x24), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x24)); fl_b = 0;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x87; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(8), (eax));
                self.m.w32(esi.wrapping_add(0xC), (edi));
                let tgt = self.m.r32(0x61A65C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C196A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C196A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1914, 0x5C196A);
                fl_a = (((eax & 0xFFFF) & 0x2000) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5C1977; continue; }
                pc = 0x5C1970;
                continue;
            }
            0x5C1970 => {
                { let v = (self.m.r32(esi.wrapping_add(4)) | 0x80000002); self.m.w32(esi.wrapping_add(4), v); }
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = 0;
                pc = 0x5C1977;
                continue;
            }
            0x5C1977 => {
                eax = self.m.r32(ebp.wrapping_add(0xC));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5C1980;
                continue;
            }
            0x5C197D => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5C1980;
                continue;
            }
            0x5C1980 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c199d (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c199d(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C199D, 0);
        let mut pc = 0x5C199Du32;
        loop {
            match pc {
            0x5C199D => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ebp.wrapping_add(8));
                eax = self.m.r32(ebp.wrapping_add(0xC));
                edx = self.m.r32(ebp.wrapping_add(0x10));
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                pc = 0x5C19AD;
                continue;
            }
            0x5C19AD => {
                fl_a = self.m.r32(ebx.wrapping_add(0x10)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5C19D0; continue; }
                pc = 0x5C19B3;
                continue;
            }
            0x5C19B3 => {
                fl_a = eax; fl_b = self.m.r32(ebx);
                if fl_a == fl_b { pc = 0x5C19BC; continue; }
                pc = 0x5C19B7;
                continue;
            }
            0x5C19B7 => {
                let addo = 0x18;
                ebx = ebx.wrapping_add(0x18);
                fl_a = ebx; fl_b = addo;
                pc = 0x5C19AD;
                continue;
            }
            0x5C19BC => {
                fl_a = edx; fl_b = self.m.r32(ebx.wrapping_add(4));
                if fl_a != fl_b { pc = 0x5C19B7; continue; }
                pc = 0x5C19C1;
                continue;
            }
            0x5C19C1 => {
                fl_a = ecx; fl_b = self.m.r32(ebx.wrapping_add(8));
                if fl_a < fl_b { pc = 0x5C19B7; continue; }
                pc = 0x5C19C6;
                continue;
            }
            0x5C19C6 => {
                fl_a = ecx; fl_b = self.m.r32(ebx.wrapping_add(0xC));
                if fl_a > fl_b { pc = 0x5C19B7; continue; }
                pc = 0x5C19CB;
                continue;
            }
            0x5C19CB => {
                self.m.w32(ebp.wrapping_add(8), (ebx));
                pc = 0x5C19D5;
                continue;
            }
            0x5C19D0 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ebp.wrapping_add(8), (eax));
                pc = 0x5C19D5;
                continue;
            }
            0x5C19D5 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x5c19dd (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c19dd(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C19DD, 0);
        let mut pc = 0x5C19DDu32;
        loop {
            match pc {
            0x5C19DD => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi);
                ecx = ebp.wrapping_sub(4);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(eax.wrapping_add(0x10C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C19FF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C19FF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C19DD, 0x5C19FF);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C1A19; continue; }
                pc = 0x5C1A03;
                continue;
            }
            0x5C1A03 => {
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi);
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(eax.wrapping_add(0x110));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1A16);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C1A16); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C19DD, 0x5C1A16);
                self.m.w32(ebp.wrapping_sub(4), (eax));
                pc = 0x5C1A19;
                continue;
            }
            0x5C1A19 => {
                eax = self.m.r32(ebp.wrapping_sub(4));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c1a21 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c1a21(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C1A21, 0);
        let mut pc = 0x5C1A21u32;
        loop {
            match pc {
            0x5C1A21 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1A29);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c6884(&mut r) { self.gen_bt.push(0x5C1A29); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1A21, 0x5C1A29);
                self.m.w32(esi, (0x61C7CC));
                self.m.w32(esi.wrapping_add(0x28), (1));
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

    /// WA 0x5c1a4b (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c1a4b(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C1A4B, 0);
        let mut pc = 0x5C1A4Bu32;
        loop {
            match pc {
            0x5C1A4B => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1A53);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c6336(&mut r) { self.gen_bt.push(0x5C1A53); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1A4B, 0x5C1A53);
                fl_a = self.m.r32(esp.wrapping_add(0xC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5C1A5F; continue; }
                pc = 0x5C1A5A;
                continue;
            }
            0x5C1A5A => {
                eax = eax & 0xFFFFFDFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5C1A5F;
                continue;
            }
            0x5C1A5F => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1A69);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c631c(&mut r) { self.gen_bt.push(0x5C1A69); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1A4B, 0x5C1A69);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A468);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1A74);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C1A74); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1A4B, 0x5C1A74);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c1a78 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c1a78(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C1A78, 0);
        let mut pc = 0x5C1A78u32;
        loop {
            match pc {
            0x5C1A78 => {
                eax = 0x61C398;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c1ad5 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c1ad5(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C1AD5, 0);
        let mut pc = 0x5C1AD5u32;
        loop {
            match pc {
            0x5C1AD5 => {
                eax = ecx.wrapping_add(0x28);
                fl_a = self.m.r32(eax); fl_b = 0;
                if fl_a != fl_b { pc = 0x5C1AF1; continue; }
                pc = 0x5C1ADD;
                continue;
            }
            0x5C1ADD => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x61C7DC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xFFFFFFFC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ecx.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1AED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_60503c(&mut r) { self.gen_bt.push(0x5C1AED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1AD5, 0x5C1AED);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x5C1AF3; continue; }
                pc = 0x5C1AF1;
                continue;
            }
            0x5C1AF1 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C1AF3;
                continue;
            }
            0x5C1AF3 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c1af4 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c1af4(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C1AF4, 0);
        let mut pc = 0x5C1AF4u32;
        loop {
            match pc {
            0x5C1AF4 => {
                eax = self.m.r32(ecx.wrapping_add(0x28));
                { let v = self.m.r32(esp.wrapping_add(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(ecx.wrapping_add(0x1C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1B01);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C1B01); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1AF4, 0x5C1B01);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c1b04 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c1b04(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C1B04, 0);
        let mut pc = 0x5C1B04u32;
        loop {
            match pc {
            0x5C1B04 => {
                eax = self.m.r32(ecx.wrapping_add(0x28));
                { let v = self.m.r32(esp.wrapping_add(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(ecx.wrapping_add(0x20));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1B11);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C1B11); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1B04, 0x5C1B11);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c1b14 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c1b14(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C1B14, 0);
        let mut pc = 0x5C1B14u32;
        loop {
            match pc {
            0x5C1B14 => {
                eax = self.m.r32(ecx.wrapping_add(0x28));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                edi = esp;
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                let tgt = self.m.r32(ecx.wrapping_add(0x24));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1B30);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C1B30); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1B14, 0x5C1B30);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c1b35 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c1b35(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C1B35, 0);
        let mut pc = 0x5C1B35u32;
        loop {
            match pc {
            0x5C1B35 => {
                eax = self.m.r32(ecx.wrapping_add(0x28));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                edi = esp;
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                let tgt = self.m.r32(ecx.wrapping_add(0x28));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1B51);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C1B51); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1B35, 0x5C1B51);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c1b56 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c1b56(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C1B56, 0);
        let mut pc = 0x5C1B56u32;
        loop {
            match pc {
            0x5C1B56 => {
                eax = self.m.r32(ecx.wrapping_add(0x28));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                edi = esp;
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                let tgt = self.m.r32(ecx.wrapping_add(0x2C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1B72);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C1B72); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1B56, 0x5C1B72);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c1b77 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c1b77(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C1B77, 0);
        let mut pc = 0x5C1B77u32;
        loop {
            match pc {
            0x5C1B77 => {
                eax = self.m.r32(ecx.wrapping_add(0x28));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                edi = esp;
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                let tgt = self.m.r32(ecx.wrapping_add(0x30));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1B93);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C1B93); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1B77, 0x5C1B93);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c1b98 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c1b98(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C1B98, 0);
        let mut pc = 0x5C1B98u32;
        loop {
            match pc {
            0x5C1B98 => {
                eax = self.m.r32(ecx.wrapping_add(0x28));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                edi = esp;
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                let tgt = self.m.r32(ecx.wrapping_add(0x34));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1BB4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C1BB4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1B98, 0x5C1BB4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c1bb9 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c1bb9(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C1BB9, 0);
        let mut pc = 0x5C1BB9u32;
        loop {
            match pc {
            0x5C1BB9 => {
                eax = self.m.r32(ecx.wrapping_add(0x28));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                edi = esp;
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                let tgt = self.m.r32(ecx.wrapping_add(0x38));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1BD5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C1BD5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1BB9, 0x5C1BD5);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c1bda (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c1bda(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C1BDA, 0);
        let mut pc = 0x5C1BDAu32;
        loop {
            match pc {
            0x5C1BDA => {
                eax = self.m.r32(ecx.wrapping_add(0x28));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                edi = esp;
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                let tgt = self.m.r32(ecx.wrapping_add(0x3C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1BF6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C1BF6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1BDA, 0x5C1BF6);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c1bfb (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c1bfb(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C1BFB, 0);
        let mut pc = 0x5C1BFBu32;
        loop {
            match pc {
            0x5C1BFB => {
                eax = self.m.r32(ecx.wrapping_add(0x28));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax);
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                edi = esp;
                { let v = self.m.r32(esp.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esp.wrapping_add(0x28);
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                let tgt = self.m.r32(ecx.wrapping_add(0x40));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1C1B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C1C1B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1BFB, 0x5C1C1B);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x1C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c1c20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c1c20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C1C20, 0);
        let mut pc = 0x5C1C20u32;
        loop {
            match pc {
            0x5C1C20 => {
                eax = self.m.r32(ecx.wrapping_add(0x28));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                edi = esp;
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                let tgt = self.m.r32(ecx.wrapping_add(0x44));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1C3C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C1C3C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1C20, 0x5C1C3C);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c1c41 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c1c41(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C1C41, 0);
        let mut pc = 0x5C1C41u32;
        loop {
            match pc {
            0x5C1C41 => {
                eax = self.m.r32(ecx.wrapping_add(0x28));
                { let v = self.m.r32(esp.wrapping_add(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(ecx.wrapping_add(0x48));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1C4E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C1C4E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1C41, 0x5C1C4E);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c1c51 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c1c51(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C1C51, 0);
        let mut pc = 0x5C1C51u32;
        loop {
            match pc {
            0x5C1C51 => {
                eax = self.m.r32(ecx.wrapping_add(0x28));
                { let v = self.m.r32(esp.wrapping_add(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(ecx.wrapping_add(0x4C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1C5E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C1C5E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1C51, 0x5C1C5E);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c1c61 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c1c61(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C1C61, 0);
        let mut pc = 0x5C1C61u32;
        loop {
            match pc {
            0x5C1C61 => {
                eax = self.m.r32(ecx.wrapping_add(0x28));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                edi = esp;
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                let tgt = self.m.r32(ecx.wrapping_add(0x50));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1C7D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C1C7D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1C61, 0x5C1C7D);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c1c82 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c1c82(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C1C82, 0);
        let mut pc = 0x5C1C82u32;
        loop {
            match pc {
            0x5C1C82 => {
                eax = self.m.r32(ecx.wrapping_add(0x28));
                ecx = self.m.r32(eax);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                edi = esp;
                { let v = self.m.r32(esp.wrapping_add(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esp.wrapping_add(0x24);
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                let tgt = self.m.r32(ecx.wrapping_add(0x54));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1C9E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C1C9E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1C82, 0x5C1C9E);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c1ca3 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c1ca3(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C1CA3, 0);
        let mut pc = 0x5C1CA3u32;
        loop {
            match pc {
            0x5C1CA3 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                eax = self.m.r32(ecx.wrapping_add(0x28));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                edi = esp;
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebp.wrapping_add(0x18);
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                let tgt = self.m.r32(ecx.wrapping_add(0x58));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1CC9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C1CC9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1CA3, 0x5C1CC9);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x24);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c1ccf (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c1ccf(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C1CCF, 0);
        let mut pc = 0x5C1CCFu32;
        loop {
            match pc {
            0x5C1CCF => {
                eax = self.m.r32(ecx.wrapping_add(0x28));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax);
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                edi = esp;
                { let v = self.m.r32(esp.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esp.wrapping_add(0x28);
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                let tgt = self.m.r32(ecx.wrapping_add(0x5C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1CEF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C1CEF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1CCF, 0x5C1CEF);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x1C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c1cf4 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c1cf4(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C1CF4, 0);
        let mut pc = 0x5C1CF4u32;
        loop {
            match pc {
            0x5C1CF4 => {
                { let v = self.m.r32(esp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ecx.wrapping_add(0x28));
                { let v = self.m.r32(esp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax);
                { let v = self.m.r32(esp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(ecx.wrapping_add(0x60));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1D09);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C1D09); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1CF4, 0x5C1D09);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c1d0c (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c1d0c(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C1D0C, 0);
        let mut pc = 0x5C1D0Cu32;
        loop {
            match pc {
            0x5C1D0C => {
                eax = self.m.r32(ecx.wrapping_add(0x28));
                ecx = self.m.r32(eax);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                edi = esp;
                esi = esp.wrapping_add(0x1C);
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                let tgt = self.m.r32(ecx.wrapping_add(0x64));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1D24);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C1D24); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1D0C, 0x5C1D24);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c1d29 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c1d29(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C1D29, 0);
        let mut pc = 0x5C1D29u32;
        loop {
            match pc {
            0x5C1D29 => {
                eax = self.m.r32(ecx.wrapping_add(0x28));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                edi = esp;
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); }
                let tgt = self.m.r32(ecx.wrapping_add(0x68));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1D45);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C1D45); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1D29, 0x5C1D45);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c1d4a (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c1d4a(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C1D4A, 0);
        let mut pc = 0x5C1D4Au32;
        loop {
            match pc {
            0x5C1D4A => {
                eax = self.m.r32(esp.wrapping_add(4));
                self.m.w32(ecx.wrapping_add(0x2C), (eax));
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c1d63 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c1d63(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C1D63, 0);
        let mut pc = 0x5C1D63u32;
        loop {
            match pc {
            0x5C1D63 => {
                edx = self.m.r32(esp.wrapping_add(4));
                eax = self.m.r32(edx.wrapping_add(4));
                fl_a = eax; fl_b = 0x100;
                if fl_a < fl_b { pc = 0x5C1D78; continue; }
                pc = 0x5C1D71;
                continue;
            }
            0x5C1D71 => {
                fl_a = eax; fl_b = 0x109;
                if fl_a <= fl_b { pc = 0x5C1D86; continue; }
                pc = 0x5C1D78;
                continue;
            }
            0x5C1D78 => {
                fl_a = eax; fl_b = 0x200;
                if fl_a < fl_b { pc = 0x5C1D8E; continue; }
                pc = 0x5C1D7F;
                continue;
            }
            0x5C1D7F => {
                fl_a = eax; fl_b = 0x209;
                if fl_a > fl_b { pc = 0x5C1D8E; continue; }
                pc = 0x5C1D86;
                continue;
            }
            0x5C1D86 => {
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1D8C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c62ea(&mut r) { self.gen_bt.push(0x5C1D8C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1D63, 0x5C1D8C);
                pc = 0x5C1D90;
                continue;
            }
            0x5C1D8E => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C1D90;
                continue;
            }
            0x5C1D90 => {
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c1d93 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c1d93(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C1D93, 0);
        let mut pc = 0x5C1D93u32;
        loop {
            match pc {
            0x5C1D93 => {
                eax = self.m.r32(ecx.wrapping_add(0x3C));
                eax = eax & 0x10;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c1db9 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c1db9(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C1DB9, 0);
        let mut pc = 0x5C1DB9u32;
        loop {
            match pc {
            0x5C1DB9 => {
                eax = self.m.r32(esp.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C1DC6; continue; }
                pc = 0x5C1DC1;
                continue;
            }
            0x5C1DC1 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1DC6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0be1(&mut r) { self.gen_bt.push(0x5C1DC6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1DB9, 0x5C1DC6);
                pc = 0x5C1DC6;
                continue;
            }
            0x5C1DC6 => {
                { let v = (self.m.r32(eax) & 0); self.m.w32(eax, v); }
                fl_a = self.m.r32(eax); fl_b = 0;
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c1dcf (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c1dcf(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C1DCF, 0);
        let mut pc = 0x5C1DCFu32;
        loop {
            match pc {
            0x5C1DCF => {
                eax = self.m.r32(esp.wrapping_add(8));
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C1DDC; continue; }
                pc = 0x5C1DD7;
                continue;
            }
            0x5C1DD7 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1DDC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0be1(&mut r) { self.gen_bt.push(0x5C1DDC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1DCF, 0x5C1DDC);
                pc = 0x5C1DDC;
                continue;
            }
            0x5C1DDC => {
                { let v = (self.m.r32(eax) & 0); self.m.w32(eax, v); }
                fl_a = self.m.r32(eax); fl_b = 0;
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c1deb (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c1deb(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C1DEB, 0);
        let mut pc = 0x5C1DEBu32;
        loop {
            match pc {
            0x5C1DEB => {
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x680178; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1DF7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99ac(&mut r) { self.gen_bt.push(0x5C1DF7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1DEB, 0x5C1DF7);
                esi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x20), (esi));
                eax = ebp.wrapping_sub(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1E05);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x5C1E05); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1DEB, 0x5C1E05);
                { let v = self.m.r32(eax.wrapping_add(0x80)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1E10);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c7bef(&mut r) { self.gen_bt.push(0x5C1E10); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1DEB, 0x5C1E10);
                self.m.w32(ebp.wrapping_sub(0x24), (eax));
                self.m.w32(ebp.wrapping_sub(0x1C), (esi));
                fl_a = eax; fl_b = esi;
                if fl_a != fl_b { pc = 0x5C1E1F; continue; }
                pc = 0x5C1E1A;
                continue;
            }
            0x5C1E1A => {
                eax = (eax & !0xFFFF) | ((0) & 0xFFFF);
                fl_a = 0; fl_b = 0;
                pc = 0x5C1E41;
                continue;
            }
            0x5C1E1F => {
                self.m.w32(ebp.wrapping_sub(4), (esi));
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A448);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1E2B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C1E2B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1DEB, 0x5C1E2B);
                eax = (eax & 0xFFFF);
                self.m.w32(ebp.wrapping_sub(0x1C), (eax));
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFE));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1E3D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c1e47(&mut r) { self.gen_bt.push(0x5C1E3D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1DEB, 0x5C1E3D);
                eax = (eax & !0xFFFF) | (((self.m.r16(ebp.wrapping_sub(0x1C)) as u32)) & 0xFFFF);
                pc = 0x5C1E41;
                continue;
            }
            0x5C1E41 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1E46);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99f1(&mut r) { self.gen_bt.push(0x5C1E46); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1DEB, 0x5C1E46);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c1e47 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c1e47(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C1E47, 0);
        let mut pc = 0x5C1E47u32;
        loop {
            match pc {
            0x5C1E47 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x24)); fl_b = 2;
                if fl_a == fl_b { pc = 0x5C1E7D; continue; }
                pc = 0x5C1E4D;
                continue;
            }
            0x5C1E4D => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r16(ebp.wrapping_sub(0x1C)) as u32)) & 0xFFFF); fl_b = (((eax & 0xFFFF)) & 0xFFFF);
                eax = (eax & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5C1E66; continue; }
                pc = 0x5C1E5C;
                continue;
            }
            0x5C1E5C => {
                let tgt = self.m.r32(0x61A3DC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1E62);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C1E62); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1E47, 0x5C1E62);
                edi = eax;
                pc = 0x5C1E68;
                continue;
            }
            0x5C1E66 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C1E68;
                continue;
            }
            0x5C1E68 => {
                { let v = self.m.r32(ebp.wrapping_sub(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1E72);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c7bdf(&mut r) { self.gen_bt.push(0x5C1E72); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1E47, 0x5C1E72);
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5C1E7D; continue; }
                pc = 0x5C1E76;
                continue;
            }
            0x5C1E76 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A2F4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1E7D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C1E7D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1E47, 0x5C1E7D);
                pc = 0x5C1E7D;
                continue;
            }
            0x5C1E7D => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c1e7e (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c1e7e(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C1E7E, 0);
        let mut pc = 0x5C1E7Eu32;
        loop {
            match pc {
            0x5C1E7E => {
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x680198; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1E8A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99ac(&mut r) { self.gen_bt.push(0x5C1E8A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1E7E, 0x5C1E8A);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x20), (ebx));
                eax = ebp.wrapping_sub(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1E98);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x5C1E98); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1E7E, 0x5C1E98);
                { let v = self.m.r32(eax.wrapping_add(0x80)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1EA3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c7bef(&mut r) { self.gen_bt.push(0x5C1EA3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1E7E, 0x5C1EA3);
                self.m.w32(ebp.wrapping_sub(0x24), (eax));
                self.m.w32(ebp.wrapping_sub(0x1C), (ebx));
                fl_a = eax; fl_b = ebx;
                if fl_a != fl_b { pc = 0x5C1EB1; continue; }
                pc = 0x5C1EAD;
                continue;
            }
            0x5C1EAD => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C1ED5;
                continue;
            }
            0x5C1EB1 => {
                self.m.w32(ebp.wrapping_sub(4), (ebx));
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A474);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1EC3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C1EC3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1E7E, 0x5C1EC3);
                self.m.w32(ebp.wrapping_sub(0x1C), (eax));
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFE));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1ED2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c1edd(&mut r) { self.gen_bt.push(0x5C1ED2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1E7E, 0x5C1ED2);
                eax = self.m.r32(ebp.wrapping_sub(0x1C));
                pc = 0x5C1ED5;
                continue;
            }
            0x5C1ED5 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1EDA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99f1(&mut r) { self.gen_bt.push(0x5C1EDA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1E7E, 0x5C1EDA);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c1edd (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c1edd(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C1EDD, 0);
        let mut pc = 0x5C1EDDu32;
        loop {
            match pc {
            0x5C1EDD => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x24)); fl_b = 2;
                if fl_a == fl_b { pc = 0x5C1F11; continue; }
                pc = 0x5C1EE3;
                continue;
            }
            0x5C1EE3 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_sub(0x1C)); fl_b = ebx;
                eax = (eax & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                esi = eax;
                fl_a = esi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5C1EFB; continue; }
                pc = 0x5C1EF1;
                continue;
            }
            0x5C1EF1 => {
                let tgt = self.m.r32(0x61A3DC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1EF7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C1EF7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1EDD, 0x5C1EF7);
                edi = eax;
                pc = 0x5C1EFD;
                continue;
            }
            0x5C1EFB => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C1EFD;
                continue;
            }
            0x5C1EFD => {
                { let v = self.m.r32(ebp.wrapping_sub(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1F06);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c7bdf(&mut r) { self.gen_bt.push(0x5C1F06); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1EDD, 0x5C1F06);
                fl_a = esi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5C1F11; continue; }
                pc = 0x5C1F0A;
                continue;
            }
            0x5C1F0A => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A2F4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1F11);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C1F11); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1EDD, 0x5C1F11);
                pc = 0x5C1F11;
                continue;
            }
            0x5C1F11 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c1f12 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c1f12(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C1F12, 0);
        let mut pc = 0x5C1F12u32;
        loop {
            match pc {
            0x5C1F12 => {
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6801B8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1F1E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99ac(&mut r) { self.gen_bt.push(0x5C1F1E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1F12, 0x5C1F1E);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x20), (ebx));
                eax = ebp.wrapping_sub(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1F2C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x5C1F2C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1F12, 0x5C1F2C);
                { let v = self.m.r32(eax.wrapping_add(0x80)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1F37);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c7bef(&mut r) { self.gen_bt.push(0x5C1F37); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1F12, 0x5C1F37);
                self.m.w32(ebp.wrapping_sub(0x24), (eax));
                self.m.w32(ebp.wrapping_sub(0x1C), (ebx));
                fl_a = eax; fl_b = ebx;
                if fl_a != fl_b { pc = 0x5C1F45; continue; }
                pc = 0x5C1F41;
                continue;
            }
            0x5C1F41 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C1F69;
                continue;
            }
            0x5C1F45 => {
                self.m.w32(ebp.wrapping_sub(4), (ebx));
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A49C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1F57);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C1F57); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1F12, 0x5C1F57);
                self.m.w32(ebp.wrapping_sub(0x1C), (eax));
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFE));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1F66);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c1f71(&mut r) { self.gen_bt.push(0x5C1F66); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1F12, 0x5C1F66);
                eax = self.m.r32(ebp.wrapping_sub(0x1C));
                pc = 0x5C1F69;
                continue;
            }
            0x5C1F69 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1F6E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99f1(&mut r) { self.gen_bt.push(0x5C1F6E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1F12, 0x5C1F6E);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c1f71 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c1f71(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C1F71, 0);
        let mut pc = 0x5C1F71u32;
        loop {
            match pc {
            0x5C1F71 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x24)); fl_b = 2;
                if fl_a == fl_b { pc = 0x5C1FA5; continue; }
                pc = 0x5C1F77;
                continue;
            }
            0x5C1F77 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_sub(0x1C)); fl_b = ebx;
                eax = (eax & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                esi = eax;
                fl_a = esi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5C1F8F; continue; }
                pc = 0x5C1F85;
                continue;
            }
            0x5C1F85 => {
                let tgt = self.m.r32(0x61A3DC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1F8B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C1F8B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1F71, 0x5C1F8B);
                edi = eax;
                pc = 0x5C1F91;
                continue;
            }
            0x5C1F8F => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C1F91;
                continue;
            }
            0x5C1F91 => {
                { let v = self.m.r32(ebp.wrapping_sub(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1F9A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c7bdf(&mut r) { self.gen_bt.push(0x5C1F9A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1F71, 0x5C1F9A);
                fl_a = esi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5C1FA5; continue; }
                pc = 0x5C1F9E;
                continue;
            }
            0x5C1F9E => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A2F4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1FA5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C1FA5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1F71, 0x5C1FA5);
                pc = 0x5C1FA5;
                continue;
            }
            0x5C1FA5 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c1fa6 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c1fa6(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C1FA6, 0);
        let mut pc = 0x5C1FA6u32;
        loop {
            match pc {
            0x5C1FA6 => {
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6801D8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1FB2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99ac(&mut r) { self.gen_bt.push(0x5C1FB2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1FA6, 0x5C1FB2);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x20), (ebx));
                eax = ebp.wrapping_sub(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1FC0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x5C1FC0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1FA6, 0x5C1FC0);
                { let v = self.m.r32(eax.wrapping_add(0x80)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C1FCB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c7bef(&mut r) { self.gen_bt.push(0x5C1FCB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1FA6, 0x5C1FCB);
                self.m.w32(ebp.wrapping_sub(0x24), (eax));
                self.m.w32(ebp.wrapping_sub(0x1C), (ebx));
                fl_a = eax; fl_b = ebx;
                if fl_a != fl_b { pc = 0x5C1FD9; continue; }
                pc = 0x5C1FD5;
                continue;
            }
            0x5C1FD5 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C2018;
                continue;
            }
            0x5C1FD9 => {
                self.m.w32(ebp.wrapping_sub(4), (ebx));
                { let v = self.m.r32(ebp.wrapping_add(0x34)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x30)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x2C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x28)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x24)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A444);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C2006);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C2006); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1FA6, 0x5C2006);
                self.m.w32(ebp.wrapping_sub(0x1C), (eax));
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFE));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C2015);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c2020(&mut r) { self.gen_bt.push(0x5C2015); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1FA6, 0x5C2015);
                eax = self.m.r32(ebp.wrapping_sub(0x1C));
                pc = 0x5C2018;
                continue;
            }
            0x5C2018 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C201D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99f1(&mut r) { self.gen_bt.push(0x5C201D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C1FA6, 0x5C201D);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c2020 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c2020(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C2020, 0);
        let mut pc = 0x5C2020u32;
        loop {
            match pc {
            0x5C2020 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x24)); fl_b = 2;
                if fl_a == fl_b { pc = 0x5C2054; continue; }
                pc = 0x5C2026;
                continue;
            }
            0x5C2026 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_sub(0x1C)); fl_b = ebx;
                eax = (eax & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                esi = eax;
                fl_a = esi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5C203E; continue; }
                pc = 0x5C2034;
                continue;
            }
            0x5C2034 => {
                let tgt = self.m.r32(0x61A3DC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C203A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C203A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C2020, 0x5C203A);
                edi = eax;
                pc = 0x5C2040;
                continue;
            }
            0x5C203E => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C2040;
                continue;
            }
            0x5C2040 => {
                { let v = self.m.r32(ebp.wrapping_sub(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C2049);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c7bdf(&mut r) { self.gen_bt.push(0x5C2049); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C2020, 0x5C2049);
                fl_a = esi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5C2054; continue; }
                pc = 0x5C204D;
                continue;
            }
            0x5C204D => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A2F4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C2054);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C2054); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C2020, 0x5C2054);
                pc = 0x5C2054;
                continue;
            }
            0x5C2054 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c2055 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c2055(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C2055, 0);
        let mut pc = 0x5C2055u32;
        loop {
            match pc {
            0x5C2055 => {
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6801F8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C2061);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99ac(&mut r) { self.gen_bt.push(0x5C2061); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C2055, 0x5C2061);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x20), (ebx));
                eax = ebp.wrapping_sub(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C206F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x5C206F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C2055, 0x5C206F);
                { let v = self.m.r32(eax.wrapping_add(0x80)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C207A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c7bef(&mut r) { self.gen_bt.push(0x5C207A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C2055, 0x5C207A);
                self.m.w32(ebp.wrapping_sub(0x24), (eax));
                self.m.w32(ebp.wrapping_sub(0x1C), (ebx));
                fl_a = eax; fl_b = ebx;
                if fl_a != fl_b { pc = 0x5C2088; continue; }
                pc = 0x5C2084;
                continue;
            }
            0x5C2084 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C20AF;
                continue;
            }
            0x5C2088 => {
                self.m.w32(ebp.wrapping_sub(4), (ebx));
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A560);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C209D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C209D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C2055, 0x5C209D);
                self.m.w32(ebp.wrapping_sub(0x1C), (eax));
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFE));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C20AC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c20b7(&mut r) { self.gen_bt.push(0x5C20AC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C2055, 0x5C20AC);
                eax = self.m.r32(ebp.wrapping_sub(0x1C));
                pc = 0x5C20AF;
                continue;
            }
            0x5C20AF => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C20B4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99f1(&mut r) { self.gen_bt.push(0x5C20B4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C2055, 0x5C20B4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c20b7 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c20b7(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C20B7, 0);
        let mut pc = 0x5C20B7u32;
        loop {
            match pc {
            0x5C20B7 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x24)); fl_b = 2;
                if fl_a == fl_b { pc = 0x5C20EB; continue; }
                pc = 0x5C20BD;
                continue;
            }
            0x5C20BD => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_sub(0x1C)); fl_b = ebx;
                eax = (eax & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                esi = eax;
                fl_a = esi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5C20D5; continue; }
                pc = 0x5C20CB;
                continue;
            }
            0x5C20CB => {
                let tgt = self.m.r32(0x61A3DC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C20D1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C20D1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C20B7, 0x5C20D1);
                edi = eax;
                pc = 0x5C20D7;
                continue;
            }
            0x5C20D5 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C20D7;
                continue;
            }
            0x5C20D7 => {
                { let v = self.m.r32(ebp.wrapping_sub(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C20E0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c7bdf(&mut r) { self.gen_bt.push(0x5C20E0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C20B7, 0x5C20E0);
                fl_a = esi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5C20EB; continue; }
                pc = 0x5C20E4;
                continue;
            }
            0x5C20E4 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A2F4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C20EB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C20EB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C20B7, 0x5C20EB);
                pc = 0x5C20EB;
                continue;
            }
            0x5C20EB => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c20ec (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c20ec(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C20EC, 0);
        let mut pc = 0x5C20ECu32;
        loop {
            match pc {
            0x5C20EC => {
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x680218; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C20F8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99ac(&mut r) { self.gen_bt.push(0x5C20F8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C20EC, 0x5C20F8);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x20), (ebx));
                eax = ebp.wrapping_sub(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C2106);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x5C2106); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C20EC, 0x5C2106);
                { let v = self.m.r32(eax.wrapping_add(0x80)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C2111);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c7bef(&mut r) { self.gen_bt.push(0x5C2111); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C20EC, 0x5C2111);
                self.m.w32(ebp.wrapping_sub(0x24), (eax));
                self.m.w32(ebp.wrapping_sub(0x1C), (ebx));
                fl_a = eax; fl_b = ebx;
                if fl_a != fl_b { pc = 0x5C211F; continue; }
                pc = 0x5C211B;
                continue;
            }
            0x5C211B => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C213D;
                continue;
            }
            0x5C211F => {
                self.m.w32(ebp.wrapping_sub(4), (ebx));
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A2D4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C212B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C212B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C20EC, 0x5C212B);
                self.m.w32(ebp.wrapping_sub(0x1C), (eax));
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFE));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C213A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c2145(&mut r) { self.gen_bt.push(0x5C213A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C20EC, 0x5C213A);
                eax = self.m.r32(ebp.wrapping_sub(0x1C));
                pc = 0x5C213D;
                continue;
            }
            0x5C213D => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C2142);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99f1(&mut r) { self.gen_bt.push(0x5C2142); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C20EC, 0x5C2142);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c2145 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c2145(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C2145, 0);
        let mut pc = 0x5C2145u32;
        loop {
            match pc {
            0x5C2145 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x24)); fl_b = 2;
                if fl_a == fl_b { pc = 0x5C2179; continue; }
                pc = 0x5C214B;
                continue;
            }
            0x5C214B => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_sub(0x1C)); fl_b = ebx;
                eax = (eax & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                esi = eax;
                fl_a = esi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5C2163; continue; }
                pc = 0x5C2159;
                continue;
            }
            0x5C2159 => {
                let tgt = self.m.r32(0x61A3DC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C215F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C215F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C2145, 0x5C215F);
                edi = eax;
                pc = 0x5C2165;
                continue;
            }
            0x5C2163 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C2165;
                continue;
            }
            0x5C2165 => {
                { let v = self.m.r32(ebp.wrapping_sub(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C216E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c7bdf(&mut r) { self.gen_bt.push(0x5C216E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C2145, 0x5C216E);
                fl_a = esi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5C2179; continue; }
                pc = 0x5C2172;
                continue;
            }
            0x5C2172 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A2F4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C2179);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C2179); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C2145, 0x5C2179);
                pc = 0x5C2179;
                continue;
            }
            0x5C2179 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c21a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c21a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C21A0, 0);
        let mut pc = 0x5C21A0u32;
        loop {
            match pc {
            0x5C21A0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x409; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A3D4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C21B9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C21B9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C21A0, 0x5C21B9);
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c21bc (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c21bc(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C21BC, 0);
        let mut pc = 0x5C21BCu32;
        loop {
            match pc {
            0x5C21BC => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(8));
                eax = 0x7FFFFFFF;
                fl_a = esi; fl_b = eax;
                if fl_a == fl_b { pc = 0x5C21DB; continue; }
                pc = 0x5C21CA;
                continue;
            }
            0x5C21CA => {
                edx = self.m.r32(ecx);
                fl_a = edx; fl_b = eax;
                if fl_a == fl_b { pc = 0x5C21D9; continue; }
                pc = 0x5C21D0;
                continue;
            }
            0x5C21D0 => {
                fl_a = edx; fl_b = esi;
                if fl_a == fl_b { pc = 0x5C21D9; continue; }
                pc = 0x5C21D4;
                continue;
            }
            0x5C21D4 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C21D9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0be1(&mut r) { self.gen_bt.push(0x5C21D9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C21BC, 0x5C21D9);
                pc = 0x5C21D9;
                continue;
            }
            0x5C21D9 => {
                self.m.w32(ecx, (esi));
                pc = 0x5C21DB;
                continue;
            }
            0x5C21DB => {
                ecx = self.m.r32(ecx);
                fl_a = ecx; fl_b = eax;
                if fl_a == fl_b { pc = 0x5C21D4; continue; }
                pc = 0x5C21E1;
                continue;
            }
            0x5C21E1 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C21E7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cddd3(&mut r) { self.gen_bt.push(0x5C21E7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C21BC, 0x5C21E7);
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

    /// WA 0x5c21eb (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c21eb(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C21EB, 0);
        let mut pc = 0x5C21EBu32;
        loop {
            match pc {
            0x5C21EB => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi);
                fl_a = eax; fl_b = 0x7FFFFFFF;
                if fl_a == fl_b { pc = 0x5C2203; continue; }
                pc = 0x5C21F7;
                continue;
            }
            0x5C21F7 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C21FD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cde40(&mut r) { self.gen_bt.push(0x5C21FD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C21EB, 0x5C21FD);
                self.m.w32(esi, (0x7FFFFFFF));
                pc = 0x5C2203;
                continue;
            }
            0x5C2203 => {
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

    /// WA 0x5c2205 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c2205(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C2205, 0);
        let mut pc = 0x5C2205u32;
        loop {
            match pc {
            0x5C2205 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C220D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c68cc(&mut r) { self.gen_bt.push(0x5C220D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C2205, 0x5C220D);
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esi, (0x61C694));
                self.m.w32(esi.wrapping_add(0x30), (0x61C604));
                self.m.w32(esi.wrapping_add(0x34), (0x61C678));
                self.m.w32(esi.wrapping_add(0x20), (eax));
                self.m.w8(esi.wrapping_add(0x24), ((eax & 0xFF)) as u8);
                self.m.w32(esi.wrapping_add(0x2C), (eax));
                self.m.w32(esi.wrapping_add(0x28), (eax));
                self.m.w32(esi.wrapping_add(0x38), (eax));
                self.m.w32(esi.wrapping_add(0x3C), (eax));
                self.m.w32(esi.wrapping_add(0x40), (eax));
                self.m.w32(esi.wrapping_add(0x44), (eax));
                self.m.w32(esi.wrapping_add(0x48), (eax));
                self.m.w32(esi.wrapping_add(0x4C), (eax));
                self.m.w32(esi.wrapping_add(0x50), (eax));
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

    /// WA 0x5c2248 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c2248(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C2248, 0);
        let mut pc = 0x5C2248u32;
        loop {
            match pc {
            0x5C2248 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0xC));
                { let v = self.m.r32(esi.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A620);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C225A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C225A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C2248, 0x5C225A);
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C2261);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c631c(&mut r) { self.gen_bt.push(0x5C2261); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C2248, 0x5C2261);
                ecx = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(ecx, (eax));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c226b (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c226b(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C226B, 0);
        let mut pc = 0x5C226Bu32;
        loop {
            match pc {
            0x5C226B => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                eax = self.m.r32(ebp.wrapping_add(0x1C));
                fl_a = eax & eax; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != 0 { pc = 0x5C227C; continue; }
                pc = 0x5C2278;
                continue;
            }
            0x5C2278 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C227F;
                continue;
            }
            0x5C227C => {
                edi = self.m.r32(eax.wrapping_add(0x20));
                pc = 0x5C227F;
                continue;
            }
            0x5C227F => {
                { let v = self.m.r32(ebp.wrapping_add(0x24)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0x18));
                { let v = self.m.r32(ebp.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax.wrapping_add(4));
                esi = self.m.r32(eax);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(eax.wrapping_add(0xC));
                eax = self.m.r32(eax.wrapping_add(8));
                ebx = self.m.r32(ecx);
                fl_a = edi; fl_b = edx;
                edi = edi.wrapping_sub(edx);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(ebx.wrapping_add(0x5C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C22AD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C22AD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C226B, 0x5C22AD);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x24);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c22b4 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c22b4(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C22B4, 0);
        let mut pc = 0x5C22B4u32;
        loop {
            match pc {
            0x5C22B4 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                eax = self.m.r32(ebp.wrapping_add(0x18));
                fl_a = eax & eax; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != 0 { pc = 0x5C22C5; continue; }
                pc = 0x5C22C1;
                continue;
            }
            0x5C22C1 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C22C8;
                continue;
            }
            0x5C22C5 => {
                edi = self.m.r32(eax.wrapping_add(0x20));
                pc = 0x5C22C8;
                continue;
            }
            0x5C22C8 => {
                { let v = self.m.r32(ebp.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0x14));
                { let v = self.m.r32(ebp.wrapping_add(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax.wrapping_add(4));
                esi = self.m.r32(eax);
                ebx = self.m.r32(ecx);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(eax.wrapping_add(0xC));
                eax = self.m.r32(eax.wrapping_add(8));
                fl_a = edi; fl_b = edx;
                edi = edi.wrapping_sub(edx);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0x10));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = eax | 0x40000000;
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(ebx.wrapping_add(0x5C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C22FB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C22FB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C22B4, 0x5C22FB);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x20);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c23ef (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c23ef(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C23EF, 0);
        let mut pc = 0x5C23EFu32;
        loop {
            match pc {
            0x5C23EF => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C23F7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x5C23F7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C23EF, 0x5C23F7);
                eax = self.m.r32(eax.wrapping_add(4));
                fl_a = self.m.r32(eax.wrapping_add(0x6C)); fl_b = 1;
                if fl_a != fl_b { pc = 0x5C242D; continue; }
                pc = 0x5C2400;
                continue;
            }
            0x5C2400 => {
                eax = self.m.r32(esp.wrapping_add(0xC));
                fl_a = eax; fl_b = 1;
                if fl_a != fl_b { pc = 0x5C240E; continue; }
                pc = 0x5C2409;
                continue;
            }
            0x5C2409 => {
                { let v = 0xF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5C241F;
                continue;
            }
            0x5C240E => {
                fl_a = eax; fl_b = 3;
                if fl_a != fl_b { pc = 0x5C2418; continue; }
                pc = 0x5C2413;
                continue;
            }
            0x5C2413 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x5C241F;
                continue;
            }
            0x5C2418 => {
                fl_a = eax; fl_b = 0xB;
                if fl_a != fl_b { pc = 0x5C241F; continue; }
                pc = 0x5C241D;
                continue;
            }
            0x5C241D => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C241F;
                continue;
            }
            0x5C241F => {
                edx = self.m.r32(esi);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = self.m.r32(edx.wrapping_add(0x78));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C242B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C242B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C23EF, 0x5C242B);
                pc = 0x5C243C;
                continue;
            }
            0x5C242D => {
                { let v = self.m.r32(esp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi);
                { let v = self.m.r32(esp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = self.m.r32(eax.wrapping_add(0x74));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C243C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C243C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C23EF, 0x5C243C);
                pc = 0x5C243C;
                continue;
            }
            0x5C243C => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c2e88 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c2e88(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C2E88, 0);
        let mut pc = 0x5C2E88u32;
        loop {
            match pc {
            0x5C2E88 => {
                { let v = 0x24; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x60935B;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C2E94);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d95ad(&mut r) { self.gen_bt.push(0x5C2E94); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C2E88, 0x5C2E94);
                esi = ecx;
                eax = self.m.r32(ebp.wrapping_add(8));
                edi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x2C), (eax));
                self.m.w32(ebp.wrapping_sub(0x28), (esi));
                self.m.w32(ebp.wrapping_sub(0x24), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C2EA9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c7eb0(&mut r) { self.gen_bt.push(0x5C2EA9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C2E88, 0x5C2EA9);
                self.m.w32(ebp.wrapping_sub(0x18), (eax));
                let addo = 0xDC;
                eax = eax.wrapping_add(0xDC);
                fl_a = eax; fl_b = addo;
                ecx = self.m.r32(eax);
                self.m.w32(ebp.wrapping_sub(0x14), (ecx));
                ecx = self.m.r32(esi.wrapping_add(0x20));
                self.m.w32(eax, (ecx));
                eax = self.m.r32(esi);
                ecx = ebp.wrapping_sub(0x2C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                self.m.w32(ebp.wrapping_add(8), (edi));
                self.m.w32(ebp.wrapping_sub(4), (edi));
                let tgt = self.m.r32(eax.wrapping_add(0xF4));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C2ECF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C2ECF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C2E88, 0x5C2ECF);
                self.m.w32(ebp.wrapping_add(8), (1));
                eax = self.m.r32(ebp.wrapping_sub(0x14));
                ecx = self.m.r32(ebp.wrapping_sub(0x18));
                self.m.w32(ecx.wrapping_add(0xDC), (eax));
                eax = self.m.r32(ebp.wrapping_add(8));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C2EEA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9619(&mut r) { self.gen_bt.push(0x5C2EEA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C2E88, 0x5C2EEA);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c2f13 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c2f13(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C2F13, 0);
        let mut pc = 0x5C2F13u32;
        loop {
            match pc {
            0x5C2F13 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x60;
                esp = esp.wrapping_sub(0x60);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(8), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C2F25);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c631c(&mut r) { self.gen_bt.push(0x5C2F25); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C2F13, 0x5C2F25);
                self.m.w32(ebp.wrapping_sub(4), (eax));
                eax = self.m.r32(ebp.wrapping_add(8));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C2F34; continue; }
                pc = 0x5C2F2F;
                continue;
            }
            0x5C2F2F => {
                edi = self.m.r32(eax.wrapping_add(0x20));
                pc = 0x5C2F6F;
                continue;
            }
            0x5C2F34 => {
                fl_a = self.m.r32(ebp.wrapping_sub(4)) & 0x40000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5C2F48; continue; }
                pc = 0x5C2F3D;
                continue;
            }
            0x5C2F3D => {
                { let v = self.m.r32(esi.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A634);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C2F46);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C2F46); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C2F13, 0x5C2F46);
                pc = 0x5C2F53;
                continue;
            }
            0x5C2F48 => {
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A48C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C2F53);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C2F53); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C2F13, 0x5C2F53);
                pc = 0x5C2F53;
                continue;
            }
            0x5C2F53 => {
                edi = eax;
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x5C2F6F; continue; }
                pc = 0x5C2F59;
                continue;
            }
            0x5C2F59 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x36B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A65C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C2F69);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C2F69); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C2F13, 0x5C2F69);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C2F6F; continue; }
                pc = 0x5C2F6D;
                continue;
            }
            0x5C2F6D => {
                edi = eax;
                pc = 0x5C2F6F;
                continue;
            }
            0x5C2F6F => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(0x61A620);
                eax = ebp.wrapping_sub(0x38);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C2F7F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C2F7F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C2F13, 0x5C2F7F);
                fl_a = self.m.r32(ebp.wrapping_sub(4)) & 0x40000000; fl_b = 0;
                if fl_a != 0 { pc = 0x5C3017; continue; }
                pc = 0x5C2F8C;
                continue;
            }
            0x5C2F8C => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x5C2FA9; continue; }
                pc = 0x5C2F90;
                continue;
            }
            0x5C2F90 => {
                { let v = 0xFFFFFFF0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A650);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C2F99);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C2F99); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C2F13, 0x5C2F99);
                fl_a = eax & 0x10000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5C2FA7; continue; }
                pc = 0x5C2FA0;
                continue;
            }
            0x5C2FA0 => {
                fl_a = eax & 0x20000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5C2FA9; continue; }
                pc = 0x5C2FA7;
                continue;
            }
            0x5C2FA7 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C2FA9;
                continue;
            }
            0x5C2FA9 => {
                fl_a = edi & edi; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x60), (0x28));
                if fl_a != 0 { pc = 0x5C2FEE; continue; }
                pc = 0x5C2FB4;
                continue;
            }
            0x5C2FB4 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C2FB9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4038d0(&mut r) { self.gen_bt.push(0x5C2FB9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C2F13, 0x5C2FB9);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C2FC0; continue; }
                pc = 0x5C2FBD;
                continue;
            }
            0x5C2FBD => {
                eax = self.m.r32(eax.wrapping_add(0x20));
                pc = 0x5C2FC0;
                continue;
            }
            0x5C2FC0 => {
                ecx = ebp.wrapping_sub(0x60);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C2FCC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c10a2(&mut r) { self.gen_bt.push(0x5C2FCC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C2F13, 0x5C2FCC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C2FD2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c110d(&mut r) { self.gen_bt.push(0x5C2FD2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C2F13, 0x5C2FD2);
                esi = self.m.r32(0x61A61C);
                eax = ebp.wrapping_sub(0x4C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x28);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C2FE2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C2FE2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C2F13, 0x5C2FE2);
                eax = ebp.wrapping_sub(0x4C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C2FEC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C2FEC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C2F13, 0x5C2FEC);
                pc = 0x5C3044;
                continue;
            }
            0x5C2FEE => {
                eax = ebp.wrapping_sub(0x28);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C2FF5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C2FF5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C2F13, 0x5C2FF5);
                eax = ebp.wrapping_sub(0x60);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3001);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c10a2(&mut r) { self.gen_bt.push(0x5C3001); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C2F13, 0x5C3001);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3007);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c110d(&mut r) { self.gen_bt.push(0x5C3007); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C2F13, 0x5C3007);
                eax = ebp.wrapping_sub(0x4C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A61C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3015);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C3015); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C2F13, 0x5C3015);
                pc = 0x5C3044;
                continue;
            }
            0x5C3017 => {
                { let v = self.m.r32(esi.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A634);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3020);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C3020); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C2F13, 0x5C3020);
                esi = self.m.r32(0x61A608);
                ebx = eax;
                eax = ebp.wrapping_sub(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C302F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C302F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C2F13, 0x5C302F);
                eax = ebp.wrapping_sub(0x28);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3036);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C3036); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C2F13, 0x5C3036);
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x28);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A588);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3044);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C3044); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C2F13, 0x5C3044);
                pc = 0x5C3044;
                continue;
            }
            0x5C3044 => {
                ecx = self.m.r32(ebp.wrapping_sub(0x20));
                eax = self.m.r32(ebp.wrapping_sub(0x28));
                edi = self.m.r32(ebp.wrapping_sub(0x30));
                ebx = self.m.r32(ebp.wrapping_sub(0x38));
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                ecx = eax;
                fl_a = edi; fl_b = ebx;
                edi = edi.wrapping_sub(ebx);
                eax = edi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(ebp.wrapping_sub(0x1C));
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_c = (((ecx as i32) >> (1 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (1 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = self.m.r32(ebp.wrapping_sub(0x2C));
                fl_a = eax; fl_b = self.m.r32(ebp.wrapping_sub(0x34));
                eax = eax.wrapping_sub(self.m.r32(ebp.wrapping_sub(0x34)));
                self.m.w32(ebp.wrapping_add(8), (eax));
                eax = self.m.r32(ebp.wrapping_sub(0x24));
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                esi = eax;
                eax = self.m.r32(ebp.wrapping_add(8));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((esi as i32) >> (1 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (1 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                fl_a = ecx; fl_b = self.m.r32(ebp.wrapping_sub(0x18));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5C3090; continue; }
                pc = 0x5C308B;
                continue;
            }
            0x5C308B => {
                ecx = self.m.r32(ebp.wrapping_sub(0x18));
                pc = 0x5C309F;
                continue;
            }
            0x5C3090 => {
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(ebp.wrapping_sub(0x10));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5C309F; continue; }
                pc = 0x5C3097;
                continue;
            }
            0x5C3097 => {
                fl_a = ebx; fl_b = self.m.r32(ebp.wrapping_sub(0x30));
                ebx = ebx.wrapping_sub(self.m.r32(ebp.wrapping_sub(0x30)));
                let addo = self.m.r32(ebp.wrapping_sub(0x10));
                ebx = ebx.wrapping_add(self.m.r32(ebp.wrapping_sub(0x10)));
                fl_a = ebx; fl_b = addo;
                ecx = ebx;
                pc = 0x5C309F;
                continue;
            }
            0x5C309F => {
                fl_a = esi; fl_b = self.m.r32(ebp.wrapping_sub(0x14));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5C30AA; continue; }
                pc = 0x5C30A5;
                continue;
            }
            0x5C30A5 => {
                esi = self.m.r32(ebp.wrapping_sub(0x14));
                pc = 0x5C30BD;
                continue;
            }
            0x5C30AA => {
                eax = self.m.r32(ebp.wrapping_add(8));
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(ebp.wrapping_sub(0xC));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5C30BD; continue; }
                pc = 0x5C30B4;
                continue;
            }
            0x5C30B4 => {
                esi = self.m.r32(ebp.wrapping_sub(0x34));
                fl_a = esi; fl_b = self.m.r32(ebp.wrapping_sub(0x2C));
                esi = esi.wrapping_sub(self.m.r32(ebp.wrapping_sub(0x2C)));
                let addo = self.m.r32(ebp.wrapping_sub(0xC));
                esi = esi.wrapping_add(self.m.r32(ebp.wrapping_sub(0xC)));
                fl_a = esi; fl_b = addo;
                pc = 0x5C30BD;
                continue;
            }
            0x5C30BD => {
                { let v = 0x15; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebp.wrapping_sub(8));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C30CF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c64e1(&mut r) { self.gen_bt.push(0x5C30CF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C2F13, 0x5C30CF);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c30d5 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c30d5(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C30D5, 0);
        let mut pc = 0x5C30D5u32;
        loop {
            match pc {
            0x5C30D5 => {
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = 0;
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(esp.wrapping_add(0x24)) as u32) & 4) & 0xFF); fl_b = 0;
                esi = ecx;
                self.m.w32(esp.wrapping_add(0x14), (ebx));
                self.m.w32(esp.wrapping_add(0x10), (edi));
                if fl_a == 0 { pc = 0x5C30FE; continue; }
                pc = 0x5C30F2;
                continue;
            }
            0x5C30F2 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C30F7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c631c(&mut r) { self.gen_bt.push(0x5C30F7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C30D5, 0x5C30F7);
                fl_a = eax & 0x10000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5C3100; continue; }
                pc = 0x5C30FE;
                continue;
            }
            0x5C30FE => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C3100;
                continue;
            }
            0x5C3100 => {
                { let v = self.m.r32(esi.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A634);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3109);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C3109); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C30D5, 0x5C3109);
                { let v = (self.m.r32(esi.wrapping_add(0x3C)) | 0x18); self.m.w32(esi.wrapping_add(0x3C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x3C)); fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3116);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c8479(&mut r) { self.gen_bt.push(0x5C3116); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C30D5, 0x5C3116);
                ebp = self.m.r32(0x61A5CC);
                self.m.w32(esp.wrapping_add(0x18), (eax));
                pc = 0x5C3194;
                continue;
            }
            0x5C3122 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x28)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A5D8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3130);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C3130); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C30D5, 0x5C3130);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C319A; continue; }
                pc = 0x5C3134;
                continue;
            }
            0x5C3134 => {
                fl_a = ebx; fl_b = edi;
                if fl_a == fl_b { pc = 0x5C3148; continue; }
                pc = 0x5C3138;
                continue;
            }
            0x5C3138 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3141);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c643e(&mut r) { self.gen_bt.push(0x5C3141); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C30D5, 0x5C3141);
                { let v = self.m.r32(esi.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3146);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C3146); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C30D5, 0x5C3146);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C3148;
                continue;
            }
            0x5C3148 => {
                fl_a = (((self.m.r8(esp.wrapping_add(0x24)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5C316E; continue; }
                pc = 0x5C314F;
                continue;
            }
            0x5C314F => {
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = edi;
                if fl_a == fl_b { pc = 0x5C316E; continue; }
                pc = 0x5C3155;
                continue;
            }
            0x5C3155 => {
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = edi;
                if fl_a != fl_b { pc = 0x5C316E; continue; }
                pc = 0x5C315B;
                continue;
            }
            0x5C315B => {
                { let v = self.m.r32(esi.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x121; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x28)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A65C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C316E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C316E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C30D5, 0x5C316E);
                pc = 0x5C316E;
                continue;
            }
            0x5C316E => {
                fl_a = (((self.m.r8(esp.wrapping_add(0x24)) as u32) & 2) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5C3190; continue; }
                pc = 0x5C3175;
                continue;
            }
            0x5C3175 => {
                { let v = self.m.r32(esp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x36A; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A65C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3188);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C3188); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C30D5, 0x5C3188);
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_add(1)); self.m.w32(esp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C3194; continue; }
                pc = 0x5C3190;
                continue;
            }
            0x5C3190 => {
                self.m.w32(esp.wrapping_add(0x14), (edi));
                pc = 0x5C3194;
                continue;
            }
            0x5C3194 => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = edi;
                if fl_a != fl_b { pc = 0x5C3122; continue; }
                pc = 0x5C319A;
                continue;
            }
            0x5C319A => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C319F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c8856(&mut r) { self.gen_bt.push(0x5C319F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C30D5, 0x5C319F);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C3208; continue; }
                pc = 0x5C31A3;
                continue;
            }
            0x5C31A3 => {
                fl_a = ebx; fl_b = edi;
                if fl_a == fl_b { pc = 0x5C31CC; continue; }
                pc = 0x5C31A7;
                continue;
            }
            0x5C31A7 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                eax = self.m.r32(eax.wrapping_add(4));
                fl_a = eax; fl_b = 0x118;
                if fl_a == fl_b { pc = 0x5C31BC; continue; }
                pc = 0x5C31B5;
                continue;
            }
            0x5C31B5 => {
                fl_a = eax; fl_b = 0x104;
                if fl_a != fl_b { pc = 0x5C31CC; continue; }
                pc = 0x5C31BC;
                continue;
            }
            0x5C31BC => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C31C5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c643e(&mut r) { self.gen_bt.push(0x5C31C5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C30D5, 0x5C31C5);
                { let v = self.m.r32(esi.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C31CA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C31CA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C30D5, 0x5C31CA);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C31CC;
                continue;
            }
            0x5C31CC => {
                eax = self.m.r32(esi);
                ecx = esi;
                let tgt = self.m.r32(eax.wrapping_add(0x80));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C31D6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C31D6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C30D5, 0x5C31D6);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C3213; continue; }
                pc = 0x5C31DA;
                continue;
            }
            0x5C31DA => {
                { let v = self.m.r32(esp.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C31E3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c8770(&mut r) { self.gen_bt.push(0x5C31E3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C30D5, 0x5C31E3);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x5C31F4; continue; }
                pc = 0x5C31E8;
                continue;
            }
            0x5C31E8 => {
                self.m.w32(esp.wrapping_add(0x14), (1));
                self.m.w32(esp.wrapping_add(0x10), (edi));
                pc = 0x5C31F4;
                continue;
            }
            0x5C31F4 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x28)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A5D8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3202);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C3202); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C30D5, 0x5C3202);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C319A; continue; }
                pc = 0x5C3206;
                continue;
            }
            0x5C3206 => {
                pc = 0x5C3194;
                continue;
            }
            0x5C3208 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C320E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c8e11(&mut r) { self.gen_bt.push(0x5C320E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C30D5, 0x5C320E);
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5C321A;
                continue;
            }
            0x5C3213 => {
                { let v = (self.m.r32(esi.wrapping_add(0x3C)) & 0xFFFFFFE7); self.m.w32(esi.wrapping_add(0x3C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x3C)); fl_b = 0;
                eax = self.m.r32(esi.wrapping_add(0x44));
                pc = 0x5C321A;
                continue;
            }
            0x5C321A => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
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

    /// WA 0x5c3224 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c3224(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C3224, 0);
        let mut pc = 0x5C3224u32;
        loop {
            match pc {
            0x5C3224 => {
                eax = self.m.r32(esp.wrapping_add(4));
                self.m.w32(ecx.wrapping_add(0x44), (eax));
                eax = self.m.r32(ecx.wrapping_add(0x3C));
                fl_a = (((eax & 0xFF) & 0x10) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5C3246; continue; }
                pc = 0x5C3232;
                continue;
            }
            0x5C3232 => {
                eax = eax & 0xFFFFFFEF;
                fl_a = eax; fl_b = 0;
                self.m.w32(ecx.wrapping_add(0x3C), (eax));
                eax = 0;
                fl_a = 0; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ecx.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A638);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3246);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C3246); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3224, 0x5C3246);
                pc = 0x5C3246;
                continue;
            }
            0x5C3246 => {
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c3276 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c3276(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C3276, 0);
        let mut pc = 0x5C3276u32;
        loop {
            match pc {
            0x5C3276 => {
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x609382;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3282);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d957a(&mut r) { self.gen_bt.push(0x5C3282); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3276, 0x5C3282);
                ecx = self.m.r32(ebp.wrapping_add(8));
                self.m.w32(ebp.wrapping_sub(0x10), (ecx));
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5C3295; continue; }
                pc = 0x5C3290;
                continue;
            }
            0x5C3290 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3295);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c2205(&mut r) { self.gen_bt.push(0x5C3295); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3276, 0x5C3295);
                pc = 0x5C3295;
                continue;
            }
            0x5C3295 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C329A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9619(&mut r) { self.gen_bt.push(0x5C329A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3276, 0x5C329A);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c329d (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c329d(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C329D, 0);
        let mut pc = 0x5C329Du32;
        loop {
            match pc {
            0x5C329D => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5C32CA; continue; }
                pc = 0x5C32A6;
                continue;
            }
            0x5C32A6 => {
                { let v = self.m.r32(esi.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A2E0);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C32AF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C32AF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C329D, 0x5C32AF);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(4), (eax));
                if fl_a != 0 { pc = 0x5C32CA; continue; }
                pc = 0x5C32B6;
                continue;
            }
            0x5C32B6 => {
                { let v = self.m.r32(esi.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A2D4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C32BF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C32BF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C329D, 0x5C32BF);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(4), (eax));
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                self.m.w8(esi.wrapping_add(8), ((eax & 0xFF)) as u8);
                pc = 0x5C32CA;
                continue;
            }
            0x5C32CA => {
                eax = self.m.r32(esi.wrapping_add(4));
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

    /// WA 0x5c32cf (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c32cf(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C32CF, 0);
        let mut pc = 0x5C32CFu32;
        loop {
            match pc {
            0x5C32CF => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                fl_a = self.m.r32(esi.wrapping_add(0x10)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5C32EC; continue; }
                pc = 0x5C32D8;
                continue;
            }
            0x5C32D8 => {
                { let v = 0x61C804; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C32E2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c329d(&mut r) { self.gen_bt.push(0x5C32E2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C32CF, 0x5C32E2);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A2E4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C32E9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C32E9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C32CF, 0x5C32E9);
                self.m.w32(esi.wrapping_add(0x10), (eax));
                pc = 0x5C32EC;
                continue;
            }
            0x5C32EC => {
                ecx = self.m.r32(esi.wrapping_add(0x10));
                eax = self.m.r32(esp.wrapping_add(8));
                self.m.w32(eax, (ecx));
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

    /// WA 0x5c32f9 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c32f9(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C32F9, 0);
        let mut pc = 0x5C32F9u32;
        loop {
            match pc {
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
                self.m.ctx = (0x5C32F9, 0x5C0BFA);
                return Err(Gap::Insn(0x5C0BFA));
            }
            0x5C32F9 => {
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6802F8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3305);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99ac(&mut r) { self.gen_bt.push(0x5C3305); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C32F9, 0x5C3305);
                esi = ecx;
                { let v = (self.m.r32(ebp.wrapping_sub(0x1C)) & 0); self.m.w32(ebp.wrapping_sub(0x1C), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x1C)); fl_b = 0;
                eax = ebp.wrapping_sub(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3314);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x5C3314); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C32F9, 0x5C3314);
                { let v = self.m.r32(eax.wrapping_add(0x80)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C331F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c7bef(&mut r) { self.gen_bt.push(0x5C331F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C32F9, 0x5C331F);
                self.m.w32(ebp.wrapping_sub(0x20), (eax));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C3356; continue; }
                pc = 0x5C3326;
                continue;
            }
            0x5C3326 => {
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                eax = ebp.wrapping_sub(0x24);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3335);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c32cf(&mut r) { self.gen_bt.push(0x5C3335); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C32F9, 0x5C3335);
                esi = self.m.r32(esi.wrapping_add(0x10));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C3348; continue; }
                pc = 0x5C3343;
                continue;
            }
            0x5C3343 => {
                pc = 0x5C0BE1;
                continue;
            }
            0x5C3348 => {
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C334A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C334A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C32F9, 0x5C334A);
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFE));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3356);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c335c(&mut r) { self.gen_bt.push(0x5C3356); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C32F9, 0x5C3356);
                pc = 0x5C3356;
                continue;
            }
            0x5C3356 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C335B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99f1(&mut r) { self.gen_bt.push(0x5C335B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C32F9, 0x5C335B);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c335c (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c335c(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C335C, 0);
        let mut pc = 0x5C335Cu32;
        loop {
            match pc {
            0x5C335C => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x20)); fl_b = 2;
                if fl_a == fl_b { pc = 0x5C336C; continue; }
                pc = 0x5C3362;
                continue;
            }
            0x5C3362 => {
                { let v = self.m.r32(ebp.wrapping_sub(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C336C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c7bdf(&mut r) { self.gen_bt.push(0x5C336C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C335C, 0x5C336C);
                pc = 0x5C336C;
                continue;
            }
            0x5C336C => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c336d (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c336d(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C336D, 0);
        let mut pc = 0x5C336Du32;
        loop {
            match pc {
            0x5C336D => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5C338A; continue; }
                pc = 0x5C3376;
                continue;
            }
            0x5C3376 => {
                { let v = 0x61C818; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3380);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c329d(&mut r) { self.gen_bt.push(0x5C3380); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C336D, 0x5C3380);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A2E4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3387);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C3387); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C336D, 0x5C3387);
                self.m.w32(esi.wrapping_add(0x14), (eax));
                pc = 0x5C338A;
                continue;
            }
            0x5C338A => {
                ecx = self.m.r32(esi.wrapping_add(0x14));
                eax = self.m.r32(esp.wrapping_add(8));
                self.m.w32(eax, (ecx));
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

    /// WA 0x5c3397 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c3397(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C3397, 0);
        let mut pc = 0x5C3397u32;
        loop {
            match pc {
            0x5C3397 => {
                { let v = 0x18; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x680318; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C33A3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99ac(&mut r) { self.gen_bt.push(0x5C33A3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3397, 0x5C33A3);
                esi = ecx;
                edi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x20), (edi));
                eax = ebp.wrapping_sub(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C33B3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x5C33B3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3397, 0x5C33B3);
                { let v = self.m.r32(eax.wrapping_add(0x80)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C33BE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c7bef(&mut r) { self.gen_bt.push(0x5C33BE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3397, 0x5C33BE);
                self.m.w32(ebp.wrapping_sub(0x24), (eax));
                self.m.w32(ebp.wrapping_sub(0x1C), (edi));
                fl_a = eax; fl_b = edi;
                if fl_a != fl_b { pc = 0x5C33CC; continue; }
                pc = 0x5C33C8;
                continue;
            }
            0x5C33C8 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C3404;
                continue;
            }
            0x5C33CC => {
                self.m.w32(ebp.wrapping_sub(4), (edi));
                eax = ebp.wrapping_sub(0x28);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C33DA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c336d(&mut r) { self.gen_bt.push(0x5C33DA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3397, 0x5C33DA);
                eax = self.m.r32(esi.wrapping_add(0x14));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = edi;
                ecx = (ecx & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                fl_a = ecx; fl_b = edi;
                if fl_a != fl_b { pc = 0x5C33ED; continue; }
                pc = 0x5C33E8;
                continue;
            }
            0x5C33E8 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C33ED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0be1(&mut r) { self.gen_bt.push(0x5C33ED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3397, 0x5C33ED);
                pc = 0x5C33ED;
                continue;
            }
            0x5C33ED => {
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C33F2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C33F2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3397, 0x5C33F2);
                self.m.w32(ebp.wrapping_sub(0x1C), (eax));
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFE));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3401);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c340c(&mut r) { self.gen_bt.push(0x5C3401); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3397, 0x5C3401);
                eax = self.m.r32(ebp.wrapping_sub(0x1C));
                pc = 0x5C3404;
                continue;
            }
            0x5C3404 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3409);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99f1(&mut r) { self.gen_bt.push(0x5C3409); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3397, 0x5C3409);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c340c (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c340c(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C340C, 0);
        let mut pc = 0x5C340Cu32;
        loop {
            match pc {
            0x5C340C => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x24)); fl_b = 2;
                if fl_a == fl_b { pc = 0x5C3441; continue; }
                pc = 0x5C3412;
                continue;
            }
            0x5C3412 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_sub(0x1C)); fl_b = eax;
                eax = (eax & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5C342A; continue; }
                pc = 0x5C3420;
                continue;
            }
            0x5C3420 => {
                let tgt = self.m.r32(0x61A3DC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3426);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C3426); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C340C, 0x5C3426);
                edi = eax;
                pc = 0x5C342C;
                continue;
            }
            0x5C342A => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C342C;
                continue;
            }
            0x5C342C => {
                { let v = self.m.r32(ebp.wrapping_sub(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3436);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c7bdf(&mut r) { self.gen_bt.push(0x5C3436); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C340C, 0x5C3436);
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5C3441; continue; }
                pc = 0x5C343A;
                continue;
            }
            0x5C343A => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A2F4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3441);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C3441); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C340C, 0x5C3441);
                pc = 0x5C3441;
                continue;
            }
            0x5C3441 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c3442 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c3442(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C3442, 0);
        let mut pc = 0x5C3442u32;
        loop {
            match pc {
            0x5C3442 => {
                { let v = self.m.r32(esp.wrapping_add(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C344B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x5C344B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3442, 0x5C344B);
                eax = self.m.r32(eax.wrapping_add(0x78));
                ecx = self.m.r32(eax);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3455);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c3397(&mut r) { self.gen_bt.push(0x5C3455); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3442, 0x5C3455);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c34cb (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c34cb(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C34CB, 0);
        let mut pc = 0x5C34CBu32;
        loop {
            match pc {
            0x5C34CB => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x609834;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C34D7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d957a(&mut r) { self.gen_bt.push(0x5C34D7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C34CB, 0x5C34D7);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C34DC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c8424(&mut r) { self.gen_bt.push(0x5C34DC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C34CB, 0x5C34DC);
                esi = eax;
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5C3534; continue; }
                pc = 0x5C34E4;
                continue;
            }
            0x5C34E4 => {
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5C3534; continue; }
                pc = 0x5C34EA;
                continue;
            }
            0x5C34EA => {
                { let v = 0x5CDB34; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C34F4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0aa6(&mut r) { self.gen_bt.push(0x5C34F4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C34CB, 0x5C34F4);
                { let v = 0x60; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C34FD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ab8(&mut r) { self.gen_bt.push(0x5C34FD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C34CB, 0x5C34FD);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = eax;
                self.m.w32(ebp.wrapping_add(8), (ecx));
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5C3525; continue; }
                pc = 0x5C350B;
                continue;
            }
            0x5C350B => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x5CA19B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x5C3276; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x61C3A0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3523);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ce168(&mut r) { self.gen_bt.push(0x5C3523); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C34CB, 0x5C3523);
                pc = 0x5C3527;
                continue;
            }
            0x5C3525 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C3527;
                continue;
            }
            0x5C3527 => {
                { let v = (self.m.r32(ebp.wrapping_sub(4)) | 0xFFFFFFFF); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x14), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3534);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0aa6(&mut r) { self.gen_bt.push(0x5C3534); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C34CB, 0x5C3534);
                pc = 0x5C3534;
                continue;
            }
            0x5C3534 => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C353C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9619(&mut r) { self.gen_bt.push(0x5C353C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C34CB, 0x5C353C);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c353f (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c353f(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C353F, 0);
        let mut pc = 0x5C353Fu32;
        loop {
            match pc {
            0x5C353F => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3548);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c34cb(&mut r) { self.gen_bt.push(0x5C3548); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C353F, 0x5C3548);
                { let v = self.m.r32(esp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3555);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ce1f1(&mut r) { self.gen_bt.push(0x5C3555); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C353F, 0x5C3555);
                edi = eax;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C355F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c651d(&mut r) { self.gen_bt.push(0x5C355F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C353F, 0x5C355F);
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

    /// WA 0x5c3566 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c3566(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C3566, 0);
        let mut pc = 0x5C3566u32;
        loop {
            match pc {
            0x5C3566 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C356D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c34cb(&mut r) { self.gen_bt.push(0x5C356D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3566, 0x5C356D);
                ecx = eax;
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5C357D; continue; }
                pc = 0x5C3575;
                continue;
            }
            0x5C3575 => {
                let addo = 0x1C;
                ecx = ecx.wrapping_add(0x1C);
                fl_a = ecx; fl_b = addo;
                pc = 0x5CDF36;
                continue;
            }
            0x5C357D => {
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5CDF36 => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5CDF3F; continue; }
                pc = 0x5CDF3A;
                continue;
            }
            0x5CDF3A => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CDF3F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0be1(&mut r) { self.gen_bt.push(0x5CDF3F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3566, 0x5CDF3F);
                pc = 0x5CDF3F;
                continue;
            }
            0x5CDF3F => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ecx.wrapping_add(4));
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5CDF4B; continue; }
                pc = 0x5CDF47;
                continue;
            }
            0x5CDF47 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5CDF6D;
                continue;
            }
            0x5CDF4B => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0xC));
                eax = edi;
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_c = (eax >> (4 - 1)) & 1;
                eax = (eax >> (4 & 31));
                fl_a = eax; fl_b = 0;
                { let n = ((edx as u64) << 32) | eax as u64; let d = self.m.r32(ecx.wrapping_add(8)) as u64; if d == 0 { return Err(Gap::Insn(0x5CDF57)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                edx = self.m.r32(esi.wrapping_add(edx.wrapping_mul(4)));
                pc = 0x5CDF66;
                continue;
            }
            0x5CDF5F => {
                fl_a = self.m.r32(edx.wrapping_add(4)); fl_b = edi;
                if fl_a == fl_b { pc = 0x5CDF71; continue; }
                pc = 0x5CDF64;
                continue;
            }
            0x5CDF64 => {
                edx = self.m.r32(edx);
                pc = 0x5CDF66;
                continue;
            }
            0x5CDF66 => {
                fl_a = edx & edx; fl_b = 0;
                if fl_a != 0 { pc = 0x5CDF5F; continue; }
                pc = 0x5CDF6A;
                continue;
            }
            0x5CDF6A => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5CDF6C;
                continue;
            }
            0x5CDF6C => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5CDF6D;
                continue;
            }
            0x5CDF6D => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5CDF71 => {
                eax = self.m.r32(edx.wrapping_add(8));
                pc = 0x5CDF6C;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c3580 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c3580(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C3580, 0);
        let mut pc = 0x5C3580u32;
        loop {
            match pc {
            0x5C3580 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                fl_a = ebx & ebx; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                if fl_a != 0 { pc = 0x5C3590; continue; }
                pc = 0x5C358C;
                continue;
            }
            0x5C358C => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C35B4;
                continue;
            }
            0x5C3590 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3598);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c34cb(&mut r) { self.gen_bt.push(0x5C3598); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3580, 0x5C3598);
                edi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi.wrapping_add(0x1C);
                self.m.w32(esi.wrapping_add(0x20), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C35A6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ce0e8(&mut r) { self.gen_bt.push(0x5C35A6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3580, 0x5C35A6);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                self.m.w32(eax, (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C35B0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c651d(&mut r) { self.gen_bt.push(0x5C35B0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3580, 0x5C35B0);
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5C35B4;
                continue;
            }
            0x5C35B4 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c35b9 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c35b9(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C35B9, 0);
        let mut pc = 0x5C35B9u32;
        loop {
            match pc {
            0x5C35B9 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esi.wrapping_add(0x20));
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x5C35DE; continue; }
                pc = 0x5C35C4;
                continue;
            }
            0x5C35C4 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C35CB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c34cb(&mut r) { self.gen_bt.push(0x5C35CB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C35B9, 0x5C35CB);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C35DA; continue; }
                pc = 0x5C35CF;
                continue;
            }
            0x5C35CF => {
                { let v = self.m.r32(esi.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax.wrapping_add(0x1C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C35DA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cdf9d(&mut r) { self.gen_bt.push(0x5C35DA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C35B9, 0x5C35DA);
                pc = 0x5C35DA;
                continue;
            }
            0x5C35DA => {
                { let v = (self.m.r32(esi.wrapping_add(0x20)) & 0); self.m.w32(esi.wrapping_add(0x20), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x20)); fl_b = 0;
                pc = 0x5C35DE;
                continue;
            }
            0x5C35DE => {
                { let v = (self.m.r32(esi.wrapping_add(0x50)) & 0); self.m.w32(esi.wrapping_add(0x50), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x50)); fl_b = 0;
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

    /// WA 0x5c35e7 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c35e7(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C35E7, 0);
        let mut pc = 0x5C35E7u32;
        loop {
            match pc {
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
                self.m.ctx = (0x5C35E7, 0x5C0BFA);
                return Err(Gap::Insn(0x5C0BFA));
            }
            0x5C35E7 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x5C0BFB; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x6B1B7C;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C35F7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cd543(&mut r) { self.gen_bt.push(0x5C35F7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C35E7, 0x5C35F7);
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5C3602; continue; }
                pc = 0x5C35FD;
                continue;
            }
            0x5C35FD => {
                pc = 0x5C0BE1;
                continue;
            }
            0x5C3602 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3607);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x5C3607); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C35E7, 0x5C3607);
                fl_a = (((self.m.r8(eax.wrapping_add(0x14)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5C361F; continue; }
                pc = 0x5C360D;
                continue;
            }
            0x5C360D => {
                eax = self.m.r32(esi.wrapping_add(0x28));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C361F; continue; }
                pc = 0x5C3614;
                continue;
            }
            0x5C3614 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A420);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C361B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C361B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C35E7, 0x5C361B);
                { let v = (self.m.r32(esi.wrapping_add(0x28)) & 0); self.m.w32(esi.wrapping_add(0x28), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x28)); fl_b = 0;
                pc = 0x5C361F;
                continue;
            }
            0x5C361F => {
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5C362D; continue; }
                pc = 0x5C3625;
                continue;
            }
            0x5C3625 => {
                { let v = (self.m.r32(esi.wrapping_add(0x14)) & 0); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = 0;
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5C362D => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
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

    /// WA 0x5c377e (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c377e(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C377E, 0);
        let mut pc = 0x5C377Eu32;
        loop {
            match pc {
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
                self.m.ctx = (0x5C377E, 0x5C0BFA);
                return Err(Gap::Insn(0x5C0BFA));
            }
            0x5C377E => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi.wrapping_add(0x20));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = edi;
                if fl_a != fl_b { pc = 0x5C3798; continue; }
                pc = 0x5C378B;
                continue;
            }
            0x5C378B => {
                fl_a = self.m.r32(esi.wrapping_add(0x50)); fl_b = edi;
                if fl_a != fl_b { pc = 0x5C3794; continue; }
                pc = 0x5C3790;
                continue;
            }
            0x5C3790 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C37D8;
                continue;
            }
            0x5C3794 => {
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x5C37B2; continue; }
                pc = 0x5C3798;
                continue;
            }
            0x5C3798 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C379E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c34cb(&mut r) { self.gen_bt.push(0x5C379E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C377E, 0x5C379E);
                fl_a = eax; fl_b = edi;
                if fl_a != fl_b { pc = 0x5C37A7; continue; }
                pc = 0x5C37A2;
                continue;
            }
            0x5C37A2 => {
                pc = 0x5C0BE1;
                continue;
            }
            0x5C37A7 => {
                { let v = self.m.r32(esi.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax.wrapping_add(0x1C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C37B2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cdf36(&mut r) { self.gen_bt.push(0x5C37B2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C377E, 0x5C37B2);
                pc = 0x5C37B2;
                continue;
            }
            0x5C37B2 => {
                eax = self.m.r32(esi.wrapping_add(0x20));
                fl_a = eax; fl_b = edi;
                if fl_a != fl_b { pc = 0x5C37BE; continue; }
                pc = 0x5C37B9;
                continue;
            }
            0x5C37B9 => {
                fl_a = self.m.r32(esi.wrapping_add(0x50)); fl_b = edi;
                if fl_a == fl_b { pc = 0x5C37D6; continue; }
                pc = 0x5C37BE;
                continue;
            }
            0x5C37BE => {
                fl_a = self.m.r32(esi.wrapping_add(0x50)); fl_b = edi;
                if fl_a != fl_b { pc = 0x5C37CC; continue; }
                pc = 0x5C37C3;
                continue;
            }
            0x5C37C3 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A534);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C37CA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C37CA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C377E, 0x5C37CA);
                pc = 0x5C37D4;
                continue;
            }
            0x5C37CC => {
                ecx = self.m.r32(esi.wrapping_add(0x50));
                eax = self.m.r32(ecx);
                let tgt = self.m.r32(eax.wrapping_add(0x58));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C37D4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C37D4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C377E, 0x5C37D4);
                pc = 0x5C37D4;
                continue;
            }
            0x5C37D4 => {
                edi = eax;
                pc = 0x5C37D6;
                continue;
            }
            0x5C37D6 => {
                eax = edi;
                pc = 0x5C37D8;
                continue;
            }
            0x5C37D8 => {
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

    /// WA 0x5c38a1 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c38a1(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C38A1, 0);
        let mut pc = 0x5C38A1u32;
        loop {
            match pc {
            0x5C38A1 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x10));
                esi = self.m.r32(edi);
                pc = 0x5C38D3;
                continue;
            }
            0x5C38AB => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C38B1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c3566(&mut r) { self.gen_bt.push(0x5C38B1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C38A1, 0x5C38B1);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C38C4; continue; }
                pc = 0x5C38B5;
                continue;
            }
            0x5C38B5 => {
                edx = self.m.r32(eax);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = self.m.r32(edx.wrapping_add(0x100));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C38C0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C38C0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C38A1, 0x5C38C0);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C38DE; continue; }
                pc = 0x5C38C4;
                continue;
            }
            0x5C38C4 => {
                fl_a = esi; fl_b = self.m.r32(esp.wrapping_add(0xC));
                if fl_a == fl_b { pc = 0x5C38D7; continue; }
                pc = 0x5C38CA;
                continue;
            }
            0x5C38CA => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A634);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C38D1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C38D1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C38A1, 0x5C38D1);
                esi = eax;
                pc = 0x5C38D3;
                continue;
            }
            0x5C38D3 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5C38AB; continue; }
                pc = 0x5C38D7;
                continue;
            }
            0x5C38D7 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C38D9;
                continue;
            }
            0x5C38D9 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5C38DE => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x5C38D9;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c38e3 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c38e3(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C38E3, 0);
        let mut pc = 0x5C38E3u32;
        loop {
            match pc {
            0x5C38E3 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                { let v = 0x5C0BFB; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x6B1B7C;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C38F5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cd543(&mut r) { self.gen_bt.push(0x5C38F5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C38E3, 0x5C38F5);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C38FE; continue; }
                pc = 0x5C38F9;
                continue;
            }
            0x5C38F9 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C38FE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0be1(&mut r) { self.gen_bt.push(0x5C38FE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C38E3, 0x5C38FE);
                pc = 0x5C38FE;
                continue;
            }
            0x5C38FE => {
                { let v = self.m.r32(esp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi);
                { let v = self.m.r32(eax.wrapping_add(0x64)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                { let v = self.m.r32(eax.wrapping_add(0x60)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(eax.wrapping_add(0x5C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(edx.wrapping_add(0x118));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3915);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C3915); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C38E3, 0x5C3915);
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

    /// WA 0x5c3ab3 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c3ab3(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C3AB3, 0);
        let mut pc = 0x5C3AB3u32;
        loop {
            match pc {
            0x5C3AB3 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3AC3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x5C3AC3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3AB3, 0x5C3AC3);
                eax = self.m.r32(eax.wrapping_add(0x78));
                ecx = self.m.r32(eax);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3ACD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c336d(&mut r) { self.gen_bt.push(0x5C3ACD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3AB3, 0x5C3ACD);
                fl_a = self.m.r32(eax); fl_b = edi;
                if fl_a == fl_b { pc = 0x5C3AE2; continue; }
                pc = 0x5C3AD1;
                continue;
            }
            0x5C3AD1 => {
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3AD9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c3442(&mut r) { self.gen_bt.push(0x5C3AD9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3AB3, 0x5C3AD9);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C3B03; continue; }
                pc = 0x5C3ADD;
                continue;
            }
            0x5C3ADD => {
                edi = self.m.r32(ebp.wrapping_add(0xC));
                pc = 0x5C3B03;
                continue;
            }
            0x5C3AE2 => {
                eax = self.m.r32(ebp.wrapping_add(0xC));
                eax = eax & 0x3FC0;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = self.m.r32(ebp.wrapping_add(0xC));
                if fl_a != fl_b { pc = 0x5C3B03; continue; }
                pc = 0x5C3AEF;
                continue;
            }
            0x5C3AEF => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3AF4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x5C3AF4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3AB3, 0x5C3AF4);
                eax = self.m.r32(eax.wrapping_add(0x78));
                ecx = self.m.r32(eax);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3AFE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c32f9(&mut r) { self.gen_bt.push(0x5C3AFE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3AB3, 0x5C3AFE);
                edi = 0x3FC0;
                pc = 0x5C3B03;
                continue;
            }
            0x5C3B03 => {
                eax = edi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c3b0a (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c3b0a(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C3B0A, 0);
        let mut pc = 0x5C3B0Au32;
        loop {
            match pc {
            0x5C3B0A => {
                { let v = 0xC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3B11);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ccfbd(&mut r) { self.gen_bt.push(0x5C3B11); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3B0A, 0x5C3B11);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C3B1C; continue; }
                pc = 0x5C3B15;
                continue;
            }
            0x5C3B15 => {
                self.m.w32(eax, (0x61C800));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5C3B1C => {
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

    /// WA 0x5c3b1f (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c3b1f(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C3B1F, 0);
        let mut pc = 0x5C3B1Fu32;
        loop {
            match pc {
            0x5C3B1F => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                fl_a = self.m.r32(ebp.wrapping_add(0x10)) & 0x10000000; fl_b = 0;
                if fl_a != 0 { pc = 0x5C3B97; continue; }
                pc = 0x5C3B2E;
                continue;
            }
            0x5C3B2E => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(8));
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3B39);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c631c(&mut r) { self.gen_bt.push(0x5C3B39); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3B1F, 0x5C3B39);
                fl_a = eax & 0x50000000; fl_b = 0;
                if fl_a != 0 { pc = 0x5C3B96; continue; }
                pc = 0x5C3B40;
                continue;
            }
            0x5C3B40 => {
                eax = ebp.wrapping_sub(0x10);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A620);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3B4D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C3B4D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3B1F, 0x5C3B4D);
                eax = self.m.r32(ebp.wrapping_add(0xC));
                ecx = self.m.r32(eax);
                fl_a = ecx; fl_b = self.m.r32(ebp.wrapping_sub(0x10));
                if fl_a != fl_b { pc = 0x5C3B96; continue; }
                pc = 0x5C3B57;
                continue;
            }
            0x5C3B57 => {
                eax = self.m.r32(eax.wrapping_add(4));
                fl_a = eax; fl_b = self.m.r32(ebp.wrapping_sub(0xC));
                if fl_a != fl_b { pc = 0x5C3B96; continue; }
                pc = 0x5C3B5F;
                continue;
            }
            0x5C3B5F => {
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A48C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3B6A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C3B6A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3B1F, 0x5C3B6A);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3B70);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c353f(&mut r) { self.gen_bt.push(0x5C3B70); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3B1F, 0x5C3B70);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C3B7F; continue; }
                pc = 0x5C3B74;
                continue;
            }
            0x5C3B74 => {
                ecx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3B7B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c645f(&mut r) { self.gen_bt.push(0x5C3B7B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3B1F, 0x5C3B7B);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C3B96; continue; }
                pc = 0x5C3B7F;
                continue;
            }
            0x5C3B7F => {
                eax = self.m.r32(esi);
                ecx = esi;
                let tgt = self.m.r32(eax.wrapping_add(0x11C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3B89);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C3B89); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3B1F, 0x5C3B89);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C3B96; continue; }
                pc = 0x5C3B8D;
                continue;
            }
            0x5C3B8D => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3B96);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c2f13(&mut r) { self.gen_bt.push(0x5C3B96); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3B1F, 0x5C3B96);
                pc = 0x5C3B96;
                continue;
            }
            0x5C3B96 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5C3B97;
                continue;
            }
            0x5C3B97 => {
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c3b9b (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c3b9b(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C3B9B, 0);
        let mut pc = 0x5C3B9Bu32;
        loop {
            match pc {
            0x5C3B9B => {
                { let v = 0x38; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x6093CA;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3BA7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d95ad(&mut r) { self.gen_bt.push(0x5C3BA7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3B9B, 0x5C3BA7);
                { let v = 0x5C0BFB; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x6B1B7C;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3BB6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cd543(&mut r) { self.gen_bt.push(0x5C3BB6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3B9B, 0x5C3BB6);
                ebx = eax;
                eax = 0;
                fl_a = 0; fl_b = 0;
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebx; fl_b = edx;
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                self.m.w32(ebp.wrapping_sub(0x18), (ebx));
                fl_a = eax; fl_b = edx;
                if fl_a != fl_b { pc = 0x5C3BCD; continue; }
                pc = 0x5C3BC8;
                continue;
            }
            0x5C3BC8 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3BCD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0be1(&mut r) { self.gen_bt.push(0x5C3BCD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3B9B, 0x5C3BCD);
                pc = 0x5C3BCD;
                continue;
            }
            0x5C3BCD => {
                eax = ebx.wrapping_add(0x58);
                { let v = 7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = ebp.wrapping_sub(0x44);
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                edi = self.m.r32(ebp.wrapping_add(0x10));
                fl_a = edi; fl_b = 2;
                esi = self.m.r32(ebp.wrapping_add(8));
                self.m.w32(eax, (ecx));
                eax = self.m.r32(ebp.wrapping_add(0x14));
                self.m.w32(ebx.wrapping_add(0x60), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x18));
                self.m.w32(ebx.wrapping_add(0x5C), (edi));
                self.m.w32(ebx.wrapping_add(0x64), (eax));
                self.m.w32(ebp.wrapping_sub(4), (edx));
                if fl_a != fl_b { pc = 0x5C3C0A; continue; }
                pc = 0x5C3BFC;
                continue;
            }
            0x5C3BFC => {
                fl_a = self.m.r32(esi.wrapping_add(0x4C)); fl_b = edx;
                if fl_a == fl_b { pc = 0x5C3C0A; continue; }
                pc = 0x5C3C01;
                continue;
            }
            0x5C3C01 => {
                ecx = self.m.r32(esi.wrapping_add(0x4C));
                eax = self.m.r32(ecx);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(eax.wrapping_add(0x60));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3C0A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C3C0A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3B9B, 0x5C3C0A);
                pc = 0x5C3C0A;
                continue;
            }
            0x5C3C0A => {
                { let v = (self.m.r32(ebp.wrapping_add(8)) & 0); self.m.w32(ebp.wrapping_add(8), v); }
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = 0;
                fl_a = edi; fl_b = 0x110;
                if fl_a != fl_b { pc = 0x5C3C24; continue; }
                pc = 0x5C3C16;
                continue;
            }
            0x5C3C16 => {
                eax = ebp.wrapping_add(8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x28);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3C24);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c2248(&mut r) { self.gen_bt.push(0x5C3C24); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3B9B, 0x5C3C24);
                pc = 0x5C3C24;
                continue;
            }
            0x5C3C24 => {
                { let v = self.m.r32(ebp.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi);
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(eax.wrapping_add(0x108));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3C35);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C3C35); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3B9B, 0x5C3C35);
                fl_a = edi; fl_b = 0x110;
                self.m.w32(ebp.wrapping_add(0x18), (eax));
                if fl_a != fl_b { pc = 0x5C3C78; continue; }
                pc = 0x5C3C40;
                continue;
            }
            0x5C3C40 => {
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x28);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3C4D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c3b1f(&mut r) { self.gen_bt.push(0x5C3C4D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3B9B, 0x5C3C4D);
                pc = 0x5C3C78;
                continue;
            }
            0x5C3C78 => {
                eax = self.m.r32(ebp.wrapping_add(0x18));
                { let v = 7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebx.wrapping_add(0x58);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = ebp.wrapping_sub(0x44);
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3C8B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9619(&mut r) { self.gen_bt.push(0x5C3C8B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3B9B, 0x5C3C8B);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c3c8e (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c3c8e(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C3C8E, 0);
        let mut pc = 0x5C3C8Eu32;
        loop {
            match pc {
            0x5C3C8E => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = 0x360;
                if fl_a != fl_b { pc = 0x5C3C9F; continue; }
                pc = 0x5C3C9A;
                continue;
            }
            0x5C3C9A => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x5C3CD5;
                continue;
            }
            0x5C3C9F => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3CA9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c3566(&mut r) { self.gen_bt.push(0x5C3CA9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3C8E, 0x5C3CA9);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C3CC4; continue; }
                pc = 0x5C3CAD;
                continue;
            }
            0x5C3CAD => {
                fl_a = self.m.r32(eax.wrapping_add(0x20)); fl_b = esi;
                if fl_a != fl_b { pc = 0x5C3CC4; continue; }
                pc = 0x5C3CB2;
                continue;
            }
            0x5C3CB2 => {
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3CC2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c3b9b(&mut r) { self.gen_bt.push(0x5C3CC2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3C8E, 0x5C3CC2);
                pc = 0x5C3CD4;
                continue;
            }
            0x5C3CC4 => {
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A438);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3CD4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C3CD4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3C8E, 0x5C3CD4);
                pc = 0x5C3CD4;
                continue;
            }
            0x5C3CD4 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5C3CD5;
                continue;
            }
            0x5C3CD5 => {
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

    /// WA 0x5c3cd9 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c3cd9(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C3CD9, 0);
        let mut pc = 0x5C3CD9u32;
        loop {
            match pc {
            0x5C3CD9 => {
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x6093ED;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3CE5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d957a(&mut r) { self.gen_bt.push(0x5C3CE5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3CD9, 0x5C3CE5);
                esi = ecx;
                self.m.w32(ebp.wrapping_sub(0x10), (esi));
                self.m.w32(esi, (0x61C694));
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x20)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5C3D1F; continue; }
                pc = 0x5C3CFA;
                continue;
            }
            0x5C3CFA => {
                fl_a = esi; fl_b = 0x6B19E8;
                if fl_a == fl_b { pc = 0x5C3D1F; continue; }
                pc = 0x5C3D02;
                continue;
            }
            0x5C3D02 => {
                fl_a = esi; fl_b = 0x6B1A40;
                if fl_a == fl_b { pc = 0x5C3D1F; continue; }
                pc = 0x5C3D0A;
                continue;
            }
            0x5C3D0A => {
                fl_a = esi; fl_b = 0x6B1A98;
                if fl_a == fl_b { pc = 0x5C3D1F; continue; }
                pc = 0x5C3D12;
                continue;
            }
            0x5C3D12 => {
                fl_a = esi; fl_b = 0x6B1AF0;
                if fl_a == fl_b { pc = 0x5C3D1F; continue; }
                pc = 0x5C3D1A;
                continue;
            }
            0x5C3D1A => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3D1F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c377e(&mut r) { self.gen_bt.push(0x5C3D1F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3CD9, 0x5C3D1F);
                pc = 0x5C3D1F;
                continue;
            }
            0x5C3D1F => {
                ecx = self.m.r32(esi.wrapping_add(0x4C));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5C3D2D; continue; }
                pc = 0x5C3D26;
                continue;
            }
            0x5C3D26 => {
                eax = self.m.r32(ecx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(eax.wrapping_add(4));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3D2D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C3D2D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3CD9, 0x5C3D2D);
                pc = 0x5C3D2D;
                continue;
            }
            0x5C3D2D => {
                eax = self.m.r32(esi.wrapping_add(0x50));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C3D3D; continue; }
                pc = 0x5C3D34;
                continue;
            }
            0x5C3D34 => {
                fl_a = self.m.r32(eax.wrapping_add(0x28)); fl_b = esi;
                if fl_a != fl_b { pc = 0x5C3D3D; continue; }
                pc = 0x5C3D39;
                continue;
            }
            0x5C3D39 => {
                { let v = (self.m.r32(eax.wrapping_add(0x28)) & 0); self.m.w32(eax.wrapping_add(0x28), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x28)); fl_b = 0;
                pc = 0x5C3D3D;
                continue;
            }
            0x5C3D3D => {
                { let v = (self.m.r32(ebp.wrapping_sub(4)) | 0xFFFFFFFF); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3D48);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c68f2(&mut r) { self.gen_bt.push(0x5C3D48); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3CD9, 0x5C3D48);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3D4D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9619(&mut r) { self.gen_bt.push(0x5C3D4D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3CD9, 0x5C3D4D);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c3dfe (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c3dfe(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C3DFE, 0);
        let mut pc = 0x5C3DFEu32;
        loop {
            match pc {
            0x5C3DFE => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5C3E09; continue; }
                pc = 0x5C3E02;
                continue;
            }
            0x5C3E02 => {
                eax = self.m.r32(ecx.wrapping_add(0x20));
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C3E0C; continue; }
                pc = 0x5C3E09;
                continue;
            }
            0x5C3E09 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5C3E0C => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(0x61A634);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5C3E28;
                continue;
            }
            0x5C3E17 => {
                eax = self.m.r32(esi);
                ecx = esi;
                let tgt = self.m.r32(eax.wrapping_add(0x120));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3E21);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C3E21); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3DFE, 0x5C3E21);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C3E39; continue; }
                pc = 0x5C3E25;
                continue;
            }
            0x5C3E25 => {
                { let v = self.m.r32(esi.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5C3E28;
                continue;
            }
            0x5C3E28 => {
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3E2A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C3E2A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3DFE, 0x5C3E2A);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3E30);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c353f(&mut r) { self.gen_bt.push(0x5C3E30); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3DFE, 0x5C3E30);
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5C3E17; continue; }
                pc = 0x5C3E36;
                continue;
            }
            0x5C3E36 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5C3E39 => {
                eax = esi;
                pc = 0x5C3E36;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c3e3d (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c3e3d(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C3E3D, 0);
        let mut pc = 0x5C3E3Du32;
        loop {
            match pc {
            0x5C3E3D => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5C3E4A; continue; }
                pc = 0x5C3E44;
                continue;
            }
            0x5C3E44 => {
                fl_a = self.m.r32(esi.wrapping_add(0x20)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5C3E4E; continue; }
                pc = 0x5C3E4A;
                continue;
            }
            0x5C3E4A => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5C3E4E => {
                eax = self.m.r32(esi);
                let tgt = self.m.r32(eax.wrapping_add(0x120));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3E56);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C3E56); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3E3D, 0x5C3E56);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C3E63; continue; }
                pc = 0x5C3E5A;
                continue;
            }
            0x5C3E5A => {
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3E61);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c3dfe(&mut r) { self.gen_bt.push(0x5C3E61); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3E3D, 0x5C3E61);
                esi = eax;
                pc = 0x5C3E63;
                continue;
            }
            0x5C3E63 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5C3E78; continue; }
                pc = 0x5C3E67;
                continue;
            }
            0x5C3E67 => {
                ecx = esi;
                pc = 0x5C3E6F;
                continue;
            }
            0x5C3E6B => {
                esi = eax;
                ecx = eax;
                pc = 0x5C3E6F;
                continue;
            }
            0x5C3E6F => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3E74);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c3dfe(&mut r) { self.gen_bt.push(0x5C3E74); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3E3D, 0x5C3E74);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C3E6B; continue; }
                pc = 0x5C3E78;
                continue;
            }
            0x5C3E78 => {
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

    /// WA 0x5c3e7c (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c3e7c(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C3E7C, 0);
        let mut pc = 0x5C3E7Cu32;
        loop {
            match pc {
            0x5C3E7C => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(0x61A4A8);
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3E8C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C3E8C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3E7C, 0x5C3E8C);
                pc = 0x5C3EED;
                continue;
            }
            0x5C3E8E => {
                fl_a = self.m.r32(ebp.wrapping_add(0x1C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5C3EB2; continue; }
                pc = 0x5C3E94;
                continue;
            }
            0x5C3E94 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3E9A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c3566(&mut r) { self.gen_bt.push(0x5C3E9A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3E7C, 0x5C3E9A);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C3EC2; continue; }
                pc = 0x5C3E9E;
                continue;
            }
            0x5C3E9E => {
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(eax.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3EB0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c3b9b(&mut r) { self.gen_bt.push(0x5C3EB0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3E7C, 0x5C3EB0);
                pc = 0x5C3EC2;
                continue;
            }
            0x5C3EB2 => {
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A65C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3EC2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C3EC2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3E7C, 0x5C3EC2);
                pc = 0x5C3EC2;
                continue;
            }
            0x5C3EC2 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x18)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5C3EE4; continue; }
                pc = 0x5C3EC8;
                continue;
            }
            0x5C3EC8 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3ECB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C3ECB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3E7C, 0x5C3ECB);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C3EE4; continue; }
                pc = 0x5C3ECF;
                continue;
            }
            0x5C3ECF => {
                { let v = self.m.r32(ebp.wrapping_add(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3EE4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c3e7c(&mut r) { self.gen_bt.push(0x5C3EE4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3E7C, 0x5C3EE4);
                pc = 0x5C3EE4;
                continue;
            }
            0x5C3EE4 => {
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A48C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3EED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C3EED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3E7C, 0x5C3EED);
                pc = 0x5C3EED;
                continue;
            }
            0x5C3EED => {
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5C3E8E; continue; }
                pc = 0x5C3EF3;
                continue;
            }
            0x5C3EF3 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x5c3ef9 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c3ef9(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C3EF9, 0);
        let mut pc = 0x5C3EF9u32;
        loop {
            match pc {
            0x5C3EF9 => {
                { let v = 0x54; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x609410;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3F05);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d957a(&mut r) { self.gen_bt.push(0x5C3F05); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3EF9, 0x5C3F05);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3F0C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c34cb(&mut r) { self.gen_bt.push(0x5C3F0C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3EF9, 0x5C3F0C);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C3F14; continue; }
                pc = 0x5C3F10;
                continue;
            }
            0x5C3F10 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C3F91;
                continue;
            }
            0x5C3F14 => {
                edi = self.m.r32(ebp.wrapping_add(8));
                esi = eax.wrapping_add(0x1C);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3F22);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cdf36(&mut r) { self.gen_bt.push(0x5C3F22); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3EF9, 0x5C3F22);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C3F87; continue; }
                pc = 0x5C3F26;
                continue;
            }
            0x5C3F26 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A634);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3F2D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C3F2D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3EF9, 0x5C3F2D);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3F35);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cdf36(&mut r) { self.gen_bt.push(0x5C3F35); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3EF9, 0x5C3F35);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C3F10; continue; }
                pc = 0x5C3F39;
                continue;
            }
            0x5C3F39 => {
                eax = self.m.r32(eax.wrapping_add(0x4C));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C3F10; continue; }
                pc = 0x5C3F40;
                continue;
            }
            0x5C3F40 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax.wrapping_add(0x24);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3F49);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cdf36(&mut r) { self.gen_bt.push(0x5C3F49); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3EF9, 0x5C3F49);
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5C3F10; continue; }
                pc = 0x5C3F4F;
                continue;
            }
            0x5C3F4F => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(0x60);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3F58);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c17d2(&mut r) { self.gen_bt.push(0x5C3F58); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3EF9, 0x5C3F58);
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                ecx = ebp.wrapping_sub(0x60);
                self.m.w32(ebp.wrapping_sub(0x10), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3F6A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c38e3(&mut r) { self.gen_bt.push(0x5C3F6A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3EF9, 0x5C3F6A);
                { let v = (self.m.r32(ebp.wrapping_sub(0x40)) & 0); self.m.w32(ebp.wrapping_sub(0x40), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x40)); fl_b = 0;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                ecx = (ecx & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                { let v = (self.m.r32(ebp.wrapping_sub(4)) | 0xFFFFFFFF); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                esi = ecx;
                ecx = ebp.wrapping_sub(0x60);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3F83);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c3cd9(&mut r) { self.gen_bt.push(0x5C3F83); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3EF9, 0x5C3F83);
                eax = esi;
                pc = 0x5C3F91;
                continue;
            }
            0x5C3F87 => {
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3F91);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c38e3(&mut r) { self.gen_bt.push(0x5C3F91); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3EF9, 0x5C3F91);
                pc = 0x5C3F91;
                continue;
            }
            0x5C3F91 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3F96);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9619(&mut r) { self.gen_bt.push(0x5C3F96); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3EF9, 0x5C3F96);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c3ff0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c3ff0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C3FF0, 0);
        let mut pc = 0x5C3FF0u32;
        loop {
            match pc {
            0x5C3FF0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C3FFC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c3580(&mut r) { self.gen_bt.push(0x5C3FFC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3FF0, 0x5C3FFC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C402E; continue; }
                pc = 0x5C4000;
                continue;
            }
            0x5C4000 => {
                eax = self.m.r32(esi);
                ecx = esi;
                let tgt = self.m.r32(eax.wrapping_add(0x50));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4007);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C4007); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3FF0, 0x5C4007);
                eax = self.m.r32(esi);
                ecx = esi;
                let tgt = self.m.r32(eax.wrapping_add(0xF0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4011);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C4011); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3FF0, 0x5C4011);
                { let v = 0x5C3C8E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xFFFFFFFC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                let tgt = self.m.r32(0x61A654);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4024);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C4024); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C3FF0, 0x5C4024);
                fl_a = self.m.r32(esi); fl_b = 0;
                if fl_a != fl_b { pc = 0x5C402B; continue; }
                pc = 0x5C4029;
                continue;
            }
            0x5C4029 => {
                self.m.w32(esi, (eax));
                pc = 0x5C402B;
                continue;
            }
            0x5C402B => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x5C402E;
                continue;
            }
            0x5C402E => {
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

    /// WA 0x5c0ab8: the hand-written shim `sh_malloc`, below the caller's stack (it may enter
    /// transliterated code again)
    pub(in crate::wa) fn f_5c0ab8(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let sp_save = self.gen_sp;
        self.gen_sp = r.esp;
        let res = self.sh_malloc(r);
        self.gen_sp = sp_save;
        res
    }

    /// WA 0x5c0ae3: the hand-written shim `sh_malloc`, below the caller's stack (it may enter
    /// transliterated code again)
    pub(in crate::wa) fn f_5c0ae3(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let sp_save = self.gen_sp;
        self.gen_sp = r.esp;
        let res = self.sh_malloc(r);
        self.gen_sp = sp_save;
        res
    }

    /// WA 0x5c0ae8: the hand-written shim `sh_free`, below the caller's stack (it may enter
    /// transliterated code again)
    pub(in crate::wa) fn f_5c0ae8(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let sp_save = self.gen_sp;
        self.gen_sp = r.esp;
        let res = self.sh_free(r);
        self.gen_sp = sp_save;
        res
    }

}
