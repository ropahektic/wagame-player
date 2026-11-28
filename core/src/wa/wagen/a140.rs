//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x500070 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_500070(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x500070, 0);
        let mut pc = 0x500070u32;
        loop {
            match pc {
            0x500070 => {
                eax = self.m.r32(esp.wrapping_add(4));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x500079);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_501980(&mut r) { self.gen_bt.push(0x500079); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x500070, 0x500079);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x500080 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_500080(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x500080, 0);
        let mut pc = 0x500080u32;
        loop {
            match pc {
            0x500080 => {
                edx = self.m.r32(esp.wrapping_add(4));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x500089);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_501a20(&mut r) { self.gen_bt.push(0x500089); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x500080, 0x500089);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x500090 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_500090(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x500090, 0);
        let mut pc = 0x500090u32;
        loop {
            match pc {
            0x500090 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                fl_a = self.m.r32(esi.wrapping_add(0x48)); fl_b = 0;
                if fl_a == fl_b { pc = 0x50009F; continue; }
                pc = 0x500099;
                continue;
            }
            0x500099 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x50009F => {
                eax = self.m.r32(esi.wrapping_add(0x4C));
                ecx = self.m.r32(esp.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5000AD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x5000AD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x500090, 0x5000AD);
                edx = self.m.r32(esi.wrapping_add(0x4C));
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x90)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x90), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x90)); fl_b = addo;
                eax = self.m.r32(esp.wrapping_add(0xC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5000C1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x5000C1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x500090, 0x5000C1);
                ecx = self.m.r32(esp.wrapping_add(0x10));
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x94)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x94), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x94)); fl_b = addo;
                let addo = ecx;
                { let v = (self.m.r32(esi.wrapping_add(0x98)).wrapping_add(ecx)); self.m.w32(esi.wrapping_add(0x98), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x98)); fl_b = addo;
                eax = 1;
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

    /// WA 0x5000e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5000e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5000E0, 0);
        let mut pc = 0x5000E0u32;
        loop {
            match pc {
            0x5000E0 => {
                eax = self.m.r32(esp.wrapping_add(4));
                edx = self.m.r32(esp.wrapping_add(8));
                let addo = eax;
                { let v = (self.m.r32(ecx.wrapping_add(0x90)).wrapping_add(eax)); self.m.w32(ecx.wrapping_add(0x90), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x90)); fl_b = addo;
                let addo = edx;
                { let v = (self.m.r32(ecx.wrapping_add(0x94)).wrapping_add(edx)); self.m.w32(ecx.wrapping_add(0x94), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x94)); fl_b = addo;
                eax = 1;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x500100 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_500100(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x500100, 0);
        let mut pc = 0x500100u32;
        loop {
            match pc {
            0x500100 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0xC4;
                eax = self.m.r32(esp.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) < (fl_b as i32) { pc = 0x500147; continue; }
                pc = 0x50011C;
                continue;
            }
            0x50011C => {
                eax = self.m.r32(eax);
                fl_a = eax; fl_b = ebp;
                ebx = eax.wrapping_add(ecx.wrapping_mul(1));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x500136; continue; }
                pc = 0x500125;
                continue;
            }
            0x500125 => {
                fl_a = ecx; fl_b = ebp;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x500134; continue; }
                pc = 0x500129;
                continue;
            }
            0x500129 => {
                fl_a = ebx; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x500134; continue; }
                pc = 0x50012D;
                continue;
            }
            0x50012D => {
                ebx = 0x80000000;
                pc = 0x50014B;
                continue;
            }
            0x500134 => {
                fl_a = eax; fl_b = ebp;
                pc = 0x500136;
                continue;
            }
            0x500136 => {
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x50014B; continue; }
                pc = 0x500138;
                continue;
            }
            0x500138 => {
                fl_a = ecx; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x50014B; continue; }
                pc = 0x50013C;
                continue;
            }
            0x50013C => {
                fl_a = ebx; fl_b = ebp;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50014B; continue; }
                pc = 0x500140;
                continue;
            }
            0x500140 => {
                ebx = 0x7FFFFFFF;
                pc = 0x50014B;
                continue;
            }
            0x500147 => {
                ebx = self.m.r32(eax);
                let addo = ecx;
                ebx = ebx.wrapping_add(ecx);
                fl_a = ebx; fl_b = addo;
                pc = 0x50014B;
                continue;
            }
            0x50014B => {
                eax = self.m.r32(edx.wrapping_add(0x528));
                ecx = self.m.r32(esp.wrapping_add(0x18));
                edi = self.m.r32(ecx);
                edx = self.m.r32(esi.wrapping_add(0x34));
                ecx = self.m.r32(esi.wrapping_add(0xDC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50016B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb9d0(&mut r) { self.gen_bt.push(0x50016B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x500100, 0x50016B);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5001D1; continue; }
                pc = 0x50016F;
                continue;
            }
            0x50016F => {
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5001B0; continue; }
                pc = 0x500175;
                continue;
            }
            0x500175 => {
                pc = 0x500180;
                continue;
            }
            0x500180 => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x528));
                ecx = self.m.r32(esi.wrapping_add(0x34));
                edx = self.m.r32(esi.wrapping_add(0xDC));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = edi; fl_b = 0x10000;
                edi = edi.wrapping_sub(0x10000);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5001A3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb9d0(&mut r) { self.gen_bt.push(0x5001A3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x500100, 0x5001A3);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5001B9; continue; }
                pc = 0x5001A7;
                continue;
            }
            0x5001A7 => {
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = ebp; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x500180; continue; }
                pc = 0x5001B0;
                continue;
            }
            0x5001B0 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5001B9 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(esp.wrapping_add(0x18));
                self.m.w32(eax, (ebx));
                self.m.w32(ecx, (edi));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5001D1 => {
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = ebp;
                self.m.w32(esp.wrapping_add(0xC), (ebp));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x50021A; continue; }
                pc = 0x5001DB;
                continue;
            }
            0x5001DB => {
                pc = 0x5001E0;
                continue;
            }
            0x5001E0 => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x528));
                ecx = self.m.r32(esi.wrapping_add(0x34));
                edx = self.m.r32(esi.wrapping_add(0xDC));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = edi.wrapping_add(0x10000);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x500203);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb9d0(&mut r) { self.gen_bt.push(0x500203); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x500100, 0x500203);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5001B9; continue; }
                pc = 0x500207;
                continue;
            }
            0x500207 => {
                eax = self.m.r32(esp.wrapping_add(0xC));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                edi = ebp;
                self.m.w32(esp.wrapping_add(0xC), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5001E0; continue; }
                pc = 0x50021A;
                continue;
            }
            0x50021A => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(edx, (ebx));
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x500230 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_500230(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x500230, 0);
        let mut pc = 0x500230u32;
        loop {
            match pc {
            0x500230 => {
                fl_a = esp; fl_b = 0x14;
                esp = esp.wrapping_sub(0x14);
                ecx = self.m.r32(esp.wrapping_add(0x18));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x20));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esp.wrapping_add(0x30));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax, (ebp));
                edi = self.m.r32(esi.wrapping_add(0x34));
                edx = self.m.r32(esi.wrapping_add(0x2C));
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x34), (2));
                eax = self.m.r32(edx.wrapping_add(0x528));
                edx = self.m.r32(esi.wrapping_add(0xDC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebx.wrapping_add(0x10000);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x2C), (ebp));
                self.m.w32(esp.wrapping_add(0x30), (ecx));
                self.m.w32(esp.wrapping_add(0x28), (ebx));
                self.m.w32(esp.wrapping_add(0x38), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x500284);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb9d0(&mut r) { self.gen_bt.push(0x500284); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x500230, 0x500284);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x500297; continue; }
                pc = 0x500288;
                continue;
            }
            0x500288 => {
                self.m.w32(esi.wrapping_add(0x34), (edi));
                pc = 0x50028B;
                continue;
            }
            0x50028B => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x500297 => {
                self.m.w32(esp.wrapping_add(0x1C), (ebp));
                pc = 0x5002A0;
                continue;
            }
            0x5002A0 => {
                eax = self.m.r32(esp.wrapping_add(0x30));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x14);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x20);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0xFFFF0000;
                edi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5002BB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_500100(&mut r) { self.gen_bt.push(0x5002BB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x500230, 0x5002BB);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5002DC; continue; }
                pc = 0x5002BF;
                continue;
            }
            0x5002BF => {
                ebx = self.m.r32(esp.wrapping_add(0x10));
                eax = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = edi; fl_b = ebx;
                edi = edi.wrapping_sub(ebx);
                let addo = edi;
                { let v = (self.m.r32(esp.wrapping_add(0x14)).wrapping_add(edi)); self.m.w32(esp.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = addo;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = eax; fl_b = 3;
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5002A0; continue; }
                pc = 0x5002DC;
                continue;
            }
            0x5002DC => {
                eax = self.m.r32(esp.wrapping_add(0x28));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                eax = self.m.r32(esp.wrapping_add(0x2C));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5002F0;
                continue;
            }
            0x5002F0 => {
                ecx = self.m.r32(esp.wrapping_add(0x30));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x14);
                ebx = eax;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x10000;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50030B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_500100(&mut r) { self.gen_bt.push(0x50030B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x500230, 0x50030B);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x500326; continue; }
                pc = 0x50030F;
                continue;
            }
            0x50030F => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                ecx = eax;
                fl_a = ecx; fl_b = ebx;
                ecx = ecx.wrapping_sub(ebx);
                let addo = ecx;
                { let v = (self.m.r32(esp.wrapping_add(0x14)).wrapping_add(ecx)); self.m.w32(esp.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = addo;
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = edi; fl_b = 3;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5002F0; continue; }
                pc = 0x500326;
                continue;
            }
            0x500326 => {
                fl_a = ebp & ebp; fl_b = 0;
                edx = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(esi.wrapping_add(0x34), (edx));
                if fl_a == 0 { pc = 0x50028B; continue; }
                pc = 0x500335;
                continue;
            }
            0x500335 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ebp as i32 as i64; if d == 0 { return Err(Gap::Insn(0x50033A)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                ecx = self.m.r32(esp.wrapping_add(0x34));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ecx, (eax));
                eax = 1;
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x500360 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_500360(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x500360, 0);
        let mut pc = 0x500360u32;
        loop {
            match pc {
            0x500360 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                edi = ecx;
                { let v = 0x3A; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x500373);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x500373); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x500360, 0x500373);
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

    /// WA 0x500380 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_500380(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x500380, 0);
        let mut pc = 0x500380u32;
        loop {
            match pc {
            0x500380 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                eax = self.m.r32(edi.wrapping_add(0x94));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = eax;
                eax = self.m.r32(edi.wrapping_add(0x90));
                ecx = ecx ^ edx;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                eax = 0x66666667;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (1 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (1 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x8000);
                { let v = 0x39; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x10000;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5003C0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x5003C0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x500380, 0x5003C0);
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

    /// WA 0x5003d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5003d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5003D0, 0);
        let mut pc = 0x5003D0u32;
        loop {
            match pc {
            0x5003D0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0xC));
                ecx = self.m.r32(ebp.wrapping_add(0x2C));
                fl_a = self.m.r32(ecx.wrapping_add(0x8150)); fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x500628; continue; }
                pc = 0x5003E8;
                continue;
            }
            0x5003E8 => {
                esi = self.m.r32(ebp.wrapping_add(0xE4));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5003FE; continue; }
                pc = 0x5003F2;
                continue;
            }
            0x5003F2 => {
                ecx = 0x80;
                edi = 0x7740F4;
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                pc = 0x5003FE;
                continue;
            }
            0x5003FE => {
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                edx = self.m.r32(ebp.wrapping_add(0x60));
                self.m.w32(0x7740D8, (edx));
                ecx = self.m.r32(ebp.wrapping_add(0x5C));
                self.m.w32(0x7740DC, (ecx));
                edx = self.m.r32(ebp.wrapping_add(0x58));
                self.m.w32(0x7740E0, (edx));
                ecx = self.m.r32(ebp.wrapping_add(0x6C));
                self.m.w32(0x7740E4, (ecx));
                edx = self.m.r32(ebp.wrapping_add(0x70));
                self.m.w32(0x7740E8, (edx));
                ecx = self.m.r32(ebp.wrapping_add(0xBC));
                self.m.w32(0x7740EC, (ecx));
                edx = self.m.r32(ebp.wrapping_add(0x34));
                self.m.w32(0x7740F0, (edx));
                ecx = self.m.r32(ebp.wrapping_add(0x84));
                self.m.w32(0x7742F4, (ecx));
                edx = self.m.r32(ebp.wrapping_add(0x88));
                self.m.w32(0x7742F8, (edx));
                ecx = self.m.r32(ebp.wrapping_add(0x8C));
                self.m.w32(0x7742FC, (ecx));
                edx = self.m.r32(ebp.wrapping_add(0x90));
                self.m.w32(0x774300, (edx));
                ecx = self.m.r32(ebp.wrapping_add(0x94));
                self.m.w32(0x774304, (ecx));
                edx = self.m.r32(ebp.wrapping_add(0x98));
                self.m.w32(0x774308, (edx));
                ecx = self.m.r32(ebp.wrapping_add(0xAC));
                self.m.w32(0x77430C, (ecx));
                edx = self.m.r32(ebp.wrapping_add(0xB8));
                self.m.w32(0x774310, (edx));
                ecx = self.m.r32(ebp.wrapping_add(0xC8));
                self.m.w32(0x774314, (ecx));
                edx = self.m.r32(ebp.wrapping_add(0xD0));
                self.m.w32(0x774318, (edx));
                if fl_a == 0 { pc = 0x5004C3; continue; }
                pc = 0x5004BC;
                continue;
            }
            0x5004BC => {
                self.m.w32(ebp.wrapping_add(0x34), (0));
                pc = 0x5004C3;
                continue;
            }
            0x5004C3 => {
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w32(ebp.wrapping_add(0xB8), (0));
                if fl_a != 0 { pc = 0x5004FE; continue; }
                pc = 0x5004D1;
                continue;
            }
            0x5004D1 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x34)) & 0x400000; fl_b = 0;
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                edx = self.m.r32(eax.wrapping_add(0x528));
                if fl_a == 0 { pc = 0x5004EE; continue; }
                pc = 0x5004E3;
                continue;
            }
            0x5004E3 => {
                ecx = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5004EA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf40(&mut r) { self.gen_bt.push(0x5004EA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5003D0, 0x5004EA);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5004FE; continue; }
                pc = 0x5004EE;
                continue;
            }
            0x5004EE => {
                edx = self.m.r32(ebp.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x528));
                ecx = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5004FE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fc280(&mut r) { self.gen_bt.push(0x5004FE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5003D0, 0x5004FE);
                pc = 0x5004FE;
                continue;
            }
            0x5004FE => {
                fl_a = self.m.r32(ebp.wrapping_add(0xBC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5005EB; continue; }
                pc = 0x50050B;
                continue;
            }
            0x50050B => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x500511);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fd360(&mut r) { self.gen_bt.push(0x500511); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5003D0, 0x500511);
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50051B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fd4c0(&mut r) { self.gen_bt.push(0x50051B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5003D0, 0x50051B);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x500628; continue; }
                pc = 0x500523;
                continue;
            }
            0x500523 => {
                ecx = self.m.r32(ebp.wrapping_add(0x78));
                eax = self.m.r32(ebp.wrapping_add(0x90));
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                self.m.w32(ebp.wrapping_add(0x90), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x94));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ecx = self.m.r32(ebp.wrapping_add(0x2C));
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                self.m.w32(ebp.wrapping_add(0x94), (eax));
                edx = self.m.r32(ecx.wrapping_add(0x8150));
                esi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (0x10000));
                self.m.w32(esp.wrapping_add(0xC), (edx));
                pc = 0x500567;
                continue;
            }
            0x500567 => {
                edx = self.m.r32(ebp.wrapping_add(0x2C));
                eax = esp.wrapping_add(0xC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x528));
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x500582);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fd640(&mut r) { self.gen_bt.push(0x500582); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5003D0, 0x500582);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x500591; continue; }
                pc = 0x500586;
                continue;
            }
            0x500586 => {
                edx = self.m.r32(ebp);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x28));
                ecx = ebp;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x500591);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x500591); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5003D0, 0x500591);
                pc = 0x500591;
                continue;
            }
            0x500591 => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = 0xA;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5005AF; continue; }
                pc = 0x500599;
                continue;
            }
            0x500599 => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5005AF; continue; }
                pc = 0x5005A0;
                continue;
            }
            0x5005A0 => {
                fl_a = self.m.r32(esp.wrapping_add(0xC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5005AF; continue; }
                pc = 0x5005A7;
                continue;
            }
            0x5005A7 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5005AD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fd360(&mut r) { self.gen_bt.push(0x5005AD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5003D0, 0x5005AD);
                pc = 0x500567;
                continue;
            }
            0x5005AF => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(0xD0)); fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5005D2; continue; }
                pc = 0x5005B9;
                continue;
            }
            0x5005B9 => {
                eax = self.m.r32(ebp.wrapping_add(0xE4));
                edx = self.m.r32(ebp.wrapping_add(0xD0));
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                pc = 0x5005C8;
                continue;
            }
            0x5005C8 => {
                let addo = self.m.r32(eax);
                ecx = ecx.wrapping_add(self.m.r32(eax));
                fl_a = ecx; fl_b = addo;
                let addo = 8;
                eax = eax.wrapping_add(8);
                fl_a = eax; fl_b = addo;
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x5005C8; continue; }
                pc = 0x5005D2;
                continue;
            }
            0x5005D2 => {
                let addo = 0xFFFF8000;
                ecx = ecx.wrapping_add(0xFFFF8000);
                fl_a = ecx; fl_b = addo;
                ecx = ecx & 0xFFFF;
                fl_a = ecx; fl_b = 0;
                self.m.w32(ebp.wrapping_add(0x8C), (ecx));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5005EB => {
                ecx = self.m.r32(ebp.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x8150));
                self.m.w32(esp.wrapping_add(0x14), (edx));
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5005FA;
                continue;
            }
            0x5005FA => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 0;
                if fl_a == fl_b { pc = 0x500628; continue; }
                pc = 0x500601;
                continue;
            }
            0x500601 => {
                edx = self.m.r32(ebp.wrapping_add(0x2C));
                eax = esp.wrapping_add(0x14);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x528));
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50061C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fbdc0(&mut r) { self.gen_bt.push(0x50061C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5003D0, 0x50061C);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x500628; continue; }
                pc = 0x500620;
                continue;
            }
            0x500620 => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = 2;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5005FA; continue; }
                pc = 0x500628;
                continue;
            }
            0x500628 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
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

    /// WA 0x500630 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_500630(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x500630, 0);
        let mut pc = 0x500630u32;
        loop {
            match pc {
            0x500630 => {
                ecx = self.m.r32(eax.wrapping_add(0x2C));
                fl_a = self.m.r32(ecx.wrapping_add(0x8150)); fl_b = 0;
                if fl_a == fl_b { pc = 0x500714; continue; }
                pc = 0x500640;
                continue;
            }
            0x500640 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(eax.wrapping_add(0xE4));
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x500659; continue; }
                pc = 0x50064B;
                continue;
            }
            0x50064B => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x80;
                esi = 0x7740F4;
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x500659;
                continue;
            }
            0x500659 => {
                edx = self.m.r32(0x7740D8);
                self.m.w32(eax.wrapping_add(0x60), (edx));
                ecx = self.m.r32(0x7740DC);
                self.m.w32(eax.wrapping_add(0x5C), (ecx));
                edx = self.m.r32(0x7740E0);
                self.m.w32(eax.wrapping_add(0x58), (edx));
                ecx = self.m.r32(0x7740E4);
                self.m.w32(eax.wrapping_add(0x6C), (ecx));
                edx = self.m.r32(0x7740E8);
                self.m.w32(eax.wrapping_add(0x70), (edx));
                ecx = self.m.r32(0x7740EC);
                self.m.w32(eax.wrapping_add(0xBC), (ecx));
                edx = self.m.r32(0x7740F0);
                self.m.w32(eax.wrapping_add(0x34), (edx));
                ecx = self.m.r32(0x7742F4);
                self.m.w32(eax.wrapping_add(0x84), (ecx));
                edx = self.m.r32(0x7742F8);
                self.m.w32(eax.wrapping_add(0x88), (edx));
                ecx = self.m.r32(0x7742FC);
                self.m.w32(eax.wrapping_add(0x8C), (ecx));
                edx = self.m.r32(0x774300);
                self.m.w32(eax.wrapping_add(0x90), (edx));
                ecx = self.m.r32(0x774304);
                self.m.w32(eax.wrapping_add(0x94), (ecx));
                edx = self.m.r32(0x774308);
                self.m.w32(eax.wrapping_add(0x98), (edx));
                ecx = self.m.r32(0x77430C);
                self.m.w32(eax.wrapping_add(0xAC), (ecx));
                edx = self.m.r32(0x774310);
                self.m.w32(eax.wrapping_add(0xB8), (edx));
                ecx = self.m.r32(0x774314);
                self.m.w32(eax.wrapping_add(0xC8), (ecx));
                edx = self.m.r32(0x774318);
                self.m.w32(eax.wrapping_add(0xD0), (edx));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x500714;
                continue;
            }
            0x500714 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x500720 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_500720(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x500720, 0);
        let mut pc = 0x500720u32;
        loop {
            match pc {
            0x500720 => {
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x18));
                fl_a = self.m.r32(ebx.wrapping_add(0xBC)); fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x5008BC; continue; }
                pc = 0x500738;
                continue;
            }
            0x500738 => {
                ecx = self.m.r32(ebx.wrapping_add(0xE4));
                edx = self.m.r32(ecx.wrapping_add(4));
                esi = self.m.r32(ebx.wrapping_add(0xC0));
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(ebx.wrapping_add(0xC4));
                ecx = self.m.r32(ecx.wrapping_add(0x524));
                let addo = 0x8100;
                edx = edx.wrapping_add(0x8100);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x45; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xDFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x34), (esi));
                self.m.w32(esp.wrapping_add(0x20), (eax));
                edi = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x500774);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542060(&mut r) { self.gen_bt.push(0x500774); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x500720, 0x500774);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebx.wrapping_add(0xD0)); fl_b = ecx;
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x500854; continue; }
                pc = 0x500788;
                continue;
            }
            0x500788 => {
                eax = 0x8B148C;
                self.m.w32(esp.wrapping_add(0x18), (eax));
                pc = 0x50079B;
                continue;
            }
            0x500793 => {
                esi = self.m.r32(esp.wrapping_add(0x24));
                eax = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x50079B;
                continue;
            }
            0x50079B => {
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x5007B3; continue; }
                pc = 0x50079F;
                continue;
            }
            0x50079F => {
                edx = self.m.r32(ebx.wrapping_add(0xE4));
                fl_a = self.m.r32(edx.wrapping_add(ebp.wrapping_mul(8)).wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5007B3; continue; }
                pc = 0x5007AC;
                continue;
            }
            0x5007AC => {
                fl_a = self.m.r32(esp.wrapping_add(0x2C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5007CA; continue; }
                pc = 0x5007B3;
                continue;
            }
            0x5007B3 => {
                edx = self.m.r32(esp.wrapping_add(0x10));
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax.wrapping_sub(4), (esi));
                self.m.w32(eax, (edx));
                let addo = 0xC;
                eax = eax.wrapping_add(0xC);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                pc = 0x5007CA;
                continue;
            }
            0x5007CA => {
                eax = self.m.r32(ebx.wrapping_add(0xE4));
                let addo = self.m.r32(eax.wrapping_add(ebp.wrapping_mul(8)).wrapping_add(4));
                edi = edi.wrapping_add(self.m.r32(eax.wrapping_add(ebp.wrapping_mul(8)).wrapping_add(4)));
                fl_a = edi; fl_b = addo;
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                ecx = edi;
                fl_c = (((ecx as i32) >> (6 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (6 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                ecx = ecx & 0x3FF;
                fl_a = ecx; fl_b = 0;
                edx = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1860));
                eax = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1864));
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                esi = edi;
                esi = esi & 0x3F;
                fl_a = esi; fl_b = 0;
                fl_c = ((esi as u64) >> (32 - 10)) as u32 & 1;
                esi = esi.wrapping_shl(0xA & 31);
                fl_a = esi; fl_b = 0;
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x1C));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x1C)));
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(esp.wrapping_add(0x24));
                eax = edx.wrapping_add(eax.wrapping_mul(8));
                edx = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1C60));
                self.m.w32(esp.wrapping_add(0x24), (eax));
                eax = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1C64));
                ecx = self.m.r32(esp.wrapping_add(0x10));
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x1C));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x1C)));
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                fl_a = ebp; fl_b = self.m.r32(ebx.wrapping_add(0xD0));
                edx = ecx.wrapping_add(eax.wrapping_mul(8));
                ecx = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(esp.wrapping_add(0x10), (edx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x500793; continue; }
                pc = 0x500854;
                continue;
            }
            0x500854 => {
                edx = self.m.r32(ebx.wrapping_add(0x84));
                eax = ecx.wrapping_add(ecx.wrapping_mul(2));
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x8B1488), (edx));
                edx = self.m.r32(ebx.wrapping_add(0x88));
                self.m.w32(eax.wrapping_add(0x8B148C), (edx));
                eax = self.m.r32(esp.wrapping_add(0x2C));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5008A1; continue; }
                pc = 0x50087B;
                continue;
            }
            0x50087B => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x2C));
                esi = ecx.wrapping_add(1);
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(0x524));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x8B1488; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x500897);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541e50(&mut r) { self.gen_bt.push(0x500897); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x500720, 0x500897);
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
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5008A1 => {
                edx = self.m.r32(esp.wrapping_add(0x28));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x524));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx.wrapping_add(1);
                { let v = 0x8B1488; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5008BC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541dd0(&mut r) { self.gen_bt.push(0x5008BC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x500720, 0x5008BC);
                pc = 0x5008BC;
                continue;
            }
            0x5008BC => {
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
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5008d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5008d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5008D0, 0);
        let mut pc = 0x5008D0u32;
        loop {
            match pc {
            0x5008D0 => {
                edx = self.m.r32(esp.wrapping_add(4));
                self.m.w32(esi.wrapping_add(0xC8), (eax));
                self.m.w32(esi.wrapping_add(0xC4), (edx));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x40;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0xC));
                self.m.w32(esi.wrapping_add(0xC0), (ecx));
                self.m.w32(esi.wrapping_add(0xD0), (eax));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x50090B; continue; }
                pc = 0x500905;
                continue;
            }
            0x500905 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x50090B => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x220; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x500916);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x500916); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5008D0, 0x500916);
                { let v = 0x200; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x500925);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x500925); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5008D0, 0x500925);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0xD0)); fl_b = eax;
                self.m.w32(esi.wrapping_add(0xE4), (edi));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x500966; continue; }
                pc = 0x500939;
                continue;
            }
            0x500939 => {
                pc = 0x500940;
                continue;
            }
            0x500940 => {
                ecx = self.m.r32(esi.wrapping_add(0xE4));
                self.m.w32(ecx.wrapping_add(eax.wrapping_mul(8)), (0));
                edx = self.m.r32(esi.wrapping_add(0xE4));
                self.m.w32(edx.wrapping_add(eax.wrapping_mul(8)).wrapping_add(4), (0));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0xD0));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x500940; continue; }
                pc = 0x500966;
                continue;
            }
            0x500966 => {
                eax = self.m.r32(esi.wrapping_add(0xE4));
                self.m.w32(eax.wrapping_add(4), (ebp));
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                let addo = 0xFFFF8000;
                ebp = ebp.wrapping_add(0xFFFF8000);
                fl_a = ebp; fl_b = addo;
                ebp = ebp & 0xFFFF;
                fl_a = ebp; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x8C), (ebp));
                self.m.w32(esi.wrapping_add(0xBC), (1));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x29;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5009AD; continue; }
                pc = 0x50099A;
                continue;
            }
            0x50099A => {
                fl_a = self.m.r32(esi.wrapping_add(0xAC)); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5009AD; continue; }
                pc = 0x5009A3;
                continue;
            }
            0x5009A3 => {
                self.m.w32(esi.wrapping_add(0xAC), (0));
                pc = 0x5009AD;
                continue;
            }
            0x5009AD => {
                eax = 1;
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

    /// WA 0x5009c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5009c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5009C0, 0);
        let mut pc = 0x5009C0u32;
        loop {
            match pc {
            0x5009C0 => {
                fl_a = esp; fl_b = 0x30;
                esp = esp.wrapping_sub(0x30);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x38));
                eax = self.m.r32(ebx.wrapping_add(0x84));
                ecx = self.m.r32(ebx.wrapping_add(0x88));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0xFFFF0000;
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                self.m.w32(esp.wrapping_add(0x28), (ecx));
                self.m.w32(esp.wrapping_add(0x1C), (edi));
                pc = 0x5009F0;
                continue;
            }
            0x5009F0 => {
                edx = self.m.r32(esp.wrapping_add(0x28));
                esi = self.m.r32(esp.wrapping_add(0x2C));
                let addo = edx;
                edi = edi.wrapping_add(edx);
                fl_a = edi; fl_b = addo;
                let addo = 0xFFFF0000;
                esi = esi.wrapping_add(0xFFFF0000);
                fl_a = esi; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (0xFFFF0000));
                self.m.w32(esp.wrapping_add(0x30), (edi));
                self.m.w32(esp.wrapping_add(0x18), (esi));
                pc = 0x500A10;
                continue;
            }
            0x500A10 => {
                ecx = self.m.r32(ebx.wrapping_add(0x34));
                edx = self.m.r32(ebx.wrapping_add(0xDC));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x528));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x500A2D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb9d0(&mut r) { self.gen_bt.push(0x500A2D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5009C0, 0x500A2D);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x500A4B; continue; }
                pc = 0x500A31;
                continue;
            }
            0x500A31 => {
                fl_a = self.m.r32(ebx.wrapping_add(0xAC)); fl_b = eax;
                self.m.w32(ebx.wrapping_add(0x84), (esi));
                self.m.w32(ebx.wrapping_add(0x88), (edi));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x500A4B; continue; }
                pc = 0x500A45;
                continue;
            }
            0x500A45 => {
                self.m.w32(ebx.wrapping_add(0xAC), (eax));
                pc = 0x500A4B;
                continue;
            }
            0x500A4B => {
                fl_a = self.m.r32(ebx.wrapping_add(0xBC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x500BD3; continue; }
                pc = 0x500A58;
                continue;
            }
            0x500A58 => {
                ebp = self.m.r32(ebx.wrapping_add(0x88));
                fl_a = ebp; fl_b = self.m.r32(esp.wrapping_add(0x4C));
                ebp = ebp.wrapping_sub(self.m.r32(esp.wrapping_add(0x4C)));
                esi = self.m.r32(ebx.wrapping_add(0x84));
                fl_a = esi; fl_b = self.m.r32(esp.wrapping_add(0x48));
                esi = esi.wrapping_sub(self.m.r32(esp.wrapping_add(0x48)));
                edi = ebp;
                fl_a = 0; fl_b = edi;
                edi = 0u32.wrapping_sub(edi);
                self.m.w32(esp.wrapping_add(0x3C), (ebp));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x500A79);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_575730(&mut r) { self.gen_bt.push(0x500A79); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5009C0, 0x500A79);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x2C), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x500A86);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b35ea(&mut r) { self.gen_bt.push(0x500A86); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5009C0, 0x500A86);
                ebp = eax;
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x500A9E; continue; }
                pc = 0x500A8C;
                continue;
            }
            0x500A8C => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x500A93);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x500A93); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5009C0, 0x500A93);
                eax = self.m.r32(esp.wrapping_add(0x3C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x500A9E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x500A9E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5009C0, 0x500A9E);
                pc = 0x500A9E;
                continue;
            }
            0x500A9E => {
                fl_a = ebp; fl_b = 0xA0000;
                self.m.w32(esp.wrapping_add(0x44), (ebp));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x500BCB; continue; }
                pc = 0x500AAE;
                continue;
            }
            0x500AAE => {
                esi = self.m.r32(esp.wrapping_add(0x24));
                fl_c = (((esi as i32) >> (6 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (6 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                esi = esi & 0x3FF;
                fl_a = esi; fl_b = 0;
                ecx = self.m.r32(esi.wrapping_mul(4).wrapping_add(0x6A1C60));
                eax = self.m.r32(esi.wrapping_mul(4).wrapping_add(0x6A1C64));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                edi = edi & 0x3F;
                fl_a = edi; fl_b = 0;
                fl_c = ((edi as u64) >> (32 - 10)) as u32 & 1;
                edi = edi.wrapping_shl(0xA & 31);
                fl_a = edi; fl_b = 0;
                { let p = (eax as i32 as i64) * (edi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ebp as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                ecx = eax;
                eax = self.m.r32(esp.wrapping_add(0x4C));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                ecx = self.m.r32(esi.wrapping_mul(4).wrapping_add(0x6A1860));
                self.m.w32(esp.wrapping_add(0x20), (eax));
                eax = self.m.r32(esi.wrapping_mul(4).wrapping_add(0x6A1864));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                { let p = (eax as i32 as i64) * (edi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                { let p = (eax as i32 as i64) * (ebp as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x48));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x48)));
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(edx.wrapping_add(0x528));
                edx = self.m.r32(ebx.wrapping_add(0x34));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebx.wrapping_add(0xDC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x28));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x4C), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x500B3E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb9d0(&mut r) { self.gen_bt.push(0x500B3E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5009C0, 0x500B3E);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x500C5E; continue; }
                pc = 0x500B46;
                continue;
            }
            0x500B46 => {
                eax = self.m.r32(esi.wrapping_mul(4).wrapping_add(0x6A1C64));
                ecx = ebp.wrapping_sub(0x10000);
                ebp = self.m.r32(esi.wrapping_mul(4).wrapping_add(0x6A1C60));
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                { let p = (eax as i32 as i64) * (edi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
                ebp = self.m.r32(esp.wrapping_add(0x4C));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_a = ebp; fl_b = eax;
                ebp = ebp.wrapping_sub(eax);
                eax = self.m.r32(esi.wrapping_mul(4).wrapping_add(0x6A1864));
                self.m.w32(esp.wrapping_add(0x44), (ecx));
                ecx = self.m.r32(esi.wrapping_mul(4).wrapping_add(0x6A1860));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (edi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                ecx = self.m.r32(ebx.wrapping_add(0x34));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (self.m.r32(esp.wrapping_add(0x44)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(ebx.wrapping_add(0xDC));
                esi = eax;
                let addo = self.m.r32(esp.wrapping_add(0x4C));
                esi = esi.wrapping_add(self.m.r32(esp.wrapping_add(0x4C)));
                fl_a = esi; fl_b = addo;
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x528));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x500BC3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb9d0(&mut r) { self.gen_bt.push(0x500BC3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5009C0, 0x500BC3);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x500C74; continue; }
                pc = 0x500BCB;
                continue;
            }
            0x500BCB => {
                esi = self.m.r32(esp.wrapping_add(0x18));
                edi = self.m.r32(esp.wrapping_add(0x30));
                pc = 0x500BD3;
                continue;
            }
            0x500BD3 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                let addo = 0x10000;
                eax = eax.wrapping_add(0x10000);
                fl_a = eax; fl_b = addo;
                let addo = 0x10000;
                esi = esi.wrapping_add(0x10000);
                fl_a = esi; fl_b = addo;
                fl_a = eax; fl_b = 0x10000;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                self.m.w32(esp.wrapping_add(0x18), (esi));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x500A10; continue; }
                pc = 0x500BF5;
                continue;
            }
            0x500BF5 => {
                edi = self.m.r32(esp.wrapping_add(0x1C));
                let addo = 0x10000;
                edi = edi.wrapping_add(0x10000);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = 0x10000;
                self.m.w32(esp.wrapping_add(0x1C), (edi));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5009F0; continue; }
                pc = 0x500C0F;
                continue;
            }
            0x500C0F => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x528));
                edx = self.m.r32(ebx.wrapping_add(0x34));
                ecx = self.m.r32(ebx.wrapping_add(0xDC));
                edi = self.m.r32(esp.wrapping_add(0x28));
                esi = self.m.r32(esp.wrapping_add(0x2C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x500C34);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb9d0(&mut r) { self.gen_bt.push(0x500C34); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5009C0, 0x500C34);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x500C52; continue; }
                pc = 0x500C38;
                continue;
            }
            0x500C38 => {
                fl_a = self.m.r32(ebx.wrapping_add(0xAC)); fl_b = eax;
                self.m.w32(ebx.wrapping_add(0x84), (esi));
                self.m.w32(ebx.wrapping_add(0x88), (edi));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x500C52; continue; }
                pc = 0x500C4C;
                continue;
            }
            0x500C4C => {
                self.m.w32(ebx.wrapping_add(0xAC), (eax));
                pc = 0x500C52;
                continue;
            }
            0x500C52 => {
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
                let addo = 0x30;
                esp = esp.wrapping_add(0x30);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x500C5E => {
                eax = self.m.r32(esp.wrapping_add(0x34));
                ecx = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(ebx.wrapping_add(0x84), (eax));
                self.m.w32(ebx.wrapping_add(0x88), (ecx));
                pc = 0x500C80;
                continue;
            }
            0x500C74 => {
                self.m.w32(ebx.wrapping_add(0x84), (esi));
                self.m.w32(ebx.wrapping_add(0x88), (ebp));
                pc = 0x500C80;
                continue;
            }
            0x500C80 => {
                fl_a = self.m.r32(ebx.wrapping_add(0xAC)); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x500C93; continue; }
                pc = 0x500C89;
                continue;
            }
            0x500C89 => {
                self.m.w32(ebx.wrapping_add(0xAC), (0));
                pc = 0x500C93;
                continue;
            }
            0x500C93 => {
                edx = self.m.r32(esp.wrapping_add(0x24));
                eax = self.m.r32(esp.wrapping_add(0x4C));
                ecx = self.m.r32(esp.wrapping_add(0x48));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x4C));
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x500CAC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5008d0(&mut r) { self.gen_bt.push(0x500CAC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5009C0, 0x500CAC);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x30;
                esp = esp.wrapping_add(0x30);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x500cc0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_500cc0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x500CC0, 0);
        let mut pc = 0x500CC0u32;
        loop {
            match pc {
            0x500CC0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                fl_a = self.m.r32(esi.wrapping_add(0xBC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x500CE5; continue; }
                pc = 0x500CCC;
                continue;
            }
            0x500CCC => {
                eax = self.m.r32(esi.wrapping_add(0xE4));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x500CD8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x500CD8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x500CC0, 0x500CD8);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(esi.wrapping_add(0xE4), (0));
                pc = 0x500CE5;
                continue;
            }
            0x500CE5 => {
                self.m.w32(esi.wrapping_add(0xBC), (0));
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

    /// WA 0x500d00 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_500d00(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x500D00, 0);
        let mut pc = 0x500D00u32;
        loop {
            match pc {
            0x500D00 => {
                fl_a = esp; fl_b = 0x20;
                esp = esp.wrapping_sub(0x20);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                fl_a = self.m.r32(esi.wrapping_add(0xBC)); fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x500D1E; continue; }
                pc = 0x500D12;
                continue;
            }
            0x500D12 => {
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
                let addo = 0x20;
                esp = esp.wrapping_add(0x20);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x500D1E => {
                ecx = self.m.r32(esp.wrapping_add(0x34));
                fl_a = ecx; fl_b = 0xA0000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x500D12; continue; }
                pc = 0x500D2A;
                continue;
            }
            0x500D2A => {
                eax = ecx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(esi.wrapping_add(0xC8));
                self.m.w32(esp.wrapping_add(0x24), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x500F03; continue; }
                pc = 0x500D4B;
                continue;
            }
            0x500D4B => {
                fl_a = eax; fl_b = 0x40;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x500D12; continue; }
                pc = 0x500D50;
                continue;
            }
            0x500D50 => {
                eax = self.m.r32(esi.wrapping_add(0xC0));
                edx = self.m.r32(esi.wrapping_add(0xC4));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                eax = self.m.r32(esi.wrapping_add(0xD0));
                self.m.w32(esp.wrapping_add(0x14), (edx));
                ebx = eax.wrapping_sub(1);
                edi = 0;
                fl_a = 0; fl_b = 0;
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x500E21; continue; }
                pc = 0x500D79;
                continue;
            }
            0x500D79 => {
                eax = self.m.r32(esi.wrapping_add(0xE4));
                ecx = self.m.r32(esi.wrapping_add(0xD0));
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                self.m.w32(esp.wrapping_add(0x28), (ecx));
                self.m.w32(esp.wrapping_add(0x20), (ecx));
                pc = 0x500DA4;
                continue;
            }
            0x500DA0 => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x500DA4;
                continue;
            }
            0x500DA4 => {
                let addo = self.m.r32(eax);
                edi = edi.wrapping_add(self.m.r32(eax));
                fl_a = edi; fl_b = addo;
                let addo = 8;
                { let v = (self.m.r32(esp.wrapping_add(0x1C)).wrapping_add(8)); self.m.w32(esp.wrapping_add(0x1C), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = addo;
                ecx = edi;
                fl_c = (((ecx as i32) >> (6 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (6 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                ecx = ecx & 0x3FF;
                fl_a = ecx; fl_b = 0;
                ebp = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1860));
                eax = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1864));
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                ebx = edi;
                ebx = ebx & 0x3F;
                fl_a = ebx; fl_b = 0;
                fl_c = ((ebx as u64) >> (32 - 10)) as u32 & 1;
                ebx = ebx.wrapping_shl(0xA & 31);
                fl_a = ebx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
                ebp = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1C60));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(esp.wrapping_add(0x18));
                eax = edx.wrapping_add(eax.wrapping_mul(8));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                eax = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1C64));
                ecx = self.m.r32(esp.wrapping_add(0x14));
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x28)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x28)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x28), v); }
                edx = ecx.wrapping_add(eax.wrapping_mul(8));
                self.m.w32(esp.wrapping_add(0x14), (edx));
                if fl_a != fl_b { pc = 0x500DA0; continue; }
                pc = 0x500E13;
                continue;
            }
            0x500E13 => {
                eax = self.m.r32(esi.wrapping_add(0xD0));
                edx = self.m.r32(esp.wrapping_add(0x20));
                ecx = self.m.r32(esp.wrapping_add(0x34));
                pc = 0x500E21;
                continue;
            }
            0x500E21 => {
                fl_c = ((eax as u64) >> (32 - 19)) as u32 & 1;
                eax = eax.wrapping_shl(0x13 & 31);
                fl_a = eax; fl_b = 0;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = self.m.r32(esi.wrapping_add(0xE4));
                let addo = self.m.r32(eax.wrapping_add(edx.wrapping_mul(8)).wrapping_add(4));
                edi = edi.wrapping_add(self.m.r32(eax.wrapping_add(edx.wrapping_mul(8)).wrapping_add(4)));
                fl_a = edi; fl_b = addo;
                let addo = 0x80000;
                ecx = ecx.wrapping_add(0x80000);
                fl_a = ecx; fl_b = addo;
                ebx = edi;
                fl_c = (((edi as i32) >> (6 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (6 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                edi = edi & 0x3FF;
                fl_a = edi; fl_b = 0;
                edx = self.m.r32(edi.wrapping_mul(4).wrapping_add(0x6A1860));
                eax = self.m.r32(edi.wrapping_mul(4).wrapping_add(0x6A1864));
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                self.m.w32(esp.wrapping_add(0x2C), (edx));
                ebx = ebx & 0x3F;
                fl_a = ebx; fl_b = 0;
                fl_c = ((ebx as u64) >> (32 - 10)) as u32 & 1;
                ebx = ebx.wrapping_shl(0xA & 31);
                fl_a = ebx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                ebp = eax;
                eax = self.m.r32(edi.wrapping_mul(4).wrapping_add(0x6A1C64));
                let addo = self.m.r32(esp.wrapping_add(0x2C));
                ebp = ebp.wrapping_add(self.m.r32(esp.wrapping_add(0x2C)));
                fl_a = ebp; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(edi.wrapping_mul(4).wrapping_add(0x6A1C60));
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                self.m.w32(esp.wrapping_add(0x2C), (edx));
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x2C));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x2C)));
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                edi = eax;
                edi = (edi >> 16) | (edx.wrapping_shl(16));
                fl_a = edi; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x14));
                edi = edi.wrapping_add(self.m.r32(esp.wrapping_add(0x14)));
                fl_a = edi; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = ebp;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x18));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x18)));
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x500EB1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x500EB1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x500D00, 0x500EB1);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x500D12; continue; }
                pc = 0x500EB9;
                continue;
            }
            0x500EB9 => {
                eax = self.m.r32(esi.wrapping_add(0xD0));
                ecx = self.m.r32(esp.wrapping_add(0x24));
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x500EF2; continue; }
                pc = 0x500EC7;
                continue;
            }
            0x500EC7 => {
                pc = 0x500ED0;
                continue;
            }
            0x500ED0 => {
                edx = self.m.r32(esi.wrapping_add(0xE4));
                self.m.w32(edx.wrapping_add(eax.wrapping_mul(8)), (0));
                edx = self.m.r32(esi.wrapping_add(0xE4));
                self.m.w32(edx.wrapping_add(eax.wrapping_mul(8)).wrapping_add(4), (0));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x500ED0; continue; }
                pc = 0x500EF2;
                continue;
            }
            0x500EF2 => {
                edi = self.m.r32(esp.wrapping_add(0x34));
                eax = self.m.r32(esi.wrapping_add(0xC8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x501067;
                continue;
            }
            0x500F03 => {
                edx = self.m.r32(esi.wrapping_add(0xC0));
                self.m.w32(esp.wrapping_add(0x18), (edx));
                edx = self.m.r32(esi.wrapping_add(0xC4));
                self.m.w32(esp.wrapping_add(0x14), (edx));
                edx = eax.wrapping_sub(1);
                edi = 0;
                fl_a = 0; fl_b = 0;
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x500FBF; continue; }
                pc = 0x500F26;
                continue;
            }
            0x500F26 => {
                eax = self.m.r32(esi.wrapping_add(0xE4));
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                self.m.w32(esp.wrapping_add(0x28), (edx));
                self.m.w32(esp.wrapping_add(0x20), (edx));
                pc = 0x500F44;
                continue;
            }
            0x500F40 => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x500F44;
                continue;
            }
            0x500F44 => {
                let addo = self.m.r32(eax);
                edi = edi.wrapping_add(self.m.r32(eax));
                fl_a = edi; fl_b = addo;
                let addo = 8;
                { let v = (self.m.r32(esp.wrapping_add(0x1C)).wrapping_add(8)); self.m.w32(esp.wrapping_add(0x1C), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = addo;
                ecx = edi;
                fl_c = (((ecx as i32) >> (6 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (6 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                ecx = ecx & 0x3FF;
                fl_a = ecx; fl_b = 0;
                ebp = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1860));
                eax = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1864));
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                ebx = edi;
                ebx = ebx & 0x3F;
                fl_a = ebx; fl_b = 0;
                fl_c = ((ebx as u64) >> (32 - 10)) as u32 & 1;
                ebx = ebx.wrapping_shl(0xA & 31);
                fl_a = ebx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
                ebp = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1C60));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(esp.wrapping_add(0x18));
                eax = edx.wrapping_add(eax.wrapping_mul(8));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                eax = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1C64));
                ecx = self.m.r32(esp.wrapping_add(0x14));
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x28)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x28)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x28), v); }
                edx = ecx.wrapping_add(eax.wrapping_mul(8));
                self.m.w32(esp.wrapping_add(0x14), (edx));
                if fl_a != fl_b { pc = 0x500F40; continue; }
                pc = 0x500FB3;
                continue;
            }
            0x500FB3 => {
                ebx = self.m.r32(esp.wrapping_add(0x20));
                ecx = self.m.r32(esp.wrapping_add(0x34));
                eax = self.m.r32(esp.wrapping_add(0x24));
                pc = 0x500FBF;
                continue;
            }
            0x500FBF => {
                fl_c = ((eax as u64) >> (32 - 19)) as u32 & 1;
                eax = eax.wrapping_shl(0x13 & 31);
                fl_a = eax; fl_b = 0;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = self.m.r32(esi.wrapping_add(0xE4));
                let addo = self.m.r32(eax.wrapping_add(ebx.wrapping_mul(8)).wrapping_add(4));
                edi = edi.wrapping_add(self.m.r32(eax.wrapping_add(ebx.wrapping_mul(8)).wrapping_add(4)));
                fl_a = edi; fl_b = addo;
                let addo = 0x80000;
                ecx = ecx.wrapping_add(0x80000);
                fl_a = ecx; fl_b = addo;
                ebx = edi;
                fl_c = (((edi as i32) >> (6 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (6 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                edi = edi & 0x3FF;
                fl_a = edi; fl_b = 0;
                edx = self.m.r32(edi.wrapping_mul(4).wrapping_add(0x6A1860));
                eax = self.m.r32(edi.wrapping_mul(4).wrapping_add(0x6A1864));
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                self.m.w32(esp.wrapping_add(0x2C), (edx));
                ebx = ebx & 0x3F;
                fl_a = ebx; fl_b = 0;
                fl_c = ((ebx as u64) >> (32 - 10)) as u32 & 1;
                ebx = ebx.wrapping_shl(0xA & 31);
                fl_a = ebx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                ebp = eax;
                eax = self.m.r32(edi.wrapping_mul(4).wrapping_add(0x6A1C64));
                let addo = self.m.r32(esp.wrapping_add(0x2C));
                ebp = ebp.wrapping_add(self.m.r32(esp.wrapping_add(0x2C)));
                fl_a = ebp; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(edi.wrapping_mul(4).wrapping_add(0x6A1C60));
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                self.m.w32(esp.wrapping_add(0x2C), (edx));
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x2C));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x2C)));
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                edi = eax;
                edi = (edi >> 16) | (edx.wrapping_shl(16));
                fl_a = edi; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x14));
                edi = edi.wrapping_add(self.m.r32(esp.wrapping_add(0x14)));
                fl_a = edi; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = ebp;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x18));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x18)));
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50104F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x50104F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x500D00, 0x50104F);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x500D12; continue; }
                pc = 0x501057;
                continue;
            }
            0x501057 => {
                edi = self.m.r32(esp.wrapping_add(0x34));
                edx = self.m.r32(esi.wrapping_add(0xC8));
                ecx = self.m.r32(esp.wrapping_add(0x24));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x501067;
                continue;
            }
            0x501067 => {
                self.m.w32(esi.wrapping_add(0xD0), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x501072);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x501072); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x500D00, 0x501072);
                ecx = eax;
                eax = self.m.r32(esi.wrapping_add(0x90));
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x90), (eax));
                eax = self.m.r32(esi.wrapping_add(0x94));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0xC8), (edi));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0x94), (eax));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x20;
                esp = esp.wrapping_add(0x20);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5010c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5010c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5010C0, 0);
        let mut pc = 0x5010C0u32;
        loop {
            match pc {
            0x5010C0 => {
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x1C));
                eax = self.m.r32(esi.wrapping_add(0xC0));
                ecx = self.m.r32(esi.wrapping_add(0xC4));
                self.m.w32(esp.wrapping_add(0xC), (eax));
                eax = self.m.r32(esi.wrapping_add(0xD0));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                if (fl_a as i32) <= 0 { pc = 0x5011B3; continue; }
                pc = 0x5010F5;
                continue;
            }
            0x5010F5 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x24));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x24)));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = eax;
                eax = self.m.r32(esp.wrapping_add(0x14));
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x28));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x28)));
                ecx = ecx ^ edx;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x2C));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x501137; continue; }
                pc = 0x501119;
                continue;
            }
            0x501119 => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x99;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5011FD; continue; }
                pc = 0x50112F;
                continue;
            }
            0x50112F => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x5011FD; continue; }
                pc = 0x501137;
                continue;
            }
            0x501137 => {
                ecx = self.m.r32(esi.wrapping_add(0xE4));
                let addo = self.m.r32(ecx.wrapping_add(ebx.wrapping_mul(8)).wrapping_add(4));
                edi = edi.wrapping_add(self.m.r32(ecx.wrapping_add(ebx.wrapping_mul(8)).wrapping_add(4)));
                fl_a = edi; fl_b = addo;
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                ecx = edi;
                fl_c = (((ecx as i32) >> (6 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (6 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                ecx = ecx & 0x3FF;
                fl_a = ecx; fl_b = 0;
                ebp = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1860));
                eax = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1864));
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                esi = edi;
                esi = esi & 0x3F;
                fl_a = esi; fl_b = 0;
                fl_c = ((esi as u64) >> (32 - 10)) as u32 & 1;
                esi = esi.wrapping_shl(0xA & 31);
                fl_a = esi; fl_b = 0;
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
                ebp = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1C60));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(esp.wrapping_add(0x10));
                eax = edx.wrapping_add(eax.wrapping_mul(8));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                eax = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1C64));
                ecx = self.m.r32(esp.wrapping_add(0x14));
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                esi = self.m.r32(esp.wrapping_add(0x20));
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x18));
                edx = ecx.wrapping_add(eax.wrapping_mul(8));
                self.m.w32(esp.wrapping_add(0x14), (edx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5010F5; continue; }
                pc = 0x5011B3;
                continue;
            }
            0x5011B3 => {
                eax = self.m.r32(esi.wrapping_add(0x84));
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x24));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x24)));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = eax;
                eax = self.m.r32(esi.wrapping_add(0x88));
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x28));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x28)));
                ecx = ecx ^ edx;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x2C));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5011F1; continue; }
                pc = 0x5011DB;
                continue;
            }
            0x5011DB => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x99;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5011FD; continue; }
                pc = 0x5011ED;
                continue;
            }
            0x5011ED => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x5011FD; continue; }
                pc = 0x5011F1;
                continue;
            }
            0x5011F1 => {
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
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5011FD => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x501210 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_501210(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x501210, 0);
        let mut pc = 0x501210u32;
        loop {
            match pc {
            0x501210 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = self.m.r32(ecx.wrapping_add(0xBC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x501220; continue; }
                pc = 0x50121A;
                continue;
            }
            0x50121A => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x501220 => {
                eax = self.m.r32(esp.wrapping_add(8));
                let addo = 2;
                eax = eax.wrapping_add(2);
                fl_a = eax; fl_b = addo;
                fl_c = ((eax as u64) >> (32 - 17)) as u32 & 1;
                eax = eax.wrapping_shl(0x11 & 31);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x50121A; continue; }
                pc = 0x50122C;
                continue;
            }
            0x50122C => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x501239);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5010c0(&mut r) { self.gen_bt.push(0x501239); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501210, 0x501239);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x501240 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_501240(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x501240, 0);
        let mut pc = 0x501240u32;
        loop {
            match pc {
            0x501240 => {
                eax = self.m.r32(esp.wrapping_add(4));
                fl_a = esp; fl_b = 0x40C;
                esp = esp.wrapping_sub(0x40C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x424));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(eax.wrapping_add(0x2C));
                ebx = self.m.r32(esi.wrapping_add(0x24));
                fl_a = (((self.m.r8(ebx.wrapping_add(0xD9AE)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x501328; continue; }
                pc = 0x501268;
                continue;
            }
            0x501268 => {
                fl_a = ebp; fl_b = 0x43;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x501328; continue; }
                pc = 0x501271;
                continue;
            }
            0x501271 => {
                fl_a = ebp; fl_b = 0x46;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x501328; continue; }
                pc = 0x50127A;
                continue;
            }
            0x50127A => {
                edi = self.m.r32(esp.wrapping_add(0x424));
                edi = edi.wrapping_mul(0x51C);
                fl_a = self.m.r32(edi.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x4620)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5012B0; continue; }
                pc = 0x501291;
                continue;
            }
            0x501291 => {
                eax = esi.wrapping_add(0x4628);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50129C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5228d0(&mut r) { self.gen_bt.push(0x50129C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501240, 0x50129C);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x501328; continue; }
                pc = 0x5012A4;
                continue;
            }
            0x5012A4 => {
                fl_a = self.m.r32(ebx.wrapping_add(0xD778)); fl_b = 0x1E4;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x501328; continue; }
                pc = 0x5012B0;
                continue;
            }
            0x5012B0 => {
                ecx = self.m.r32(edi.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x462C));
                ecx = ecx.wrapping_mul(0x8E);
                let addo = ebp;
                ecx = ecx.wrapping_add(ebp);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x65F8)); fl_b = 0;
                if fl_a != fl_b { pc = 0x501316; continue; }
                pc = 0x5012C9;
                continue;
            }
            0x5012C9 => {
                ecx = self.m.r32(esp.wrapping_add(0x420));
                edx = self.m.r32(esp.wrapping_add(0x424));
                eax = self.m.r32(esp.wrapping_add(0x428));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (edx));
                edx = ecx.wrapping_add(0x14);
                self.m.w32(esp.wrapping_add(0x18), (eax));
                self.m.w32(esp.wrapping_add(0x1C), (ebp));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5012F5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x5012F5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501240, 0x5012F5);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x501316; continue; }
                pc = 0x5012F9;
                continue;
            }
            0x5012F9 => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x424));
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x501316);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x501316); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501240, 0x501316);
                pc = 0x501316;
                continue;
            }
            0x501316 => {
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x40C;
                esp = esp.wrapping_add(0x40C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x501328 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x40C;
                esp = esp.wrapping_add(0x40C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x501340 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_501340(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x501340, 0);
        let mut pc = 0x501340u32;
        loop {
            match pc {
            0x501340 => {
                fl_a = esp; fl_b = 0x7B4;
                esp = esp.wrapping_sub(0x7B4);
                edx = self.m.r32(esp.wrapping_add(0x7C0));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x7BC));
                eax = self.m.r32(ebx.wrapping_add(0x84));
                ecx = self.m.r32(ebx.wrapping_add(0x88));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x7C4));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x18), (eax));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                esi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x3BC), (esi));
                self.m.w32(esp.wrapping_add(0x3B4), (ebp));
                self.m.w32(esp.wrapping_add(0x3B8), (edx));
                eax = self.m.r32(eax.wrapping_add(0x528));
                edx = self.m.r32(eax.wrapping_add(0x20));
                let addo = 0x18;
                eax = eax.wrapping_add(0x18);
                fl_a = eax; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                edi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (esi));
                pc = 0x5013A0;
                continue;
            }
            0x5013A0 => {
                fl_a = edi; fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5013B9; continue; }
                pc = 0x5013A4;
                continue;
            }
            0x5013A4 => {
                ecx = self.m.r32(eax.wrapping_add(0xC));
                ecx = self.m.r32(ecx.wrapping_add(edi.wrapping_mul(4)));
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = ecx & ecx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                esi = ecx;
                if fl_a == 0 { pc = 0x5013A0; continue; }
                pc = 0x5013B7;
                continue;
            }
            0x5013B7 => {
                pc = 0x5013C1;
                continue;
            }
            0x5013B9 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5018B6; continue; }
                pc = 0x5013C1;
                continue;
            }
            0x5013C1 => {
                ecx = self.m.r32(esi.wrapping_add(0x30));
                edx = 1;
                edx = edx.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = edx; fl_b = 0;
                fl_a = edx & 0x1800; fl_b = 0;
                if fl_a == 0 { pc = 0x501431; continue; }
                pc = 0x5013D3;
                continue;
            }
            0x5013D3 => {
                fl_a = esi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x501431; continue; }
                pc = 0x5013D7;
                continue;
            }
            0x5013D7 => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x84));
                eax = eax.wrapping_sub(self.m.r32(esi.wrapping_add(0x84)));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x200000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x501431; continue; }
                pc = 0x5013ED;
                continue;
            }
            0x5013ED => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x88));
                eax = eax.wrapping_sub(self.m.r32(esi.wrapping_add(0x88)));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x200000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x501431; continue; }
                pc = 0x501403;
                continue;
            }
            0x501403 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x4C));
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50140C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50140C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501340, 0x50140C);
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0xC));
                ecx = esp.wrapping_add(0x20);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x501424);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x501424); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501340, 0x501424);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x501431; continue; }
                pc = 0x501428;
                continue;
            }
            0x501428 => {
                eax = self.m.r32(esp.wrapping_add(0x34));
                fl_a = eax; fl_b = 3;
                if fl_a != fl_b { pc = 0x501478; continue; }
                pc = 0x501431;
                continue;
            }
            0x501431 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x528));
                edx = self.m.r32(eax.wrapping_add(0x20));
                let addo = 0x18;
                eax = eax.wrapping_add(0x18);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (0));
                pc = 0x501448;
                continue;
            }
            0x501448 => {
                fl_a = edi; fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x501464; continue; }
                pc = 0x50144C;
                continue;
            }
            0x50144C => {
                ecx = self.m.r32(eax.wrapping_add(0xC));
                ecx = self.m.r32(ecx.wrapping_add(edi.wrapping_mul(4)));
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = ecx & ecx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                if fl_a == 0 { pc = 0x501448; continue; }
                pc = 0x50145D;
                continue;
            }
            0x50145D => {
                esi = ecx;
                pc = 0x5013C1;
                continue;
            }
            0x501464 => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5018B6; continue; }
                pc = 0x50146F;
                continue;
            }
            0x50146F => {
                esi = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x5013C1;
                continue;
            }
            0x501478 => {
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 4;
                if fl_a > fl_b { pc = 0x5016F1; continue; }
                pc = 0x501484;
                continue;
            }
            0x501484 => {
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x5018C8));
                continue;
            }
            0x50148B => {
                edx = self.m.r32(esp.wrapping_add(0x3C));
                eax = self.m.r32(esp.wrapping_add(0x7D0));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50149F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_501240(&mut r) { self.gen_bt.push(0x50149F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501340, 0x50149F);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5014BD; continue; }
                pc = 0x5014A3;
                continue;
            }
            0x5014A3 => {
                ecx = self.m.r32(esp.wrapping_add(0x3C));
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                let addo = 0x4628;
                edx = edx.wrapping_add(0x4628);
                fl_a = edx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x40));
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5014BD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_522640(&mut r) { self.gen_bt.push(0x5014BD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501340, 0x5014BD);
                pc = 0x5014BD;
                continue;
            }
            0x5014BD => {
                ecx = self.m.r32(esp.wrapping_add(0x3C));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x1D0);
                edx = self.m.r32(eax.wrapping_add(0x510));
                eax = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(1)));
                edx = self.m.r32(esp.wrapping_add(0x38));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 5;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6641E8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5014EE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x5014EE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501340, 0x5014EE);
                ecx = ebp;
                ecx = ecx.wrapping_mul(0xBB8);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(esp.wrapping_add(0x3C4), (1));
                edx = self.m.r32(eax.wrapping_add(0x24));
                eax = (self.m.r8(edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(0x767)) as u32);
                let addo = 0x11;
                eax = eax.wrapping_add(0x11);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                eax = ebp;
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x501522);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_548020(&mut r) { self.gen_bt.push(0x501522); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501340, 0x501522);
                eax = self.m.r32(esp.wrapping_add(0x7D4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5016ED; continue; }
                pc = 0x501531;
                continue;
            }
            0x501531 => {
                fl_a = self.m.r32(esp.wrapping_add(0x3C)); fl_b = 0x45;
                if fl_a != fl_b { pc = 0x5016ED; continue; }
                pc = 0x50153C;
                continue;
            }
            0x50153C => {
                self.m.w8(eax, (1) as u8);
                pc = 0x5016ED;
                continue;
            }
            0x501544 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x501546;
                continue;
            }
            0x501546 => {
                fl_a = self.m.r32(esp.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0x40)); fl_b = 0;
                if fl_a == fl_b { pc = 0x501637; continue; }
                pc = 0x501551;
                continue;
            }
            0x501551 => {
                ecx = self.m.r32(esp.wrapping_add(0x7D0));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x501561);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_501240(&mut r) { self.gen_bt.push(0x501561); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501340, 0x501561);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x50157B; continue; }
                pc = 0x501565;
                continue;
            }
            0x501565 => {
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                let addo = 0x4628;
                edx = edx.wrapping_add(0x4628);
                fl_a = edx; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0x48));
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50157B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_522640(&mut r) { self.gen_bt.push(0x50157B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501340, 0x50157B);
                pc = 0x50157B;
                continue;
            }
            0x50157B => {
                ecx = self.m.r32(esp.wrapping_add(0x20));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x51C);
                ecx = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x462C));
                let addo = 0x4628;
                eax = eax.wrapping_add(0x4628);
                fl_a = eax; fl_b = addo;
                ecx = ecx.wrapping_mul(0x8E);
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                edx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x1EB4), (edx));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x5E;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5015CD; continue; }
                pc = 0x5015B4;
                continue;
            }
            0x5015B4 => {
                fl_a = self.m.r32(esp.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0x40)); fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5015CD; continue; }
                pc = 0x5015BA;
                continue;
            }
            0x5015BA => {
                eax = self.m.r32(eax.wrapping_add(0x510));
                edx = edi;
                edx = edx.wrapping_mul(0x1D0);
                eax = self.m.r32(edx.wrapping_add(eax.wrapping_mul(1)));
                pc = 0x5015FA;
                continue;
            }
            0x5015CD => {
                eax = self.m.r32(eax.wrapping_add(0x510));
                ecx = edi;
                ecx = ecx.wrapping_mul(0x1D0);
                eax = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)));
                ecx = self.m.r32(esp.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0x40));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 5;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6641E8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5015F7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x5015F7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501340, 0x5015F7);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                pc = 0x5015FA;
                continue;
            }
            0x5015FA => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                edx = ebp;
                edx = edx.wrapping_mul(0xBB8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ecx.wrapping_add(0x24));
                ecx = (self.m.r8(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(0x767)) as u32);
                let addo = 0x11;
                ecx = ecx.wrapping_add(0x11);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                eax = ebp;
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x501620);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_548020(&mut r) { self.gen_bt.push(0x501620); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501340, 0x501620);
                eax = self.m.r32(esp.wrapping_add(0x7D4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x501633; continue; }
                pc = 0x50162B;
                continue;
            }
            0x50162B => {
                fl_a = edi; fl_b = 0x45;
                if fl_a != fl_b { pc = 0x501633; continue; }
                pc = 0x501630;
                continue;
            }
            0x501630 => {
                self.m.w8(eax, (1) as u8);
                pc = 0x501633;
                continue;
            }
            0x501633 => {
                esi = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x501637;
                continue;
            }
            0x501637 => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = 0x47;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x501546; continue; }
                pc = 0x501643;
                continue;
            }
            0x501643 => {
                self.m.w32(esp.wrapping_add(0x3C0), (5));
                pc = 0x5016F1;
                continue;
            }
            0x501653 => {
                ecx = self.m.r32(esp.wrapping_add(0x7D0));
                esi = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x9C);
                eax = ebp;
                eax = eax.wrapping_mul(0x51C);
                edx = esi.wrapping_add(ecx.wrapping_mul(1));
                esi = self.m.r32(esi.wrapping_add(0x24));
                fl_a = self.m.r32(esi.wrapping_add(0xD778)); fl_b = 0x1F;
                edx = self.m.r32(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x40EC));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x501690; continue; }
                pc = 0x501681;
                continue;
            }
            0x501681 => {
                edi = self.m.r32(ebx.wrapping_add(0x2C));
                esi = ecx.wrapping_add(eax.wrapping_mul(1));
                fl_a = edx; fl_b = self.m.r32(esi.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x40E4));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5016E2; continue; }
                pc = 0x501690;
                continue;
            }
            0x501690 => {
                esi = self.m.r32(esp.wrapping_add(0x15C));
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                let addo = edx;
                esi = esi.wrapping_add(edx);
                fl_a = esi; fl_b = addo;
                self.m.w32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x40EC), (esi));
                ecx = self.m.r32(esp.wrapping_add(0x15C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                fl_a = 0; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6641F0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5016BC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x5016BC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501340, 0x5016BC);
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                edx = ebp;
                edx = edx.wrapping_mul(0xBB8);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ecx.wrapping_add(0x24));
                ecx = (self.m.r8(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(0x767)) as u32);
                let addo = 0x11;
                ecx = ecx.wrapping_add(0x11);
                fl_a = ecx; fl_b = addo;
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5016E2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547fc0(&mut r) { self.gen_bt.push(0x5016E2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501340, 0x5016E2);
                pc = 0x5016E2;
                continue;
            }
            0x5016E2 => {
                self.m.w32(esp.wrapping_add(0x3C0), (2));
                pc = 0x5016ED;
                continue;
            }
            0x5016ED => {
                esi = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x5016F1;
                continue;
            }
            0x5016F1 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5016FC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5016FC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501340, 0x5016FC);
                fl_a = self.m.r32(esp.wrapping_add(0x3C0)); fl_b = 5;
                if fl_a != fl_b { pc = 0x50170F; continue; }
                pc = 0x501706;
                continue;
            }
            0x501706 => {
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x15; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x501781;
                continue;
            }
            0x50170F => {
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x23;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50176F; continue; }
                pc = 0x50171E;
                continue;
            }
            0x50171E => {
                ecx = ebp;
                ecx = ecx.wrapping_mul(0xC2);
                esi = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0xF445);
                edi = 0x6595BC;
                ecx = 8;
                eax = 0;
                fl_a = 0; fl_b = 0;
                if ecx != 0 { loop { let a = self.m.r8(esi); let b = self.m.r8(edi); esi = esi.wrapping_add(1); edi = edi.wrapping_add(1); ecx -= 1; fl_a = a as u32; fl_b = b as u32; if a != b || ecx == 0 { break; } } }
                if fl_a != fl_b { pc = 0x50176F; continue; }
                pc = 0x50173D;
                continue;
            }
            0x50173D => {
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                { let v = 0x7C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                edi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50174F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x50174F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501340, 0x50174F);
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = ebp.wrapping_add(0x7F);
                ecx = ecx.wrapping_mul(0xF0);
                eax = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(1)));
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                ecx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50176D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x50176D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501340, 0x50176D);
                pc = 0x501788;
                continue;
            }
            0x50176F => {
                ecx = ebp.wrapping_add(0x7F);
                ecx = ecx.wrapping_mul(0xF0);
                edx = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(1)));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x501781;
                continue;
            }
            0x501781 => {
                edi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x501788);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff020(&mut r) { self.gen_bt.push(0x501788); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501340, 0x501788);
                pc = 0x501788;
                continue;
            }
            0x501788 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x14);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x501793);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x501793); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501340, 0x501793);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5017B0; continue; }
                pc = 0x501797;
                continue;
            }
            0x501797 => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp.wrapping_add(0x3B8);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5017B0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5017B0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501340, 0x5017B0);
                pc = 0x5017B0;
                continue;
            }
            0x5017B0 => {
                eax = self.m.r32(esp.wrapping_add(0x3C0));
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 4;
                if fl_a > fl_b { pc = 0x501862; continue; }
                pc = 0x5017C3;
                continue;
            }
            0x5017C3 => {
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x5018DC));
                continue;
            }
            0x5017CA => {
                ecx = self.m.r32(esp.wrapping_add(0x7D0));
                ebp = ebp.wrapping_mul(0x51C);
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x9C);
                let addo = 0x4628;
                eax = eax.wrapping_add(0x4628);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                ebp = ebp.wrapping_add(eax);
                fl_a = ebp; fl_b = addo;
                ebp = ecx.wrapping_add(ebp.wrapping_mul(1)).wrapping_sub(0x580);
                pc = 0x50185E;
                continue;
            }
            0x5017F0 => {
                ecx = self.m.r32(esp.wrapping_add(0x7D0));
                ebp = ebp.wrapping_mul(0x51C);
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x9C);
                let addo = 0x4628;
                eax = eax.wrapping_add(0x4628);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                ebp = ebp.wrapping_add(eax);
                fl_a = ebp; fl_b = addo;
                ebp = ecx.wrapping_add(ebp.wrapping_mul(1)).wrapping_sub(0x578);
                pc = 0x50185E;
                continue;
            }
            0x501816 => {
                ecx = self.m.r32(esp.wrapping_add(0x7D0));
                ebp = ebp.wrapping_mul(0x51C);
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                let addo = 0xFFFFFFF7;
                ecx = ecx.wrapping_add(0xFFFFFFF7);
                fl_a = ecx; fl_b = addo;
                ecx = ecx.wrapping_mul(0x9C);
                let addo = 0x4628;
                eax = eax.wrapping_add(0x4628);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                let addo = ecx;
                ebp = ebp.wrapping_add(ecx);
                fl_a = ebp; fl_b = addo;
                pc = 0x50185E;
                continue;
            }
            0x50183A => {
                ecx = self.m.r32(esp.wrapping_add(0x7D0));
                ebp = ebp.wrapping_mul(0x51C);
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x9C);
                let addo = 0x4628;
                eax = eax.wrapping_add(0x4628);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                ebp = ebp.wrapping_add(eax);
                fl_a = ebp; fl_b = addo;
                ebp = ecx.wrapping_add(ebp.wrapping_mul(1)).wrapping_sub(0x574);
                pc = 0x50185E;
                continue;
            }
            0x50185E => {
                let addo = 1;
                { let v = (self.m.r32(ebp).wrapping_add(1)); self.m.w32(ebp, v); }
                fl_a = self.m.r32(ebp); fl_b = addo;
                pc = 0x501862;
                continue;
            }
            0x501862 => {
                edx = self.m.r32(esp.wrapping_add(0x2C));
                eax = self.m.r32(esp.wrapping_add(0x30));
                esi = self.m.r32(esp.wrapping_add(0x3C0));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x3B8), (edx));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x14);
                self.m.w32(esp.wrapping_add(0x3C0), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50188A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x50188A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501340, 0x50188A);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5018A7; continue; }
                pc = 0x50188E;
                continue;
            }
            0x50188E => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp.wrapping_add(0x3B8);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x5F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5018A7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5018A7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501340, 0x5018A7);
                pc = 0x5018A7;
                continue;
            }
            0x5018A7 => {
                eax = esi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x7B4;
                esp = esp.wrapping_add(0x7B4);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5018B6 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x7B4;
                esp = esp.wrapping_add(0x7B4);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5018f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5018f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5018F0, 0);
        let mut pc = 0x5018F0u32;
        loop {
            match pc {
            0x5018F0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x18;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50193A; continue; }
                pc = 0x501907;
                continue;
            }
            0x501907 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esi.wrapping_add(0x84));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esi.wrapping_add(0x88));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50191B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x50191B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5018F0, 0x50191B);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x501926; continue; }
                pc = 0x50191F;
                continue;
            }
            0x50191F => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x501926 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50192E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x50192E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5018F0, 0x50192E);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x50193A => {
                edx = self.m.r32(esi.wrapping_add(0x34));
                eax = self.m.r32(eax.wrapping_add(0x528));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0xDC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x501954);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb9d0(&mut r) { self.gen_bt.push(0x501954); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5018F0, 0x501954);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x50195F; continue; }
                pc = 0x501958;
                continue;
            }
            0x501958 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x50195F => {
                fl_a = self.m.r32(esi.wrapping_add(0xAC)); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x501972; continue; }
                pc = 0x501968;
                continue;
            }
            0x501968 => {
                self.m.w32(esi.wrapping_add(0xAC), (0));
                pc = 0x501972;
                continue;
            }
            0x501972 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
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

    /// WA 0x501980 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_501980(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x501980, 0);
        let mut pc = 0x501980u32;
        loop {
            match pc {
            0x501980 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(ecx.wrapping_add(0x2C));
                fl_a = (((self.m.r8(eax.wrapping_add(0x7E40)) as u32)) & 0xFF); fl_b = ((2) & 0xFF);
                if fl_a < fl_b { pc = 0x5019DB; continue; }
                pc = 0x501996;
                continue;
            }
            0x501996 => {
                fl_a = self.m.r32(esi.wrapping_add(0x30)); fl_b = 5;
                if fl_a != fl_b { pc = 0x5019DB; continue; }
                pc = 0x50199C;
                continue;
            }
            0x50199C => {
                eax = self.m.r32(ecx.wrapping_add(0x90));
                { let p = (eax as i32 as i64) * (self.m.r32(ecx.wrapping_add(0x7C)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x90), (eax));
                eax = self.m.r32(ecx.wrapping_add(0x94));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (self.m.r32(ecx.wrapping_add(0x7C)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x94), (eax));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ecx.wrapping_add(0x90), (eax));
                self.m.w32(ecx.wrapping_add(0x94), (eax));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5019DB => {
                esi = self.m.r32(ecx.wrapping_add(0x7C));
                eax = self.m.r32(ecx.wrapping_add(0x90));
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                self.m.w32(ecx.wrapping_add(0x90), (eax));
                eax = self.m.r32(ecx.wrapping_add(0x94));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                self.m.w32(ecx.wrapping_add(0x94), (eax));
                esi = self.m.r32(esp);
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

    /// WA 0x501a20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_501a20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x501A20, 0);
        let mut pc = 0x501A20u32;
        loop {
            match pc {
            0x501A20 => {
                eax = self.m.r32(ecx.wrapping_add(0x2C));
                fl_a = (((self.m.r8(eax.wrapping_add(0x7E40)) as u32)) & 0xFF); fl_b = ((2) & 0xFF);
                if fl_a < fl_b { pc = 0x501A41; continue; }
                pc = 0x501A2C;
                continue;
            }
            0x501A2C => {
                fl_a = self.m.r32(edx.wrapping_add(0x30)); fl_b = 5;
                if fl_a != fl_b { pc = 0x501A41; continue; }
                pc = 0x501A32;
                continue;
            }
            0x501A32 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ecx.wrapping_add(0x90), (eax));
                self.m.w32(ecx.wrapping_add(0x94), (eax));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x501A41 => {
                eax = self.m.r32(ecx.wrapping_add(0x90));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ecx.wrapping_add(0x7C));
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                self.m.w32(ecx.wrapping_add(0x90), (eax));
                eax = self.m.r32(ecx.wrapping_add(0x94));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ecx.wrapping_add(0x94), (eax));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x501a80 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_501a80(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x501A80, 0);
        let mut pc = 0x501A80u32;
        loop {
            match pc {
            0x501A80 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = 0x60B728; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x14));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x14));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x24));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 9; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x501AB0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fed50(&mut r) { self.gen_bt.push(0x501AB0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501A80, 0x501AB0);
                eax = self.m.r32(esp.wrapping_add(0x28));
                edx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (edx));
                self.m.w32(ebx, (0x664248));
                self.m.w32(ebx.wrapping_add(0x20), (9));
                edi = ebx.wrapping_add(0x120);
                ecx = 0xB;
                esi = ebp;
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                ecx = self.m.r32(eax);
                self.m.w32(ebx.wrapping_add(0x14C), (ecx));
                ecx = self.m.r32(eax.wrapping_add(4));
                self.m.w32(ebx.wrapping_add(0x150), (ecx));
                ecx = self.m.r32(eax.wrapping_add(8));
                self.m.w32(ebx.wrapping_add(0x154), (ecx));
                eax = self.m.r32(eax.wrapping_add(0xC));
                self.m.w32(ebx.wrapping_add(0x158), (eax));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                let addo = 0x600;
                eax = eax.wrapping_add(0x600);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebx.wrapping_add(0x108), (edx));
                ecx = self.m.r32(eax.wrapping_add(0x3000));
                fl_a = ecx; fl_b = edx;
                if fl_a != fl_b { pc = 0x501B16; continue; }
                pc = 0x501B11;
                continue;
            }
            0x501B11 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x501B45;
                continue;
            }
            0x501B16 => {
                edx = self.m.r32(eax.wrapping_add(0x3004));
                let addo = 0xFFFFFFFF;
                ecx = ecx.wrapping_add(0xFFFFFFFF);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x3000), (ecx));
                ecx = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)));
                self.m.w32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x2000), (edx));
                edx = self.m.r32(eax.wrapping_add(0x3004));
                self.m.w32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x1000), (ecx));
                let addo = 1;
                { let v = (self.m.r32(eax.wrapping_add(0x3004)).wrapping_add(1)); self.m.w32(eax.wrapping_add(0x3004), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x3004)); fl_b = addo;
                eax = ecx;
                pc = 0x501B45;
                continue;
            }
            0x501B45 => {
                self.m.w32(ebx.wrapping_add(0x10C), (eax));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                let addo = 0x600;
                eax = eax.wrapping_add(0x600);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x501B59);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541790(&mut r) { self.gen_bt.push(0x501B59); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501A80, 0x501B59);
                edi = self.m.r32(ebp.wrapping_add(0xC));
                eax = 0x1388;
                self.m.w32(ebx.wrapping_add(0xFC), (eax));
                self.m.w32(ebx.wrapping_add(0x100), (eax));
                self.m.w32(ebx.wrapping_add(0x104), (eax));
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x114), (eax));
                self.m.w32(ebx.wrapping_add(0x118), (eax));
                self.m.w32(ebx.wrapping_add(0x11C), (eax));
                self.m.w32(ebx.wrapping_add(0x110), (eax));
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx;
                self.m.w32(ebx.wrapping_add(0x34), (2));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x501B9F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x501B9F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501A80, 0x501B9F);
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                edx = self.m.r32(ebp.wrapping_add(0x14));
                esi = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(ebx.wrapping_add(0x90), (ecx));
                self.m.w32(ebx.wrapping_add(0x94), (edx));
                eax = (eax & !0xFF) | (((self.m.r8(esi.wrapping_add(0x7E40)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((2) & 0xFF);
                ecx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                ecx = ecx & 0x20;
                fl_a = ecx; fl_b = 0;
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((8) & 0xFF);
                eax = self.m.r32(ebp.wrapping_add(0xC));
                edx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = self.m.r32(ebp.wrapping_add(8));
                eax = eax.wrapping_add(self.m.r32(ebp.wrapping_add(8)));
                fl_a = eax; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = 0; fl_b = edx;
                edx = 0u32.wrapping_sub(edx);
                edx = edx & 0x10;
                fl_a = edx; fl_b = 0;
                ecx = ecx | edx;
                fl_a = ecx; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = ecx | 0x421806;
                fl_a = ecx; fl_b = 0;
                edx = edx & 0xFF;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebx.wrapping_add(0x34), (ecx));
                ecx = eax;
                fl_c = (((ecx as i32) >> (8 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (8 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                ecx = ecx & 0xFFFF;
                fl_a = ecx; fl_b = 0;
                eax = 0x66666667;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (3 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (3 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                ecx = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0xCCCC);
                eax = 0x9999;
                self.m.w32(ebx.wrapping_add(0x6C), (eax));
                self.m.w32(ebx.wrapping_add(0x70), (eax));
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x54), (ecx));
                ecx = 0xFFFFFFF4;
                self.m.w32(ebx.wrapping_add(0x74), (eax));
                self.m.w32(ebx.wrapping_add(0x4C), (0x10000));
                self.m.w32(ebx.wrapping_add(0x40), (eax));
                self.m.w32(ebx.wrapping_add(0x3C), (1));
                fl_a = self.m.r32(esi.wrapping_add(0x5DC)); fl_b = ecx;
                edx = eax.wrapping_add(0xC);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x501C47; continue; }
                pc = 0x501C41;
                continue;
            }
            0x501C41 => {
                self.m.w32(esi.wrapping_add(0x5DC), (edx));
                pc = 0x501C47;
                continue;
            }
            0x501C47 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x7E48)); fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x501C58; continue; }
                pc = 0x501C52;
                continue;
            }
            0x501C52 => {
                self.m.w32(eax.wrapping_add(0x7E48), (edx));
                pc = 0x501C58;
                continue;
            }
            0x501C58 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebx;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x501c70 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_501c70(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x501C70, 0);
        let mut pc = 0x501C70u32;
        loop {
            match pc {
            0x501C70 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi.wrapping_add(0x10C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x2C));
                let addo = 0x600;
                eax = eax.wrapping_add(0x600);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi, (0x664248));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x501C8D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541860(&mut r) { self.gen_bt.push(0x501C8D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501C70, 0x501C8D);
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x501C94);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fef30(&mut r) { self.gen_bt.push(0x501C94); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501C70, 0x501C94);
                fl_a = (((self.m.r8(esp.wrapping_add(8)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x501CA4; continue; }
                pc = 0x501C9B;
                continue;
            }
            0x501C9B => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x501CA1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x501CA1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501C70, 0x501CA1);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x501CA4;
                continue;
            }
            0x501CA4 => {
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

    /// WA 0x501cb0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_501cb0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x501CB0, 0);
        let mut pc = 0x501CB0u32;
        loop {
            match pc {
            0x501CB0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x501CB8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff080(&mut r) { self.gen_bt.push(0x501CB8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501CB0, 0x501CB8);
                self.m.w32(edi, (0x664248));
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0xC));
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0xFFFFFFFF;
                self.m.w32(esi.wrapping_add(0xC), (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x501D63; continue; }
                pc = 0x501CE1;
                continue;
            }
            0x501CE1 => {
                ecx = self.m.r32(esi);
                { let v = 0x50; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi.wrapping_add(0xFC);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x501CF4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x501CF4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501CB0, 0x501CF4);
                ecx = self.m.r32(esi.wrapping_add(0xC));
                eax = self.m.r32(esi);
                let addo = 0x53;
                ecx = ecx.wrapping_add(0x53);
                fl_a = ecx; fl_b = addo;
                ecx = ecx & 0xFFFFFFFC;
                fl_a = ecx; fl_b = 0;
                self.m.w32(esi.wrapping_add(0xC), (ecx));
                eax = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)));
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esi.wrapping_add(0xC), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x501D13);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5238e0(&mut r) { self.gen_bt.push(0x501D13); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501CB0, 0x501D13);
                self.m.w32(edi.wrapping_add(0x14C), (eax));
                ecx = self.m.r32(esi.wrapping_add(0xC));
                edx = self.m.r32(esi);
                let addo = 3;
                ecx = ecx.wrapping_add(3);
                fl_a = ecx; fl_b = addo;
                ecx = ecx & 0xFFFFFFFC;
                fl_a = ecx; fl_b = 0;
                self.m.w32(esi.wrapping_add(0xC), (ecx));
                eax = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(1)));
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esi.wrapping_add(0xC), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x501D35);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5238e0(&mut r) { self.gen_bt.push(0x501D35); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501CB0, 0x501D35);
                self.m.w32(edi.wrapping_add(0x150), (eax));
                eax = self.m.r32(esi.wrapping_add(0xC));
                ecx = self.m.r32(esi);
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0xC), (eax));
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                eax = self.m.r32(ecx);
                self.m.w32(edi.wrapping_add(0x154), (eax));
                ecx = self.m.r32(ecx.wrapping_add(4));
                self.m.w32(edi.wrapping_add(0x158), (ecx));
                let addo = 8;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(8)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = edi;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x501D63 => {
                edx = self.m.r32(esi);
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                { let v = 0x60; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi.wrapping_add(0xFC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x501D76);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x501D76); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501CB0, 0x501D76);
                let addo = 0x60;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(0x60)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                eax = edi;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x501d80 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_501d80(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x501D80, 0);
        let mut pc = 0x501D80u32;
        loop {
            match pc {
            0x501D80 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0xC));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x501D8F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff1c0(&mut r) { self.gen_bt.push(0x501D8F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501D80, 0x501D8F);
                eax = self.m.r32(esi);
                ecx = self.m.r32(esi.wrapping_add(0xC));
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)), (9) as u8);
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0xC));
                self.m.w32(esi.wrapping_add(8), (eax));
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0xFFFFFFFF;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x501E02; continue; }
                pc = 0x501DB1;
                continue;
            }
            0x501DB1 => {
                ecx = ebx.wrapping_add(0xFC);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x50;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x501DC2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x501DC2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501D80, 0x501DC2);
                eax = self.m.r32(ebx.wrapping_add(0x14C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x501DCD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523850(&mut r) { self.gen_bt.push(0x501DCD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501D80, 0x501DCD);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x501DD5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460b0(&mut r) { self.gen_bt.push(0x501DD5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501D80, 0x501DD5);
                eax = self.m.r32(ebx.wrapping_add(0x150));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x501DE0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523850(&mut r) { self.gen_bt.push(0x501DE0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501D80, 0x501DE0);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x501DE8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460b0(&mut r) { self.gen_bt.push(0x501DE8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501D80, 0x501DE8);
                let addo = 0x154;
                ebx = ebx.wrapping_add(0x154);
                fl_a = ebx; fl_b = addo;
                edi = 8;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x501DF9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x501DF9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501D80, 0x501DF9);
                eax = edi.wrapping_sub(7);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x501E02 => {
                let addo = 0xFC;
                ebx = ebx.wrapping_add(0xFC);
                fl_a = ebx; fl_b = addo;
                edi = 0x60;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x501E13);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x501E13); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501D80, 0x501E13);
                eax = edi.wrapping_sub(0x5F);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x501e20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_501e20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x501E20, 0);
        let mut pc = 0x501E20u32;
        loop {
            match pc {
            0x4FF720 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0xC));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 3;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_add(8));
                esi = ecx;
                if fl_a > fl_b { pc = 0x4FF907; continue; }
                pc = 0x4FF73E;
                continue;
            }
            0x4FF73E => {
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x4FF9D8));
                continue;
            }
            0x4FF745 => {
                eax = self.m.r32(edi.wrapping_add(0x90));
                { let p = (eax as i32 as i64) * (self.m.r32(edi.wrapping_add(0x4C)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ecx = eax;
                eax = self.m.r32(esi.wrapping_add(0x90));
                ecx = (ecx >> 16) | (edx.wrapping_shl(16));
                fl_a = ecx; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (self.m.r32(esi.wrapping_add(0x4C)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ebx = eax;
                eax = self.m.r32(edi.wrapping_add(0x94));
                ebx = (ebx >> 16) | (edx.wrapping_shl(16));
                fl_a = ebx; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (self.m.r32(esi.wrapping_add(0x74)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                self.m.w32(edi.wrapping_add(0x94), (eax));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(edx.wrapping_add(0x528));
                fl_a = eax; fl_b = self.m.r32(edx.wrapping_add(0x234));
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FF7A3; continue; }
                pc = 0x4FF799;
                continue;
            }
            0x4FF799 => {
                self.m.w32(edi.wrapping_add(0x94), (0));
                pc = 0x4FF7A3;
                continue;
            }
            0x4FF7A3 => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x4FF7AC; continue; }
                pc = 0x4FF7A7;
                continue;
            }
            0x4FF7A7 => {
                edx = edx | 0xFFFFFFFF;
                fl_a = edx; fl_b = 0;
                pc = 0x4FF7B3;
                continue;
            }
            0x4FF7AC => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                pc = 0x4FF7B3;
                continue;
            }
            0x4FF7B3 => {
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x4FF7BC; continue; }
                pc = 0x4FF7B7;
                continue;
            }
            0x4FF7B7 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x4FF7C3;
                continue;
            }
            0x4FF7BC => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebx & ebx; fl_b = 0;
                eax = (eax & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                pc = 0x4FF7C3;
                continue;
            }
            0x4FF7C3 => {
                fl_a = edx; fl_b = eax;
                if fl_a != fl_b { pc = 0x4FF7EB; continue; }
                pc = 0x4FF7C7;
                continue;
            }
            0x4FF7C7 => {
                eax = self.m.r32(esi.wrapping_add(0x90));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebx = eax;
                eax = self.m.r32(edi.wrapping_add(0x90));
                ebx = ebx ^ edx;
                fl_a = ebx; fl_b = 0;
                fl_a = ebx; fl_b = edx;
                ebx = ebx.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4FF9C9; continue; }
                pc = 0x4FF7E7;
                continue;
            }
            0x4FF7E7 => {
                ebx = self.m.r32(esp.wrapping_add(0xC));
                pc = 0x4FF7EB;
                continue;
            }
            0x4FF7EB => {
                fl_a = ecx; fl_b = ebx;
                ecx = ecx.wrapping_sub(ebx);
                eax = ecx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(edx.wrapping_add(0x528));
                fl_a = eax; fl_b = self.m.r32(edx.wrapping_add(0x234));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FF820; continue; }
                pc = 0x4FF805;
                continue;
            }
            0x4FF805 => {
                eax = ecx;
                ecx = 0x8000;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0xC), (eax));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4FF90D;
                continue;
            }
            0x4FF820 => {
                self.m.w32(esp.wrapping_add(0xC), (ecx));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4FF90D;
                continue;
            }
            0x4FF82B => {
                eax = self.m.r32(edi.wrapping_add(0x94));
                { let p = (eax as i32 as i64) * (self.m.r32(edi.wrapping_add(0x4C)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ebx = eax;
                eax = self.m.r32(esi.wrapping_add(0x94));
                ebx = (ebx >> 16) | (edx.wrapping_shl(16));
                fl_a = ebx; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (self.m.r32(esi.wrapping_add(0x4C)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ecx = eax;
                eax = self.m.r32(edi.wrapping_add(0x90));
                ecx = (ecx >> 16) | (edx.wrapping_shl(16));
                fl_a = ecx; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (self.m.r32(esi.wrapping_add(0x74)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                self.m.w32(edi.wrapping_add(0x90), (eax));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(edx.wrapping_add(0x528));
                fl_a = eax; fl_b = self.m.r32(edx.wrapping_add(0x234));
                self.m.w32(esp.wrapping_add(0xC), (ecx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FF889; continue; }
                pc = 0x4FF87F;
                continue;
            }
            0x4FF87F => {
                self.m.w32(edi.wrapping_add(0x90), (0));
                pc = 0x4FF889;
                continue;
            }
            0x4FF889 => {
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x4FF892; continue; }
                pc = 0x4FF88D;
                continue;
            }
            0x4FF88D => {
                edx = edx | 0xFFFFFFFF;
                fl_a = edx; fl_b = 0;
                pc = 0x4FF899;
                continue;
            }
            0x4FF892 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebx & ebx; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                pc = 0x4FF899;
                continue;
            }
            0x4FF899 => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x4FF8A2; continue; }
                pc = 0x4FF89D;
                continue;
            }
            0x4FF89D => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x4FF8A9;
                continue;
            }
            0x4FF8A2 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                eax = (eax & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                pc = 0x4FF8A9;
                continue;
            }
            0x4FF8A9 => {
                fl_a = edx; fl_b = eax;
                if fl_a != fl_b { pc = 0x4FF8D1; continue; }
                pc = 0x4FF8AD;
                continue;
            }
            0x4FF8AD => {
                eax = self.m.r32(edi.wrapping_add(0x94));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = eax;
                eax = self.m.r32(esi.wrapping_add(0x94));
                ecx = ecx ^ edx;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = ecx; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4FF9C9; continue; }
                pc = 0x4FF8CD;
                continue;
            }
            0x4FF8CD => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                pc = 0x4FF8D1;
                continue;
            }
            0x4FF8D1 => {
                fl_a = ebx; fl_b = ecx;
                ebx = ebx.wrapping_sub(ecx);
                eax = ebx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(edx.wrapping_add(0x528));
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0x234));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FF8FD; continue; }
                pc = 0x4FF8EB;
                continue;
            }
            0x4FF8EB => {
                eax = ebx;
                edx = 0x8000;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ebx = eax;
                ebx = (ebx >> 16) | (edx.wrapping_shl(16));
                fl_a = ebx; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                pc = 0x4FF8FD;
                continue;
            }
            0x4FF8FD => {
                self.m.w32(esp.wrapping_add(0xC), (0));
                pc = 0x4FF90D;
                continue;
            }
            0x4FF907 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                pc = 0x4FF90D;
                continue;
            }
            0x4FF90D => {
                eax = self.m.r32(esi.wrapping_add(0x4C));
                ecx = self.m.r32(esp.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FF91B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x4FF91B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501E20, 0x4FF91B);
                edx = self.m.r32(esi.wrapping_add(0x4C));
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x90)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x90), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x90)); fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FF92B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x4FF92B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501E20, 0x4FF92B);
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x94)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x94), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x94)); fl_b = addo;
                eax = self.m.r32(edi.wrapping_add(0x4C));
                ecx = self.m.r32(esp.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FF93F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x4FF93F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501E20, 0x4FF93F);
                edx = self.m.r32(edi.wrapping_add(0x4C));
                fl_a = self.m.r32(edi.wrapping_add(0x90)); fl_b = eax;
                { let v = (self.m.r32(edi.wrapping_add(0x90)).wrapping_sub(eax)); self.m.w32(edi.wrapping_add(0x90), v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FF94F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x4FF94F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501E20, 0x4FF94F);
                fl_a = self.m.r32(edi.wrapping_add(0x94)); fl_b = eax;
                { let v = (self.m.r32(edi.wrapping_add(0x94)).wrapping_sub(eax)); self.m.w32(edi.wrapping_add(0x94), v); }
                eax = self.m.r32(edi.wrapping_add(0x94));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = eax;
                eax = self.m.r32(edi.wrapping_add(0x90));
                ecx = ecx ^ edx;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                eax = self.m.r32(edx.wrapping_add(0x528));
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0x23C));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FF990; continue; }
                pc = 0x4FF980;
                continue;
            }
            0x4FF980 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(edi.wrapping_add(0x94), (ecx));
                self.m.w32(edi.wrapping_add(0x90), (ecx));
                pc = 0x4FF992;
                continue;
            }
            0x4FF990 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4FF992;
                continue;
            }
            0x4FF992 => {
                eax = self.m.r32(esi.wrapping_add(0x94));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edi = eax;
                eax = self.m.r32(esi.wrapping_add(0x90));
                edi = edi ^ edx;
                fl_a = edi; fl_b = 0;
                fl_a = edi; fl_b = edx;
                edi = edi.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                eax = self.m.r32(edx.wrapping_add(0x528));
                fl_a = edi; fl_b = self.m.r32(eax.wrapping_add(0x23C));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FF9C9; continue; }
                pc = 0x4FF9BD;
                continue;
            }
            0x4FF9BD => {
                self.m.w32(esi.wrapping_add(0x94), (ecx));
                self.m.w32(esi.wrapping_add(0x90), (ecx));
                pc = 0x4FF9C9;
                continue;
            }
            0x4FF9C9 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x501E20 => {
                pc = 0x4FF720;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x501e30 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_501e30(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x501E30, 0);
        let mut pc = 0x501E30u32;
        loop {
            match pc {
            0x501E30 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                eax = self.m.r32(edi.wrapping_add(0x94));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = eax;
                eax = self.m.r32(edi.wrapping_add(0x90));
                ecx = ecx ^ edx;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                eax = 0x66666667;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (1 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (1 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x501E65);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff020(&mut r) { self.gen_bt.push(0x501E65); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501E30, 0x501E65);
                ecx = self.m.r32(esp.wrapping_add(0xC));
                edx = self.m.r32(esp.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x501E76);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ffed0(&mut r) { self.gen_bt.push(0x501E76); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501E30, 0x501E76);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x501e80 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_501e80(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x501E80, 0);
        let mut pc = 0x501E80u32;
        loop {
            match pc {
            0x501E80 => {
                fl_a = self.m.r32(ecx.wrapping_add(0xFC)); fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                if fl_a == fl_b { pc = 0x501EA0; continue; }
                pc = 0x501E8E;
                continue;
            }
            0x501E8E => {
                eax = self.m.r32(ecx.wrapping_add(0x114));
                edx = self.m.r32(ecx.wrapping_add(0x14C));
                self.m.w32(edi, (eax));
                self.m.w32(ebx, (edx));
                pc = 0x501EC0;
                continue;
            }
            0x501EA0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ecx.wrapping_add(0x104));
                eax = esi;
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0x100));
                eax = eax.wrapping_sub(self.m.r32(ecx.wrapping_add(0x100)));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = esi as i32 as i64; if d == 0 { return Err(Gap::Insn(0x501EB3)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(edi, (eax));
                eax = self.m.r32(ecx.wrapping_add(0x150));
                self.m.w32(ebx, (eax));
                pc = 0x501EC0;
                continue;
            }
            0x501EC0 => {
                fl_a = self.m.r32(ecx.wrapping_add(0xB0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x501ED2; continue; }
                pc = 0x501EC9;
                continue;
            }
            0x501EC9 => {
                fl_a = self.m.r32(ecx.wrapping_add(0xA4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x501EDB; continue; }
                pc = 0x501ED2;
                continue;
            }
            0x501ED2 => {
                ecx = self.m.r32(ebx);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x501ED9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565d60(&mut r) { self.gen_bt.push(0x501ED9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501E80, 0x501ED9);
                self.m.w32(ebx, (eax));
                pc = 0x501EDB;
                continue;
            }
            0x501EDB => {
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

    /// WA 0x501ee0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_501ee0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x501EE0, 0);
        let mut pc = 0x501EE0u32;
        loop {
            match pc {
            0x501EE0 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0xC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esp.wrapping_add(0xC);
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x501EF7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_501e80(&mut r) { self.gen_bt.push(0x501EF7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501EE0, 0x501EF7);
                ecx = self.m.r32(esi.wrapping_add(0x10C));
                fl_a = ecx & ecx; fl_b = 0;
                edx = self.m.r32(esi.wrapping_add(0x84));
                eax = self.m.r32(esi.wrapping_add(0x88));
                esi = self.m.r32(esi.wrapping_add(0x2C));
                if (fl_a as i32) >= 0 { pc = 0x501F26; continue; }
                pc = 0x501F10;
                continue;
            }
            0x501F10 => {
                ecx = self.m.r32(esi.wrapping_add(0x3608));
                fl_a = ecx; fl_b = 0x100;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x501F2D; continue; }
                pc = 0x501F1E;
                continue;
            }
            0x501F1E => {
                ecx = self.m.r32(esi.wrapping_add(0x3604));
                pc = 0x501F2D;
                continue;
            }
            0x501F26 => {
                ecx = self.m.r32(esi.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x2600));
                pc = 0x501F2D;
                continue;
            }
            0x501F2D => {
                edi = self.m.r32(esp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ecx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x40000);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x524));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x501F4B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542060(&mut r) { self.gen_bt.push(0x501F4B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501EE0, 0x501F4B);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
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

    /// WA 0x501f60 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_501f60(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x501F60, 0);
        let mut pc = 0x501F60u32;
        loop {
            match pc {
            0x501F60 => {
                eax = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B6A8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0xE8F5;
                { let v = (self.m.r32(edi.wrapping_add(0x118)).wrapping_add(0xE8F5)); self.m.w32(edi.wrapping_add(0x118), v); }
                fl_a = self.m.r32(edi.wrapping_add(0x118)); fl_b = addo;
                eax = self.m.r32(edi.wrapping_add(0x118));
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50201A; continue; }
                pc = 0x501F93;
                continue;
            }
            0x501F93 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(edi.wrapping_add(0x84));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(edi.wrapping_add(0x88));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x19);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x501FAD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x501FAD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501F60, 0x501FAD);
                self.m.w32(esp.wrapping_add(0xC), (eax));
                pc = 0x501FB1;
                continue;
            }
            0x501FB1 => {
                { let v = 0x88; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x501FBB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x501FBB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501F60, 0x501FBB);
                { let v = 0x68; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x501FC7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x501FC7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501F60, 0x501FC7);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x10), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (0));
                if fl_a == 0 { pc = 0x501FF9; continue; }
                pc = 0x501FDA;
                continue;
            }
            0x501FDA => {
                eax = self.m.r32(edi.wrapping_add(0x120));
                ecx = self.m.r32(edi.wrapping_add(0x154));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp.wrapping_sub(0xA0000);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x501FF9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_554750(&mut r) { self.gen_bt.push(0x501FF9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x501F60, 0x501FF9);
                pc = 0x501FF9;
                continue;
            }
            0x501FF9 => {
                self.m.w32(esp.wrapping_add(0x1C), (0xFFFFFFFF));
                let addo = 0xFFFF0000;
                { let v = (self.m.r32(edi.wrapping_add(0x118)).wrapping_add(0xFFFF0000)); self.m.w32(edi.wrapping_add(0x118), v); }
                fl_a = self.m.r32(edi.wrapping_add(0x118)); fl_b = addo;
                fl_a = self.m.r32(edi.wrapping_add(0x118)); fl_b = 0x10000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x501FB1; continue; }
                pc = 0x502017;
                continue;
            }
            0x502017 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x50201A;
                continue;
            }
            0x50201A => {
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

    /// WA 0x502030 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_502030(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x502030, 0);
        let mut pc = 0x502030u32;
        loop {
            match pc {
            0x502030 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi.wrapping_add(0x120));
                ecx = self.m.r32(esi.wrapping_add(0x158));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x84));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x88));
                { let v = 0x64; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502056);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_548080(&mut r) { self.gen_bt.push(0x502056); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502030, 0x502056);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = 0xFFFFFFF4;
                fl_a = self.m.r32(eax.wrapping_add(0x5DC)); fl_b = ecx;
                edx = 0xC;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x502071; continue; }
                pc = 0x50206B;
                continue;
            }
            0x50206B => {
                self.m.w32(eax.wrapping_add(0x5DC), (edx));
                pc = 0x502071;
                continue;
            }
            0x502071 => {
                esi = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(esi.wrapping_add(0x7E48)); fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x502082; continue; }
                pc = 0x50207C;
                continue;
            }
            0x50207C => {
                self.m.w32(esi.wrapping_add(0x7E48), (edx));
                pc = 0x502082;
                continue;
            }
            0x502082 => {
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

    /// WA 0x502090 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_502090(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x502090, 0);
        let mut pc = 0x502090u32;
        loop {
            match pc {
            0x502090 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                eax = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = esp; fl_b = 0x1C;
                esp = esp.wrapping_sub(0x1C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                ecx = eax.wrapping_sub(2);
                fl_a = ecx; fl_b = 0x49;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a > fl_b { pc = 0x50237A; continue; }
                pc = 0x5020AD;
                continue;
            }
            0x5020AD => {
                ecx = (self.m.r8(ecx.wrapping_add(0x5023AC)) as u32);
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x502398));
                continue;
            }
            0x5020BB => {
                edx = self.m.r32(ebp.wrapping_add(0x14));
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                let addo = 0x51E;
                { let v = (self.m.r32(esi.wrapping_add(0x114)).wrapping_add(0x51E)); self.m.w32(esi.wrapping_add(0x114), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x114)); fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebp.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5020D9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff280(&mut r) { self.gen_bt.push(0x5020D9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502090, 0x5020D9);
                eax = self.m.r32(esi.wrapping_add(0x94));
                edi = self.m.r32(esi.wrapping_add(0x88));
                ebx = self.m.r32(esi.wrapping_add(0x84));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                eax = self.m.r32(esi.wrapping_add(0xFC));
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0xC), (edi));
                if fl_a == 0 { pc = 0x50214A; continue; }
                pc = 0x5020FD;
                continue;
            }
            0x5020FD => {
                let addo = 0xFFFFFFEC;
                eax = eax.wrapping_add(0xFFFFFFEC);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_add(0xFC), (eax));
                if (fl_a as i32) >= 0 { pc = 0x502112; continue; }
                pc = 0x502108;
                continue;
            }
            0x502108 => {
                self.m.w32(esi.wrapping_add(0xFC), (0));
                pc = 0x502112;
                continue;
            }
            0x502112 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502119);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb580(&mut r) { self.gen_bt.push(0x502119); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502090, 0x502119);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x502125; continue; }
                pc = 0x50211D;
                continue;
            }
            0x50211D => {
                fl_a = self.m.r32(esi.wrapping_add(0xFC)); fl_b = eax;
                if fl_a == fl_b { pc = 0x502193; continue; }
                pc = 0x502125;
                continue;
            }
            0x502125 => {
                ecx = self.m.r32(esi.wrapping_add(0x10C));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x600;
                eax = eax.wrapping_add(0x600);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502139);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541790(&mut r) { self.gen_bt.push(0x502139); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502090, 0x502139);
                fl_a = self.m.r32(esi.wrapping_add(0xB0)); fl_b = 0;
                edx = edi;
                ecx = ebx;
                if fl_a == fl_b { pc = 0x502181; continue; }
                pc = 0x502146;
                continue;
            }
            0x502146 => {
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x502183;
                continue;
            }
            0x50214A => {
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502156);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547d10(&mut r) { self.gen_bt.push(0x502156); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502090, 0x502156);
                let addo = 0xFFFFFFEC;
                { let v = (self.m.r32(esi.wrapping_add(0x100)).wrapping_add(0xFFFFFFEC)); self.m.w32(esi.wrapping_add(0x100), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x100)); fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(0x100)); fl_b = 0;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x502112; continue; }
                pc = 0x502166;
                continue;
            }
            0x502166 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50216D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_502030(&mut r) { self.gen_bt.push(0x50216D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502090, 0x50216D);
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502178);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x502178); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502090, 0x502178);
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
            0x502181 => {
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x502183;
                continue;
            }
            0x502183 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502189);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547d10(&mut r) { self.gen_bt.push(0x502189); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502090, 0x502189);
                edx = 0xC;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502193);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547ed0(&mut r) { self.gen_bt.push(0x502193); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502090, 0x502193);
                pc = 0x502193;
                continue;
            }
            0x502193 => {
                fl_a = self.m.r32(esi.wrapping_add(0xB0)); fl_b = 0;
                if fl_a == fl_b { pc = 0x502241; continue; }
                pc = 0x5021A0;
                continue;
            }
            0x5021A0 => {
                let addo = 0x4000;
                { let v = (self.m.r32(esi.wrapping_add(0x11C)).wrapping_add(0x4000)); self.m.w32(esi.wrapping_add(0x11C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x11C)); fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(0x11C)); fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x502227; continue; }
                pc = 0x5021B6;
                continue;
            }
            0x5021B6 => {
                pc = 0x5021C0;
                continue;
            }
            0x5021C0 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                let addo = 0xFFFF0000;
                { let v = (self.m.r32(esi.wrapping_add(0x11C)).wrapping_add(0xFFFF0000)); self.m.w32(esi.wrapping_add(0x11C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x11C)); fl_b = addo;
                eax = self.m.r32(ecx.wrapping_add(0x45F0));
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x45F0), (eax));
                fl_c = (eax >> (16 - 1)) & 1;
                eax = (eax >> (0x10 & 31));
                fl_a = eax; fl_b = 0;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                eax = eax & 3;
                fl_a = eax; fl_b = 0;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x18);
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                self.m.w32(esp.wrapping_add(0x1C), (edi));
                self.m.w32(esp.wrapping_add(0x20), (ecx));
                self.m.w32(esp.wrapping_add(0x24), (ecx));
                self.m.w32(esp.wrapping_add(0x28), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50220C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x50220C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502090, 0x50220C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esp.wrapping_add(0x1C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502217);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5471b0(&mut r) { self.gen_bt.push(0x502217); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502090, 0x502217);
                fl_a = self.m.r32(esi.wrapping_add(0x11C)); fl_b = 0x10000;
                edi = self.m.r32(esp.wrapping_add(0xC));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5021C0; continue; }
                pc = 0x502227;
                continue;
            }
            0x502227 => {
                fl_a = self.m.r32(esi.wrapping_add(0x110)); fl_b = 0;
                if fl_a != fl_b { pc = 0x502241; continue; }
                pc = 0x502230;
                continue;
            }
            0x502230 => {
                self.m.w32(esi.wrapping_add(0x34), (0x400000));
                self.m.w32(esi.wrapping_add(0x110), (1));
                pc = 0x502241;
                continue;
            }
            0x502241 => {
                fl_a = self.m.r32(esi.wrapping_add(0x108)); fl_b = 0;
                if fl_a != fl_b { pc = 0x502279; continue; }
                pc = 0x50224A;
                continue;
            }
            0x50224A => {
                fl_a = self.m.r32(esi.wrapping_add(0xA4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x502279; continue; }
                pc = 0x502253;
                continue;
            }
            0x502253 => {
                ecx = 0x10000;
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = ecx;
                self.m.w32(esi.wrapping_add(0x108), (1));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x502279; continue; }
                pc = 0x502268;
                continue;
            }
            0x502268 => {
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x39; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ecx;
                edi = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502275);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x502275); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502090, 0x502275);
                edi = self.m.r32(esp.wrapping_add(0xC));
                pc = 0x502279;
                continue;
            }
            0x502279 => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                fl_c = (((edi as i32) >> (16 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (0x10 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                fl_a = edi; fl_b = self.m.r32(edx.wrapping_add(0x5E4));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50229B; continue; }
                pc = 0x502287;
                continue;
            }
            0x502287 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(4));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502292);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x502292); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502090, 0x502292);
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
            0x50229B => {
                fl_a = self.m.r32(esi.wrapping_add(0x108)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5022B7; continue; }
                pc = 0x5022A4;
                continue;
            }
            0x5022A4 => {
                fl_a = self.m.r32(esi.wrapping_add(0xA4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5022B7; continue; }
                pc = 0x5022AD;
                continue;
            }
            0x5022AD => {
                self.m.w32(esi.wrapping_add(0x108), (0));
                pc = 0x5022B7;
                continue;
            }
            0x5022B7 => {
                fl_a = self.m.r32(esi.wrapping_add(0x110)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5022D0; continue; }
                pc = 0x5022C0;
                continue;
            }
            0x5022C0 => {
                fl_a = self.m.r32(esi.wrapping_add(0xFC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5022D0; continue; }
                pc = 0x5022C9;
                continue;
            }
            0x5022C9 => {
                edi = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5022D0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_501f60(&mut r) { self.gen_bt.push(0x5022D0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502090, 0x5022D0);
                pc = 0x5022D0;
                continue;
            }
            0x5022D0 => {
                edx = 0xC;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5022DA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547ed0(&mut r) { self.gen_bt.push(0x5022DA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502090, 0x5022DA);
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
            0x5022E3 => {
                fl_a = self.m.r32(esi.wrapping_add(0x110)); fl_b = 0;
                if fl_a != fl_b { pc = 0x50238E; continue; }
                pc = 0x5022F0;
                continue;
            }
            0x5022F0 => {
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(ebp.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502304);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff280(&mut r) { self.gen_bt.push(0x502304); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502090, 0x502304);
                self.m.w32(esi.wrapping_add(0x90), (0));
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
            0x502317 => {
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(ebp.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50232B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff280(&mut r) { self.gen_bt.push(0x50232B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502090, 0x50232B);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (eax & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502333);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5003d0(&mut r) { self.gen_bt.push(0x502333); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502090, 0x502333);
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50233A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_501ee0(&mut r) { self.gen_bt.push(0x50233A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502090, 0x50233A);
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502341);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_500630(&mut r) { self.gen_bt.push(0x502341); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502090, 0x502341);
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
            0x50234A => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x110)); fl_b = edi;
                if fl_a != fl_b { pc = 0x50238E; continue; }
                pc = 0x502354;
                continue;
            }
            0x502354 => {
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(ebp.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ecx.wrapping_add(0x14), (edi));
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50236B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff280(&mut r) { self.gen_bt.push(0x50236B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502090, 0x50236B);
                self.m.w32(esi.wrapping_add(0x90), (edi));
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
            0x50237A => {
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(ebp.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50238E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff280(&mut r) { self.gen_bt.push(0x50238E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502090, 0x50238E);
                pc = 0x50238E;
                continue;
            }
            0x50238E => {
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
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x502400 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_502400(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x502400, 0);
        let mut pc = 0x502400u32;
        loop {
            match pc {
            0x502400 => {
                eax = self.m.r32(ecx.wrapping_add(0x120));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x502410 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_502410(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x502410, 0);
        let mut pc = 0x502410u32;
        loop {
            match pc {
            0x502410 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                fl_a = self.m.r32(edi.wrapping_add(0x30)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x502488; continue; }
                pc = 0x50241D;
                continue;
            }
            0x50241D => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(eax.wrapping_add(0x528));
                self.m.w32(esi.wrapping_add(4), (0));
                ecx = self.m.r32(edi.wrapping_add(0x30));
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                ecx = ecx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x28);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50243D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdce0(&mut r) { self.gen_bt.push(0x50243D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502410, 0x50243D);
                ecx = esi.wrapping_add(0x18);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502445);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdce0(&mut r) { self.gen_bt.push(0x502445); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502410, 0x502445);
                edx = self.m.r32(edi.wrapping_add(0x2C));
                self.m.w32(edi.wrapping_add(0x30), (ebx));
                ebx = self.m.r32(edx.wrapping_add(0x528));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx.wrapping_add(0x18);
                self.m.w32(ebx.wrapping_add(4), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502461);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdc70(&mut r) { self.gen_bt.push(0x502461); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502410, 0x502461);
                eax = self.m.r32(edi.wrapping_add(0x30));
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x28);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502471);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdc70(&mut r) { self.gen_bt.push(0x502471); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502410, 0x502471);
                ecx = self.m.r32(edi.wrapping_add(0x38));
                edx = self.m.r32(ebx.wrapping_add(0x240));
                eax = self.m.r32(edx.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x464));
                self.m.w32(edi.wrapping_add(0xDC), (eax));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x502488;
                continue;
            }
            0x502488 => {
                edi = self.m.r32(esp);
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

    /// WA 0x502490 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_502490(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x502490, 0);
        let mut pc = 0x502490u32;
        loop {
            match pc {
            0x502490 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = 0x60B728; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x14));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x14));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x20));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xB; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5024C0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fed50(&mut r) { self.gen_bt.push(0x5024C0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502490, 0x5024C0);
                edx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (edx));
                self.m.w32(ebx, (0x664298));
                self.m.w32(ebx.wrapping_add(0x20), (0xF));
                eax = self.m.r32(ebp.wrapping_add(0x14));
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x5024E5; continue; }
                pc = 0x5024DB;
                continue;
            }
            0x5024DB => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x5024FF; continue; }
                pc = 0x5024E0;
                continue;
            }
            0x5024E0 => {
                fl_a = eax; fl_b = 2;
                eax = eax.wrapping_sub(2);
                if fl_a != fl_b { pc = 0x5024FF; continue; }
                pc = 0x5024E5;
                continue;
            }
            0x5024E5 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x154)); fl_b = edx;
                if fl_a != fl_b { pc = 0x5024FF; continue; }
                pc = 0x5024ED;
                continue;
            }
            0x5024ED => {
                eax = self.m.r32(ebp.wrapping_add(0x1C));
                let addo = 0xFFFFFFC2;
                eax = eax.wrapping_add(0xFFFFFFC2);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 8;
                if fl_a > fl_b { pc = 0x5024FF; continue; }
                pc = 0x5024F8;
                continue;
            }
            0x5024F8 => {
                self.m.w32(ebp.wrapping_add(0x14), (4));
                pc = 0x5024FF;
                continue;
            }
            0x5024FF => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(ebx.wrapping_add(0x10C), (edx));
                self.m.w32(ebx.wrapping_add(0xFC), (edx));
                self.m.w32(ebx.wrapping_add(0x108), (edx));
                self.m.w32(ebx.wrapping_add(0x104), (edx));
                edi = ebx.wrapping_add(0x110);
                ecx = 0xE5;
                esi = ebp;
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                let addo = 0x600;
                eax = eax.wrapping_add(0x600);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebx.wrapping_add(0x4A4), (edx));
                ecx = self.m.r32(eax.wrapping_add(0x3000));
                fl_a = ecx; fl_b = edx;
                if fl_a != fl_b { pc = 0x502543; continue; }
                pc = 0x50253E;
                continue;
            }
            0x50253E => {
                ecx = ecx | 0xFFFFFFFF;
                fl_a = ecx; fl_b = 0;
                pc = 0x502570;
                continue;
            }
            0x502543 => {
                edx = self.m.r32(eax.wrapping_add(0x3004));
                let addo = 0xFFFFFFFF;
                ecx = ecx.wrapping_add(0xFFFFFFFF);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x3000), (ecx));
                ecx = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)));
                self.m.w32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x2000), (edx));
                edx = self.m.r32(eax.wrapping_add(0x3004));
                self.m.w32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x1000), (ecx));
                let addo = 1;
                { let v = (self.m.r32(eax.wrapping_add(0x3004)).wrapping_add(1)); self.m.w32(eax.wrapping_add(0x3004), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x3004)); fl_b = addo;
                pc = 0x502570;
                continue;
            }
            0x502570 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x600;
                eax = eax.wrapping_add(0x600);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebx.wrapping_add(0x100), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502584);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541790(&mut r) { self.gen_bt.push(0x502584); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502490, 0x502584);
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                let addo = 1;
                { let v = (self.m.r32(eax.wrapping_add(0x7300)).wrapping_add(1)); self.m.w32(eax.wrapping_add(0x7300), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x7300)); fl_b = addo;
                fl_a = self.m.r32(ebp.wrapping_add(0x14)); fl_b = 3;
                if fl_a != fl_b { pc = 0x5025A6; continue; }
                pc = 0x502594;
                continue;
            }
            0x502594 => {
                eax = self.m.r32(ebp.wrapping_add(0x148));
                eax = eax.wrapping_mul(0x3E8);
                self.m.w32(ebx.wrapping_add(0x10C), (eax));
                pc = 0x5025A6;
                continue;
            }
            0x5025A6 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x14)); fl_b = 5;
                esi = ebx;
                if fl_a != fl_b { pc = 0x5025B2; continue; }
                pc = 0x5025AE;
                continue;
            }
            0x5025AE => {
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5025B4;
                continue;
            }
            0x5025B2 => {
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5025B4;
                continue;
            }
            0x5025B4 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5025B9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe0d0(&mut r) { self.gen_bt.push(0x5025B9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502490, 0x5025B9);
                self.m.w32(ebx.wrapping_add(0x34), (2));
                esi = self.m.r32(ebp.wrapping_add(4));
                edi = self.m.r32(ebp.wrapping_add(8));
                self.m.w32(esp.wrapping_add(0x28), (esi));
                pc = 0x5025D0;
                continue;
            }
            0x5025D0 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x528));
                edx = self.m.r32(ebx.wrapping_add(0x34));
                ecx = self.m.r32(ebx.wrapping_add(0xDC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5025ED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb9d0(&mut r) { self.gen_bt.push(0x5025ED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502490, 0x5025ED);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5025F9; continue; }
                pc = 0x5025F1;
                continue;
            }
            0x5025F1 => {
                fl_a = edi; fl_b = 0x100000;
                edi = edi.wrapping_sub(0x100000);
                pc = 0x5025D0;
                continue;
            }
            0x5025F9 => {
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebx.wrapping_add(0xAC)); fl_b = ebp;
                self.m.w32(ebx.wrapping_add(0x84), (esi));
                self.m.w32(ebx.wrapping_add(0x88), (edi));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x502615; continue; }
                pc = 0x50260F;
                continue;
            }
            0x50260F => {
                self.m.w32(ebx.wrapping_add(0xAC), (ebp));
                pc = 0x502615;
                continue;
            }
            0x502615 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = (self.m.r8(ecx.wrapping_add(0x7E40)) as u32);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((2) & 0xFF);
                edx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = 0; fl_b = edx;
                edx = 0u32.wrapping_sub(edx);
                edx = edx & 0x20;
                fl_a = edx; fl_b = 0;
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((8) & 0xFF);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = eax & 0x10;
                fl_a = eax; fl_b = 0;
                edx = edx | eax;
                fl_a = edx; fl_b = 0;
                edx = edx | 0x40080E;
                fl_a = edx; fl_b = 0;
                fl_a = self.m.r32(ebx.wrapping_add(0x124)); fl_b = 5;
                self.m.w32(ebx.wrapping_add(0x34), (edx));
                edx = 0x10000;
                self.m.w32(ebx.wrapping_add(0x6C), (ebp));
                self.m.w32(ebx.wrapping_add(0x70), (0x8000));
                self.m.w32(ebx.wrapping_add(0x5C), (ebp));
                self.m.w32(ebx.wrapping_add(0x4C), (edx));
                self.m.w32(ebx.wrapping_add(0x3C), (1));
                if fl_a != fl_b { pc = 0x5026A7; continue; }
                pc = 0x502667;
                continue;
            }
            0x502667 => {
                { let v = 0xC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                self.m.w32(ebx.wrapping_add(0x58), (edx));
                self.m.w32(ebx.wrapping_add(0x4AC), (ebp));
                self.m.w32(ebx.wrapping_add(0x44), (0x68));
                self.m.w32(ebx.wrapping_add(0x90), (ebp));
                self.m.w32(ebx.wrapping_add(0x94), (0xFFFC0000));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502690);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_502410(&mut r) { self.gen_bt.push(0x502690); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502490, 0x502690);
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                edi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5026A2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x5026A2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502490, 0x5026A2);
                pc = 0x5027C1;
                continue;
            }
            0x5026A7 => {
                eax = self.m.r32(esp.wrapping_add(0x2C));
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                if fl_a == fl_b { pc = 0x50273E; continue; }
                pc = 0x5026B3;
                continue;
            }
            0x5026B3 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x50271A; continue; }
                pc = 0x5026B8;
                continue;
            }
            0x5026B8 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x5027C1; continue; }
                pc = 0x5026C1;
                continue;
            }
            0x5026C1 => {
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x34; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edx;
                ecx = edx;
                edi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5026D0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x5026D0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502490, 0x5026D0);
                fl_a = self.m.r32(ebx.wrapping_add(0x124)); fl_b = 3;
                if fl_a != fl_b { pc = 0x502707; continue; }
                pc = 0x5026D9;
                continue;
            }
            0x5026D9 => {
                ecx = self.m.r32(ebx.wrapping_add(0x254));
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                eax = 0x10624DD3;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (5 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (5 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ecx = edx;
                fl_c = (ecx >> (31 - 1)) & 1;
                ecx = (ecx >> (0x1F & 31));
                fl_a = ecx; fl_b = 0;
                edx = edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0xCCCC);
                self.m.w32(ebx.wrapping_add(0x58), (edx));
                self.m.w32(ebx.wrapping_add(0x44), (0x65));
                pc = 0x5027BB;
                continue;
            }
            0x502707 => {
                self.m.w32(ebx.wrapping_add(0x58), (0xE8F5));
                self.m.w32(ebx.wrapping_add(0x44), (0x65));
                pc = 0x5027BB;
                continue;
            }
            0x50271A => {
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x43; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edx;
                ecx = edx;
                edi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502729);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x502729); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502490, 0x502729);
                self.m.w32(ebx.wrapping_add(0x58), (ebp));
                self.m.w32(ebx.wrapping_add(0x108), (ebp));
                self.m.w32(ebx.wrapping_add(0x44), (0x64));
                pc = 0x5027C1;
                continue;
            }
            0x50273E => {
                eax = edi;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0x5E0));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50277A; continue; }
                pc = 0x50274B;
                continue;
            }
            0x50274B => {
                pc = 0x502754;
                continue;
            }
            0x502750 => {
                esi = self.m.r32(esp.wrapping_add(0x28));
                pc = 0x502754;
                continue;
            }
            0x502754 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50275C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x50275C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502490, 0x50275C);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x502776; continue; }
                pc = 0x502760;
                continue;
            }
            0x502760 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                let addo = 0x10000;
                edi = edi.wrapping_add(0x10000);
                fl_a = edi; fl_b = addo;
                edx = edi;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0x5E0));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x502750; continue; }
                pc = 0x502776;
                continue;
            }
            0x502776 => {
                esi = self.m.r32(esp.wrapping_add(0x28));
                pc = 0x50277A;
                continue;
            }
            0x50277A => {
                { let v = 0x1999; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x258; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50279B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547c30(&mut r) { self.gen_bt.push(0x50279B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502490, 0x50279B);
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                { let v = 0x73; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                edi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5027AD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x5027AD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502490, 0x5027AD);
                self.m.w32(ebx.wrapping_add(0x58), (0x10000));
                self.m.w32(ebx.wrapping_add(0x44), (0x68));
                pc = 0x5027BB;
                continue;
            }
            0x5027BB => {
                self.m.w32(ebx.wrapping_add(0x4AC), (ebp));
                pc = 0x5027C1;
                continue;
            }
            0x5027C1 => {
                edx = self.m.r32(ebx.wrapping_add(0x88));
                ecx = self.m.r32(ebx.wrapping_add(0x84));
                { let v = 0xC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5027D5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547d10(&mut r) { self.gen_bt.push(0x5027D5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502490, 0x5027D5);
                fl_a = self.m.r32(ebx.wrapping_add(0x264)); fl_b = ebp;
                self.m.w32(ebx.wrapping_add(0x4A8), (0xFFFFFFFF));
                if fl_a == fl_b { pc = 0x50283E; continue; }
                pc = 0x5027E7;
                continue;
            }
            0x5027E7 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x51C)); fl_b = ebp;
                if fl_a == fl_b { pc = 0x50283E; continue; }
                pc = 0x5027F2;
                continue;
            }
            0x5027F2 => {
                ecx = self.m.r32(eax.wrapping_add(0x51C));
                edx = self.m.r32(ecx);
                self.m.w32(ebx.wrapping_add(0x4A8), (edx));
                eax = self.m.r32(eax.wrapping_add(0x51C));
                let addo = 1;
                { let v = (self.m.r32(eax).wrapping_add(1)); self.m.w32(eax, v); }
                fl_a = self.m.r32(eax); fl_b = addo;
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x51C));
                esi = eax.wrapping_add(4);
                eax = self.m.r32(esi.wrapping_add(4));
                fl_a = eax; fl_b = ebp;
                if fl_a != fl_b { pc = 0x502820; continue; }
                pc = 0x50281C;
                continue;
            }
            0x50281C => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x502828;
                continue;
            }
            0x502820 => {
                ecx = self.m.r32(esi.wrapping_add(8));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_c = (((ecx as i32) >> (2 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (2 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                pc = 0x502828;
                continue;
            }
            0x502828 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x4A8)); fl_b = ecx;
                if fl_a < fl_b { pc = 0x50283E; continue; }
                pc = 0x502830;
                continue;
            }
            0x502830 => {
                ecx = esp.wrapping_add(0x28);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x2C), (ebp));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50283E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5041d0(&mut r) { self.gen_bt.push(0x50283E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502490, 0x50283E);
                pc = 0x50283E;
                continue;
            }
            0x50283E => {
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502845);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_502880(&mut r) { self.gen_bt.push(0x502845); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502490, 0x502845);
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebx;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x502860 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_502860(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x502860, 0);
        let mut pc = 0x502860u32;
        loop {
            match pc {
            0x502860 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502868);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_502be0(&mut r) { self.gen_bt.push(0x502868); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502860, 0x502868);
                fl_a = (((self.m.r8(esp.wrapping_add(8)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x502878; continue; }
                pc = 0x50286F;
                continue;
            }
            0x50286F => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502875);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x502875); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502860, 0x502875);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x502878;
                continue;
            }
            0x502878 => {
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

    /// WA 0x502880 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_502880(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x502880, 0);
        let mut pc = 0x502880u32;
        loop {
            match pc {
            0x502880 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60A758; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(esi.wrapping_add(0x4AC), (0));
                fl_a = self.m.r32(eax.wrapping_add(0x7EF8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5029C7; continue; }
                pc = 0x5028B3;
                continue;
            }
            0x5028B3 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x158; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5028BE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5028BE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502880, 0x5028BE);
                { let v = 0x138; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5028CD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5028CD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502880, 0x5028CD);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(8), (edi));
                fl_a = edi & edi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (0));
                if fl_a == 0 { pc = 0x502902; continue; }
                pc = 0x5028E0;
                continue;
            }
            0x5028E0 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0xF380)); fl_b = edx;
                ecx = self.m.r32(eax.wrapping_add(4));
                edx = (edx & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502900);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4faf00(&mut r) { self.gen_bt.push(0x502900); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502880, 0x502900);
                pc = 0x502904;
                continue;
            }
            0x502902 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x502904;
                continue;
            }
            0x502904 => {
                self.m.w32(esp.wrapping_add(0x14), (0xFFFFFFFF));
                { let v = 0x158; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x4B0), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50291C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x50291C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502880, 0x50291C);
                { let v = 0x138; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50292B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x50292B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502880, 0x50292B);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(8), (edi));
                fl_a = edi & edi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (1));
                if fl_a == 0 { pc = 0x502960; continue; }
                pc = 0x50293E;
                continue;
            }
            0x50293E => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0xF380)); fl_b = edx;
                ecx = self.m.r32(eax.wrapping_add(4));
                edx = (edx & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50295E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4faf00(&mut r) { self.gen_bt.push(0x50295E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502880, 0x50295E);
                pc = 0x502962;
                continue;
            }
            0x502960 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x502962;
                continue;
            }
            0x502962 => {
                self.m.w32(esp.wrapping_add(0x14), (0xFFFFFFFF));
                { let v = 0x158; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x4B4), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50297A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x50297A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502880, 0x50297A);
                { let v = 0x138; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502989);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x502989); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502880, 0x502989);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(8), (edi));
                fl_a = edi & edi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (2));
                if fl_a == 0 { pc = 0x5029BE; continue; }
                pc = 0x50299C;
                continue;
            }
            0x50299C => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0xF380)); fl_b = edx;
                ecx = self.m.r32(eax.wrapping_add(4));
                edx = (edx & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5029BC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4faf00(&mut r) { self.gen_bt.push(0x5029BC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502880, 0x5029BC);
                pc = 0x5029C0;
                continue;
            }
            0x5029BE => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5029C0;
                continue;
            }
            0x5029C0 => {
                self.m.w32(esi.wrapping_add(0x4B8), (eax));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5029C7;
                continue;
            }
            0x5029C7 => {
                fl_a = self.m.r32(esi.wrapping_add(0x260)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5029FA; continue; }
                pc = 0x5029D0;
                continue;
            }
            0x5029D0 => {
                fl_a = self.m.r32(esi.wrapping_add(0x124)); fl_b = 3;
                esi = self.m.r32(esi.wrapping_add(0x2C));
                if fl_a != fl_b { pc = 0x5029F3; continue; }
                pc = 0x5029DC;
                continue;
            }
            0x5029DC => {
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0x77E0)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0x77E0), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x77E0)); fl_b = addo;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp.wrapping_add(4));
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5029F3 => {
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0x77DC)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0x77DC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x77DC)); fl_b = addo;
                pc = 0x5029FA;
                continue;
            }
            0x5029FA => {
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

    /// WA 0x502a10 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_502a10(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x502A10, 0);
        let mut pc = 0x502A10u32;
        loop {
            match pc {
            0x502A10 => {
                eax = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B728; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x14));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502A36);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff080(&mut r) { self.gen_bt.push(0x502A36); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502A10, 0x502A36);
                self.m.w32(esp.wrapping_add(0xC), (0));
                self.m.w32(edi, (0x664298));
                ecx = self.m.r32(esi.wrapping_add(0xC));
                eax = self.m.r32(esi);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                ecx = ecx & 0xFFFFFFFC;
                fl_a = ecx; fl_b = 0;
                self.m.w32(esi.wrapping_add(0xC), (ecx));
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                ecx = self.m.r32(eax);
                self.m.w32(edi.wrapping_add(0xFC), (ecx));
                edx = self.m.r32(eax.wrapping_add(4));
                self.m.w32(edi.wrapping_add(0x100), (edx));
                ecx = self.m.r32(eax.wrapping_add(8));
                self.m.w32(edi.wrapping_add(0x104), (ecx));
                edx = self.m.r32(eax.wrapping_add(0xC));
                self.m.w32(edi.wrapping_add(0x108), (edx));
                eax = self.m.r32(eax.wrapping_add(0x10));
                self.m.w32(edi.wrapping_add(0x10C), (eax));
                eax = self.m.r32(esi.wrapping_add(0xC));
                ecx = self.m.r32(esi);
                let addo = 0x17;
                eax = eax.wrapping_add(0x17);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                { let v = 0x154; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi.wrapping_add(0x110);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0xC), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502AA2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x502AA2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502A10, 0x502AA2);
                let addo = 0x154;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(0x154)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = self.m.r32(esi.wrapping_add(0xC));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x50;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x502AE7; continue; }
                pc = 0x502ABE;
                continue;
            }
            0x502ABE => {
                ecx = self.m.r32(esi);
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                { let v = 0x240; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi.wrapping_add(0x264);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0xC), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502ADD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x502ADD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502A10, 0x502ADD);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                let addo = 0x240;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(0x240)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                pc = 0x502AE7;
                continue;
            }
            0x502AE7 => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x29;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x502B12; continue; }
                pc = 0x502AF6;
                continue;
            }
            0x502AF6 => {
                eax = self.m.r32(esi.wrapping_add(0xC));
                edx = self.m.r32(esi);
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0xC), (eax));
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                eax = self.m.r32(edx);
                self.m.w32(edi.wrapping_add(0x4A4), (eax));
                let addo = 4;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(4)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                pc = 0x502B12;
                continue;
            }
            0x502B12 => {
                ecx = edi;
                self.m.w32(edi.wrapping_add(0x4A8), (0xFFFFFFFF));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502B23);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_502880(&mut r) { self.gen_bt.push(0x502B23); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502A10, 0x502B23);
                eax = self.m.r32(edi.wrapping_add(0x2C));
                let addo = 1;
                { let v = (self.m.r32(eax.wrapping_add(0x7300)).wrapping_add(1)); self.m.w32(eax.wrapping_add(0x7300), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x7300)); fl_b = addo;
                ecx = self.m.r32(esp.wrapping_add(4));
                eax = edi;
                edi = self.m.r32(esp);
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

    /// WA 0x502b50 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_502b50(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x502B50, 0);
        let mut pc = 0x502B50u32;
        loop {
            match pc {
            0x502B50 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0xC));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502B5F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff1c0(&mut r) { self.gen_bt.push(0x502B5F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502B50, 0x502B5F);
                eax = self.m.r32(esi);
                ecx = self.m.r32(esi.wrapping_add(0xC));
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)), (0xF) as u8);
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0xC));
                edx = ebx.wrapping_add(0xFC);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x14;
                self.m.w32(esi.wrapping_add(8), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502B83);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x502B83); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502B50, 0x502B83);
                eax = ebx.wrapping_add(0x110);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x154;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502B94);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x502B94); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502B50, 0x502B94);
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x50;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x502BB4; continue; }
                pc = 0x502BA3;
                continue;
            }
            0x502BA3 => {
                eax = ebx.wrapping_add(0x264);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x240;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502BB4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x502BB4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502B50, 0x502BB4);
                pc = 0x502BB4;
                continue;
            }
            0x502BB4 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x29;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x502BD4; continue; }
                pc = 0x502BC3;
                continue;
            }
            0x502BC3 => {
                let addo = 0x4A4;
                ebx = ebx.wrapping_add(0x4A4);
                fl_a = ebx; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 4;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502BD4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x502BD4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502B50, 0x502BD4);
                pc = 0x502BD4;
                continue;
            }
            0x502BD4 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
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

    /// WA 0x502be0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_502be0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x502BE0, 0);
        let mut pc = 0x502BE0u32;
        loop {
            match pc {
            0x502BE0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60AC98; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(8), (esi));
                self.m.w32(esi, (0x664298));
                self.m.w32(esp.wrapping_add(0x14), (0));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x7EF8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x502CB5; continue; }
                pc = 0x502C1C;
                continue;
            }
            0x502C1C => {
                edi = self.m.r32(esi.wrapping_add(0x4B0));
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x502C4F; continue; }
                pc = 0x502C26;
                continue;
            }
            0x502C26 => {
                ecx = self.m.r32(edi.wrapping_add(0xC));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x502C36; continue; }
                pc = 0x502C2D;
                continue;
            }
            0x502C2D => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502C36);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x502C36); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502BE0, 0x502C36);
                pc = 0x502C36;
                continue;
            }
            0x502C36 => {
                ecx = self.m.r32(edi.wrapping_add(0x10));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x502C46; continue; }
                pc = 0x502C3D;
                continue;
            }
            0x502C3D => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502C46);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x502C46); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502BE0, 0x502C46);
                pc = 0x502C46;
                continue;
            }
            0x502C46 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502C4C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x502C4C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502BE0, 0x502C4C);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x502C4F;
                continue;
            }
            0x502C4F => {
                edi = self.m.r32(esi.wrapping_add(0x4B8));
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x502C82; continue; }
                pc = 0x502C59;
                continue;
            }
            0x502C59 => {
                ecx = self.m.r32(edi.wrapping_add(0xC));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x502C69; continue; }
                pc = 0x502C60;
                continue;
            }
            0x502C60 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502C69);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x502C69); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502BE0, 0x502C69);
                pc = 0x502C69;
                continue;
            }
            0x502C69 => {
                ecx = self.m.r32(edi.wrapping_add(0x10));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x502C79; continue; }
                pc = 0x502C70;
                continue;
            }
            0x502C70 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502C79);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x502C79); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502BE0, 0x502C79);
                pc = 0x502C79;
                continue;
            }
            0x502C79 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502C7F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x502C7F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502BE0, 0x502C7F);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x502C82;
                continue;
            }
            0x502C82 => {
                edi = self.m.r32(esi.wrapping_add(0x4B4));
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x502CB5; continue; }
                pc = 0x502C8C;
                continue;
            }
            0x502C8C => {
                ecx = self.m.r32(edi.wrapping_add(0xC));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x502C9C; continue; }
                pc = 0x502C93;
                continue;
            }
            0x502C93 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502C9C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x502C9C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502BE0, 0x502C9C);
                pc = 0x502C9C;
                continue;
            }
            0x502C9C => {
                ecx = self.m.r32(edi.wrapping_add(0x10));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x502CAC; continue; }
                pc = 0x502CA3;
                continue;
            }
            0x502CA3 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502CAC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x502CAC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502BE0, 0x502CAC);
                pc = 0x502CAC;
                continue;
            }
            0x502CAC => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502CB2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x502CB2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502BE0, 0x502CB2);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x502CB5;
                continue;
            }
            0x502CB5 => {
                edi = edi | 0xFFFFFFFF;
                fl_a = edi; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x260)); fl_b = 0;
                if fl_a == fl_b { pc = 0x502CDB; continue; }
                pc = 0x502CC1;
                continue;
            }
            0x502CC1 => {
                fl_a = self.m.r32(esi.wrapping_add(0x124)); fl_b = 3;
                eax = self.m.r32(esi.wrapping_add(0x2C));
                if fl_a != fl_b { pc = 0x502CD5; continue; }
                pc = 0x502CCD;
                continue;
            }
            0x502CCD => {
                let addo = edi;
                { let v = (self.m.r32(eax.wrapping_add(0x77E0)).wrapping_add(edi)); self.m.w32(eax.wrapping_add(0x77E0), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x77E0)); fl_b = addo;
                pc = 0x502CDB;
                continue;
            }
            0x502CD5 => {
                let addo = edi;
                { let v = (self.m.r32(eax.wrapping_add(0x77DC)).wrapping_add(edi)); self.m.w32(eax.wrapping_add(0x77DC), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x77DC)); fl_b = addo;
                pc = 0x502CDB;
                continue;
            }
            0x502CDB => {
                ecx = self.m.r32(esi.wrapping_add(0x100));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x600;
                eax = eax.wrapping_add(0x600);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502CEF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541860(&mut r) { self.gen_bt.push(0x502CEF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502BE0, 0x502CEF);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                let addo = edi;
                { let v = (self.m.r32(eax.wrapping_add(0x7300)).wrapping_add(edi)); self.m.w32(eax.wrapping_add(0x7300), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x7300)); fl_b = addo;
                ecx = esi;
                self.m.w32(esp.wrapping_add(0x14), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502D03);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fef30(&mut r) { self.gen_bt.push(0x502D03); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502BE0, 0x502D03);
                ecx = self.m.r32(esp.wrapping_add(0xC));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x502d20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_502d20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x502D20, 0);
        let mut pc = 0x502D20u32;
        loop {
            match pc {
            0x502D20 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                eax = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x45E0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x502D61; continue; }
                pc = 0x502D2F;
                continue;
            }
            0x502D2F => {
                eax = self.m.r32(edi.wrapping_add(0x94));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = eax;
                eax = self.m.r32(edi.wrapping_add(0x90));
                ecx = ecx ^ edx;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                eax = 0x66666667;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (1 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (1 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ecx = edx;
                fl_c = (ecx >> (31 - 1)) & 1;
                ecx = (ecx >> (0x1F & 31));
                fl_a = ecx; fl_b = 0;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502D61);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff020(&mut r) { self.gen_bt.push(0x502D61); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502D20, 0x502D61);
                pc = 0x502D61;
                continue;
            }
            0x502D61 => {
                edx = self.m.r32(esp.wrapping_add(0xC));
                eax = self.m.r32(esp.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502D72);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ffed0(&mut r) { self.gen_bt.push(0x502D72); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502D20, 0x502D72);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x502d80 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_502d80(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x502D80, 0);
        let mut pc = 0x502D80u32;
        loop {
            match pc {
            0x502D80 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = 0x60B748; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x10));
                fl_a = esp; fl_b = 0x2C;
                esp = esp.wrapping_sub(0x2C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                esi = self.m.r32(edx.wrapping_add(0xD778));
                ebp = self.m.r32(edi.wrapping_add(0x84));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502DBA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565a10(&mut r) { self.gen_bt.push(0x502DBA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502D80, 0x502DBA);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x502E25; continue; }
                pc = 0x502DC0;
                continue;
            }
            0x502DC0 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x45D4)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x502DD1; continue; }
                pc = 0x502DC8;
                continue;
            }
            0x502DC8 => {
                fl_a = (((self.m.r8(edx.wrapping_add(0xD9A5)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x502E25; continue; }
                pc = 0x502DD1;
                continue;
            }
            0x502DD1 => {
                eax = self.m.r32(esp.wrapping_add(0x4C));
                let addo = 0xFFFFFFFC;
                eax = eax.wrapping_add(0xFFFFFFFC);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x32;
                if fl_a > fl_b { pc = 0x502F65; continue; }
                pc = 0x502DE1;
                continue;
            }
            0x502DE1 => {
                eax = (self.m.r8(eax.wrapping_add(0x502F98)) as u32);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x502F7C));
                continue;
            }
            0x502DEF => {
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x31; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x502F59;
                continue;
            }
            0x502DF8 => {
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x33; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x502F59;
                continue;
            }
            0x502E01 => {
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x68; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x502F59;
                continue;
            }
            0x502E0A => {
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x3D; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x502F59;
                continue;
            }
            0x502E13 => {
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x41; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x502F59;
                continue;
            }
            0x502E1C => {
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x66; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x502F59;
                continue;
            }
            0x502E25 => {
                eax = self.m.r32(ecx.wrapping_add(0x72A4));
                let addo = 7;
                eax = eax.wrapping_add(7);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x2BC;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x502E70; continue; }
                pc = 0x502E35;
                continue;
            }
            0x502E35 => {
                fl_a = esi; fl_b = 0x3C;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x502F65; continue; }
                pc = 0x502E3E;
                continue;
            }
            0x502E3E => {
                { let v = 0x70F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ecx.wrapping_add(0x4624), (6));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502E52);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x502E52); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502D80, 0x502E52);
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                self.m.w32(ecx.wrapping_add(0x7EF4), (eax));
                ecx = self.m.r32(esp.wrapping_add(0x3C));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x38;
                esp = esp.wrapping_add(0x38);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x502E70 => {
                eax = self.m.r32(edi.wrapping_add(0x88));
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                eax = self.m.r32(ecx.wrapping_add(0x5CC));
                let addo = self.m.r32(ecx.wrapping_add(0x45EC));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(0x45EC)));
                fl_a = eax; fl_b = addo;
                edx = esp.wrapping_add(0x4C);
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x45EC), (eax));
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (eax >> (8 - 1)) & 1;
                eax = (eax >> (8 & 31));
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x3934;
                ecx = ecx.wrapping_add(0x3934);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                self.m.w32(esp.wrapping_add(0x1C), (ebx));
                self.m.w32(esp.wrapping_add(0x20), (ebp));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502EBA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541cc0(&mut r) { self.gen_bt.push(0x502EBA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502D80, 0x502EBA);
                eax = self.m.r32(esp.wrapping_add(0x4C));
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                eax = eax & 0xFFFD0000;
                fl_a = eax; fl_b = 0;
                let addo = 0x18000;
                eax = eax.wrapping_add(0x18000);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x20), (eax));
                eax = self.m.r32(ecx.wrapping_add(0x77C0));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x28), (eax));
                eax = self.m.r32(ecx.wrapping_add(0x77C4));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = 0x40C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x28), (0xFFF80000));
                self.m.w32(esp.wrapping_add(0x30), (eax));
                self.m.w32(esp.wrapping_add(0x34), (ebx));
                self.m.w32(esp.wrapping_add(0x38), (ebx));
                self.m.w32(esp.wrapping_add(0x3C), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502F15);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x502F15); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502D80, 0x502F15);
                { let v = 0x3EC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502F23);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x502F23); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502D80, 0x502F23);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x4C), (esi));
                fl_a = esi; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x44), (ebx));
                if fl_a == fl_b { pc = 0x502F4D; continue; }
                pc = 0x502F32;
                continue;
            }
            0x502F32 => {
                edx = self.m.r32(edi.wrapping_add(0x2C));
                eax = self.m.r32(esp.wrapping_add(0x50));
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x74C8;
                edx = edx.wrapping_add(0x74C8);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502F4D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_507d10(&mut r) { self.gen_bt.push(0x502F4D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502D80, 0x502F4D);
                pc = 0x502F4D;
                continue;
            }
            0x502F4D => {
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x48), (0xFFFFFFFF));
                { let v = 0x32; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x502F59;
                continue;
            }
            0x502F59 => {
                eax = 0x10000;
                ecx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502F65);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x502F65); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502D80, 0x502F65);
                pc = 0x502F65;
                continue;
            }
            0x502F65 => {
                ecx = self.m.r32(esp.wrapping_add(0x3C));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x38;
                esp = esp.wrapping_add(0x38);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x502fd0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_502fd0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x502FD0, 0);
        let mut pc = 0x502FD0u32;
        loop {
            match pc {
            0x502FD0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60D36C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x448;
                esp = esp.wrapping_sub(0x448);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x17);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x502FFC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x502FFC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502FD0, 0x502FFC);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x19);
                self.m.w32(esp.wrapping_add(0x14), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50300B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x50300B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502FD0, 0x50300B);
                fl_a = self.m.r32(edi.wrapping_add(0x25C)); fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (eax));
                if fl_a == fl_b { pc = 0x50302E; continue; }
                pc = 0x503018;
                continue;
            }
            0x503018 => {
                fl_a = self.m.r32(edi.wrapping_add(0x124)); fl_b = 3;
                if fl_a == fl_b { pc = 0x50302E; continue; }
                pc = 0x503021;
                continue;
            }
            0x503021 => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                self.m.w32(eax.wrapping_add(0x4624), (4));
                pc = 0x50302E;
                continue;
            }
            0x50302E => {
                fl_a = self.m.r32(edi.wrapping_add(0x124)); fl_b = 3;
                ebx = self.m.r32(edi.wrapping_add(0x84));
                ebp = self.m.r32(edi.wrapping_add(0x88));
                self.m.w32(edi.wrapping_add(0xFC), (1));
                if fl_a != fl_b { pc = 0x5030AD; continue; }
                pc = 0x50304D;
                continue;
            }
            0x50304D => {
                fl_a = self.m.r32(edi.wrapping_add(0x258)); fl_b = 0;
                if fl_a == fl_b { pc = 0x50305F; continue; }
                pc = 0x503056;
                continue;
            }
            0x503056 => {
                fl_a = self.m.r32(edi.wrapping_add(0x10C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5030AD; continue; }
                pc = 0x50305F;
                continue;
            }
            0x50305F => {
                ecx = self.m.r32(edi.wrapping_add(0x11C));
                edx = self.m.r32(edi.wrapping_add(0x120));
                self.m.w32(esp.wrapping_add(0x4C), (ecx));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x50), (edx));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x14);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50307E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x50307E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502FD0, 0x50307E);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x503098; continue; }
                pc = 0x503082;
                continue;
            }
            0x503082 => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp.wrapping_add(0x4C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x5F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x503098);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x503098); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502FD0, 0x503098);
                pc = 0x503098;
                continue;
            }
            0x503098 => {
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                { let v = 0x73; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5030A8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x5030A8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502FD0, 0x5030A8);
                pc = 0x5032C9;
                continue;
            }
            0x5030AD => {
                eax = self.m.r32(edi.wrapping_add(0x4A4));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x32; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x64; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_add(0x100000);
                eax = ebx;
                esi = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5030C9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_548080(&mut r) { self.gen_bt.push(0x5030C9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502FD0, 0x5030C9);
                ecx = self.m.r32(edi.wrapping_add(0x4A4));
                self.m.w32(esp.wrapping_add(0x1C), (ebx));
                self.m.w32(esp.wrapping_add(0x20), (ebp));
                ebp = 0;
                fl_a = 0; fl_b = 0;
                ebx = 0xFFF80000;
                { let v = 0xD8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x30), (ebp));
                self.m.w32(esp.wrapping_add(0x34), (4));
                self.m.w32(esp.wrapping_add(0x38), (1));
                self.m.w32(esp.wrapping_add(0x3C), (0xBB8));
                self.m.w32(esp.wrapping_add(0x40), (0x64));
                self.m.w32(esp.wrapping_add(0x44), (5));
                self.m.w32(esp.wrapping_add(0x48), (ebp));
                self.m.w32(esp.wrapping_add(0x4C), (ecx));
                self.m.w32(esp.wrapping_add(0x28), (ebx));
                self.m.w32(esp.wrapping_add(0x2C), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x503124);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x503124); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502FD0, 0x503124);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0xB8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x503135);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x503135); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502FD0, 0x503135);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (esi));
                fl_a = esi; fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x460), (ebp));
                if fl_a == fl_b { pc = 0x503158; continue; }
                pc = 0x503147;
                continue;
            }
            0x503147 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x20);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x503158);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54f4c0(&mut r) { self.gen_bt.push(0x503158); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502FD0, 0x503158);
                pc = 0x503158;
                continue;
            }
            0x503158 => {
                self.m.w32(esp.wrapping_add(0x460), (0xFFFFFFFF));
                ebp = 0x80000;
                { let v = 0xD8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x28), (ebp));
                self.m.w32(esp.wrapping_add(0x2C), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50317A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x50317A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502FD0, 0x50317A);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0xB8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50318C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x50318C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502FD0, 0x50318C);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x460), (1));
                if fl_a == 0 { pc = 0x5031B4; continue; }
                pc = 0x5031A2;
                continue;
            }
            0x5031A2 => {
                edx = self.m.r32(esp.wrapping_add(0x10));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x20);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5031B4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54f4c0(&mut r) { self.gen_bt.push(0x5031B4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502FD0, 0x5031B4);
                pc = 0x5031B4;
                continue;
            }
            0x5031B4 => {
                self.m.w32(esp.wrapping_add(0x460), (0xFFFFFFFF));
                { let v = 0xD8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x28), (ebx));
                self.m.w32(esp.wrapping_add(0x2C), (ebp));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5031D1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5031D1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502FD0, 0x5031D1);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0xB8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5031E3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5031E3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502FD0, 0x5031E3);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x460), (2));
                if fl_a == 0 { pc = 0x50320B; continue; }
                pc = 0x5031F9;
                continue;
            }
            0x5031F9 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50320B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54f4c0(&mut r) { self.gen_bt.push(0x50320B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502FD0, 0x50320B);
                pc = 0x50320B;
                continue;
            }
            0x50320B => {
                ebx = ebx | 0xFFFFFFFF;
                fl_a = ebx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x460), (ebx));
                { let v = 0xD8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x28), (ebp));
                self.m.w32(esp.wrapping_add(0x2C), (ebp));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x503227);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x503227); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502FD0, 0x503227);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0xB8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x503239);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x503239); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502FD0, 0x503239);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x460), (3));
                if fl_a == 0 { pc = 0x503261; continue; }
                pc = 0x50324F;
                continue;
            }
            0x50324F => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x20);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x503261);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54f4c0(&mut r) { self.gen_bt.push(0x503261); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502FD0, 0x503261);
                pc = 0x503261;
                continue;
            }
            0x503261 => {
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                { let v = 0x3B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                self.m.w32(esp.wrapping_add(0x468), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x503278);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x503278); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502FD0, 0x503278);
                edx = self.m.r32(edi);
                eax = self.m.r32(edx.wrapping_add(0x4C));
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x503281);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x503281); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502FD0, 0x503281);
                fl_a = self.m.r32(edi.wrapping_add(0x124)); fl_b = 1;
                ebp = self.m.r32(esp.wrapping_add(0x18));
                if fl_a != fl_b { pc = 0x50329D; continue; }
                pc = 0x50328E;
                continue;
            }
            0x50328E => {
                ecx = self.m.r32(edi.wrapping_add(0x12C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50329D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_502d80(&mut r) { self.gen_bt.push(0x50329D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502FD0, 0x50329D);
                pc = 0x50329D;
                continue;
            }
            0x50329D => {
                fl_a = self.m.r32(edi.wrapping_add(0x124)); fl_b = 5;
                if fl_a != fl_b { pc = 0x5032C9; continue; }
                pc = 0x5032A6;
                continue;
            }
            0x5032A6 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                ebx = edi.wrapping_add(0x130);
                pc = 0x5032B0;
                continue;
            }
            0x5032B0 => {
                fl_a = self.m.r32(ebx); fl_b = 0;
                if fl_a == fl_b { pc = 0x5032BE; continue; }
                pc = 0x5032B5;
                continue;
            }
            0x5032B5 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5032BE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_502d80(&mut r) { self.gen_bt.push(0x5032BE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x502FD0, 0x5032BE);
                pc = 0x5032BE;
                continue;
            }
            0x5032BE => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 4;
                ebx = ebx.wrapping_add(4);
                fl_a = ebx; fl_b = addo;
                fl_a = esi; fl_b = 0x47;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5032B0; continue; }
                pc = 0x5032C9;
                continue;
            }
            0x5032C9 => {
                ecx = self.m.r32(esp.wrapping_add(0x458));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x454;
                esp = esp.wrapping_add(0x454);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5032f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5032f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5032F0, 0);
        let mut pc = 0x5032F0u32;
        loop {
            match pc {
            0x5032F0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(8));
                fl_a = esi; fl_b = 0x64;
                if fl_a != fl_b { pc = 0x50330C; continue; }
                pc = 0x5032FA;
                continue;
            }
            0x5032FA => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ecx.wrapping_add(0x58), (eax));
                self.m.w32(ecx.wrapping_add(0x108), (eax));
                pc = 0x503305;
                continue;
            }
            0x503305 => {
                self.m.w32(ecx.wrapping_add(0x44), (esi));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x50330C => {
                fl_a = esi; fl_b = 0x65;
                if fl_a != fl_b { pc = 0x503365; continue; }
                pc = 0x503311;
                continue;
            }
            0x503311 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x124)); fl_b = 3;
                if fl_a != fl_b { pc = 0x50334D; continue; }
                pc = 0x50331A;
                continue;
            }
            0x50331A => {
                edx = self.m.r32(ecx.wrapping_add(0x254));
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                eax = 0x10624DD3;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (5 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (5 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                edx = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0xCCCC);
                self.m.w32(ecx.wrapping_add(0x44), (esi));
                self.m.w32(ecx.wrapping_add(0x58), (edx));
                self.m.w32(ecx.wrapping_add(0x4AC), (0));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x50334D => {
                self.m.w32(ecx.wrapping_add(0x44), (esi));
                self.m.w32(ecx.wrapping_add(0x58), (0xE8F5));
                self.m.w32(ecx.wrapping_add(0x4AC), (0));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x503365 => {
                fl_a = esi; fl_b = 0x64;
                self.m.w32(ecx.wrapping_add(0x58), (0x10000));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x503305; continue; }
                pc = 0x503371;
                continue;
            }
            0x503371 => {
                fl_a = esi; fl_b = 0x68;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x503305; continue; }
                pc = 0x503376;
                continue;
            }
            0x503376 => {
                self.m.w32(ecx.wrapping_add(0x44), (esi));
                self.m.w32(ecx.wrapping_add(0x4AC), (0));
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

    /// WA 0x503390 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_503390(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x503390, 0);
        let mut pc = 0x503390u32;
        loop {
            match pc {
            0x503390 => {
                edx = self.m.r32(eax.wrapping_add(0x124));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = edx.wrapping_sub(1);
                fl_a = edi; fl_b = 4;
                self.m.w32(esi, (0));
                if fl_a > fl_b { pc = 0x503430; continue; }
                pc = 0x5033AE;
                continue;
            }
            0x5033AE => {
                pc = self.m.r32(edi.wrapping_mul(4).wrapping_add(0x5034E4));
                continue;
            }
            0x5033B5 => {
                ecx = self.m.r32(eax.wrapping_add(0x25C));
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                ecx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                ecx = ecx & 7;
                fl_a = ecx; fl_b = 0;
                let addo = 0x60;
                ecx = ecx.wrapping_add(0x60);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esi, (ecx));
                pc = 0x503430;
                continue;
            }
            0x5033C9 => {
                ecx = self.m.r32(eax.wrapping_add(0x25C));
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                ecx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                ecx = ecx & 7;
                fl_a = ecx; fl_b = 0;
                let addo = 0x61;
                ecx = ecx.wrapping_add(0x61);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esi, (ecx));
                pc = 0x503430;
                continue;
            }
            0x5033DD => {
                ecx = self.m.r32(eax.wrapping_add(0x25C));
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                ecx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                ecx = ecx & 7;
                fl_a = ecx; fl_b = 0;
                let addo = 0x62;
                ecx = ecx.wrapping_add(0x62);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esi, (ecx));
                pc = 0x503430;
                continue;
            }
            0x5033F1 => {
                self.m.w32(esi, (0x66));
                pc = 0x503430;
                continue;
            }
            0x5033F9 => {
                ecx = self.m.r32(eax.wrapping_add(0x250));
                fl_a = ecx; fl_b = 0;
                ecx = ecx.wrapping_sub(0);
                if fl_a == fl_b { pc = 0x503419; continue; }
                pc = 0x503404;
                continue;
            }
            0x503404 => {
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x503430; continue; }
                pc = 0x503409;
                continue;
            }
            0x503409 => {
                fl_a = self.m.r32(eax.wrapping_add(0x25C)); fl_b = ecx;
                ecx = (ecx & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                let addo = 0x5E;
                ecx = ecx.wrapping_add(0x5E);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esi, (ecx));
                pc = 0x503430;
                continue;
            }
            0x503419 => {
                fl_a = self.m.r32(eax.wrapping_add(0x25C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x50342A; continue; }
                pc = 0x503422;
                continue;
            }
            0x503422 => {
                self.m.w32(esi, (0x5D));
                pc = 0x503430;
                continue;
            }
            0x50342A => {
                self.m.w32(esi, (0x5C));
                pc = 0x503430;
                continue;
            }
            0x503430 => {
                ecx = self.m.r32(eax.wrapping_add(0x4AC));
                self.m.w32(ebp, (ecx));
                ecx = self.m.r32(eax.wrapping_add(0x44));
                fl_a = ecx; fl_b = 0x64;
                ecx = ecx.wrapping_sub(0x64);
                if fl_a == fl_b { pc = 0x5034A2; continue; }
                pc = 0x503441;
                continue;
            }
            0x503441 => {
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x503463; continue; }
                pc = 0x503446;
                continue;
            }
            0x503446 => {
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x5034D7; continue; }
                pc = 0x50344F;
                continue;
            }
            0x50344F => {
                ecx = self.m.r32(esi);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x503456);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565d60(&mut r) { self.gen_bt.push(0x503456); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x503390, 0x503456);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w16(ebp.wrapping_add(2), (0) as u16);
                self.m.w32(esi, (eax));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x503463 => {
                fl_a = edi; fl_b = 3;
                if fl_a > fl_b { pc = 0x5034D7; continue; }
                pc = 0x503468;
                continue;
            }
            0x503468 => {
                pc = self.m.r32(edi.wrapping_mul(4).wrapping_add(0x5034F8));
                continue;
            }
            0x50346F => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w16(ebp.wrapping_add(2), (0) as u16);
                self.m.w32(esi, (0x63));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x503480 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w16(ebp.wrapping_add(2), (0) as u16);
                self.m.w32(esi, (0x64));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x503491 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w16(ebp.wrapping_add(2), (0) as u16);
                self.m.w32(esi, (0x65));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5034A2 => {
                ecx = edx;
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x5034C3; continue; }
                pc = 0x5034A9;
                continue;
            }
            0x5034A9 => {
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x5034BB; continue; }
                pc = 0x5034AE;
                continue;
            }
            0x5034AE => {
                fl_a = ecx; fl_b = 2;
                ecx = ecx.wrapping_sub(2);
                if fl_a != fl_b { pc = 0x5034C9; continue; }
                pc = 0x5034B3;
                continue;
            }
            0x5034B3 => {
                self.m.w32(esi, (0x6D));
                pc = 0x5034C9;
                continue;
            }
            0x5034BB => {
                self.m.w32(esi, (0x6C));
                pc = 0x5034C9;
                continue;
            }
            0x5034C3 => {
                self.m.w32(esi, (0x6B));
                pc = 0x5034C9;
                continue;
            }
            0x5034C9 => {
                edx = 0x10000;
                fl_a = edx; fl_b = self.m.r32(eax.wrapping_add(0x108));
                edx = edx.wrapping_sub(self.m.r32(eax.wrapping_add(0x108)));
                self.m.w32(ebp, (edx));
                pc = 0x5034D7;
                continue;
            }
            0x5034D7 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w16(ebp.wrapping_add(2), (0) as u16);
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

    /// WA 0x503510 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_503510(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x503510, 0);
        let mut pc = 0x503510u32;
        loop {
            match pc {
            0x503510 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x88));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esi.wrapping_add(0x84));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = eax;
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebx & ebx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0xC), (ecx));
                if (fl_a as i32) <= 0 { pc = 0x503561; continue; }
                pc = 0x50352F;
                continue;
            }
            0x50352F => {
                pc = 0x503530;
                continue;
            }
            0x503530 => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(esi.wrapping_add(0x34));
                eax = self.m.r32(edx.wrapping_add(0x528));
                edx = self.m.r32(esi.wrapping_add(0xDC));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x10));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x503553);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb9d0(&mut r) { self.gen_bt.push(0x503553); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x503510, 0x503553);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x503561; continue; }
                pc = 0x503557;
                continue;
            }
            0x503557 => {
                let addo = 0x100000;
                edi = edi.wrapping_add(0x100000);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x503530; continue; }
                pc = 0x503561;
                continue;
            }
            0x503561 => {
                eax = edi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                ebx = self.m.r32(esp);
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

    /// WA 0x503570 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_503570(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x503570, 0);
        let mut pc = 0x503570u32;
        loop {
            match pc {
            0x503570 => {
                fl_a = esp; fl_b = 0x30;
                esp = esp.wrapping_sub(0x30);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x38));
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x77B8));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(ecx.wrapping_add(0x8CF0));
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ecx.wrapping_add(0x8CEC));
                esi = edi;
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                eax = eax.wrapping_add(edi.wrapping_mul(1)).wrapping_sub(0x800000);
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = self.m.r32(ecx.wrapping_add(0x77BC));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                ecx = ebp;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                let addo = 0x800000;
                esi = esi.wrapping_add(0x800000);
                fl_a = esi; fl_b = addo;
                let addo = 0x800000;
                ecx = ecx.wrapping_add(0x800000);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(ebx.wrapping_add(0x260)); fl_b = 0;
                edi = eax.wrapping_add(ebp.wrapping_mul(1)).wrapping_sub(0x800000);
                self.m.w32(esp.wrapping_add(0x1C), (0));
                self.m.w32(esp.wrapping_add(0x18), (edi));
                if fl_a != fl_b { pc = 0x5035F1; continue; }
                pc = 0x5035E1;
                continue;
            }
            0x5035E1 => {
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                fl_a = self.m.r32(edx.wrapping_add(0x814C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5037AA; continue; }
                pc = 0x5035F1;
                continue;
            }
            0x5035F1 => {
                eax = self.m.r32(ebx.wrapping_add(0x84));
                fl_a = eax; fl_b = esi;
                edx = self.m.r32(ebx.wrapping_add(0x88));
                ebp = eax;
                self.m.w32(esp.wrapping_add(0x44), (edx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x503619; continue; }
                pc = 0x503607;
                continue;
            }
            0x503607 => {
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x14));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x503619; continue; }
                pc = 0x50360D;
                continue;
            }
            0x50360D => {
                fl_a = edx; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x503619; continue; }
                pc = 0x503611;
                continue;
            }
            0x503611 => {
                fl_a = edx; fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5037AA; continue; }
                pc = 0x503619;
                continue;
            }
            0x503619 => {
                edi = self.m.r32(ebx.wrapping_add(0x100));
                fl_a = edi & edi; fl_b = 0;
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                if (fl_a as i32) >= 0 { pc = 0x50363C; continue; }
                pc = 0x503626;
                continue;
            }
            0x503626 => {
                edi = self.m.r32(edx.wrapping_add(0x3608));
                fl_a = edi; fl_b = 0x100;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x503643; continue; }
                pc = 0x503634;
                continue;
            }
            0x503634 => {
                edi = self.m.r32(edx.wrapping_add(0x3604));
                pc = 0x503643;
                continue;
            }
            0x50363C => {
                edi = self.m.r32(edx.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0x2600));
                pc = 0x503643;
                continue;
            }
            0x503643 => {
                fl_a = eax; fl_b = esi;
                self.m.w32(esp.wrapping_add(0x10), (edi));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50364D; continue; }
                pc = 0x50364B;
                continue;
            }
            0x50364B => {
                ebp = esi;
                pc = 0x50364D;
                continue;
            }
            0x50364D => {
                esi = self.m.r32(esp.wrapping_add(0x14));
                fl_a = ebp; fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x503657; continue; }
                pc = 0x503655;
                continue;
            }
            0x503655 => {
                ebp = esi;
                pc = 0x503657;
                continue;
            }
            0x503657 => {
                esi = self.m.r32(ebx.wrapping_add(0x88));
                fl_a = esi; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x503665; continue; }
                pc = 0x503661;
                continue;
            }
            0x503661 => {
                self.m.w32(esp.wrapping_add(0x44), (ecx));
                pc = 0x503665;
                continue;
            }
            0x503665 => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                fl_a = self.m.r32(esp.wrapping_add(0x44)); fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x503673; continue; }
                pc = 0x50366F;
                continue;
            }
            0x50366F => {
                self.m.w32(esp.wrapping_add(0x44), (ecx));
                pc = 0x503673;
                continue;
            }
            0x503673 => {
                edi = eax;
                eax = esi;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x44));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x44)));
                fl_a = edi; fl_b = ebp;
                edi = edi.wrapping_sub(ebp);
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = esp.wrapping_add(0x28);
                self.m.w32(esp.wrapping_add(0x28), (edi));
                ecx = self.m.r32(edx.wrapping_add(0x5C4));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x1C), (edi));
                let tgt = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50369A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50369A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x503570, 0x50369A);
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                ecx = eax;
                eax = 0x66666667;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (2 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (2 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = esp.wrapping_add(0x30);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5036BA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565ad0(&mut r) { self.gen_bt.push(0x5036BA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x503570, 0x5036BA);
                esi = self.m.r32(esp.wrapping_add(0x28));
                fl_a = esi & esi; fl_b = 0;
                eax = self.m.r32(esp.wrapping_add(0x2C));
                if fl_a != 0 { pc = 0x5036CA; continue; }
                pc = 0x5036C6;
                continue;
            }
            0x5036C6 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5036E8; continue; }
                pc = 0x5036CA;
                continue;
            }
            0x5036CA => {
                edi = eax;
                fl_a = 0; fl_b = edi;
                edi = 0u32.wrapping_sub(edi);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5036D3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_575730(&mut r) { self.gen_bt.push(0x5036D3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x503570, 0x5036D3);
                esi = self.m.r32(esp.wrapping_add(0x28));
                edi = self.m.r32(esp.wrapping_add(0x18));
                ecx = 0x8000;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = self.m.r32(esp.wrapping_add(0x2C));
                pc = 0x5036EC;
                continue;
            }
            0x5036E8 => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x5036EC;
                continue;
            }
            0x5036EC => {
                edx = self.m.r32(esp.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((eax as u64) >> (32 - 5)) as u32 & 1;
                eax = eax.wrapping_shl(5 & 31);
                fl_a = eax; fl_b = 0;
                ecx = eax;
                eax = self.m.r32(esp.wrapping_add(0x48));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((esi as u64) >> (32 - 5)) as u32 & 1;
                esi = esi.wrapping_shl(5 & 31);
                fl_a = esi; fl_b = 0;
                ecx = ebp;
                fl_a = ecx; fl_b = esi;
                ecx = ecx.wrapping_sub(esi);
                edx = edx.wrapping_mul(4).wrapping_add(0x100);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x28), (edx));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(edx.wrapping_add(0x524));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x503720);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542060(&mut r) { self.gen_bt.push(0x503720); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x503570, 0x503720);
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x7324));
                eax = self.m.r32(eax.wrapping_add(0x7328));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x24);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x2C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebx.wrapping_add(0x4B4));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x48);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x503753);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb070(&mut r) { self.gen_bt.push(0x503753); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x503570, 0x503753);
                edx = self.m.r32(esp.wrapping_add(0x14));
                esi = eax;
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = esp.wrapping_add(0x28);
                self.m.w32(esp.wrapping_add(0x28), (edi));
                self.m.w32(esp.wrapping_add(0x2C), (edx));
                edx = self.m.r32(eax.wrapping_add(0x5C4));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x503771);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x503771); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x503570, 0x503771);
                eax = self.m.r32(esp.wrapping_add(0x20));
                ecx = self.m.r32(esp.wrapping_add(0x24));
                edx = self.m.r32(esp.wrapping_add(0x2C));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x34));
                fl_c = ((edx as u64) >> (32 - 6)) as u32 & 1;
                edx = edx.wrapping_shl(6 & 31);
                fl_a = edx; fl_b = 0;
                eax = edx;
                edx = self.m.r32(esp.wrapping_add(0x50));
                fl_c = ((ecx as u64) >> (32 - 6)) as u32 & 1;
                ecx = ecx.wrapping_shl(6 & 31);
                fl_a = ecx; fl_b = 0;
                fl_a = ebp; fl_b = ecx;
                ebp = ebp.wrapping_sub(ecx);
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(0x524));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                eax = self.m.r32(esp.wrapping_add(0x2C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5037AA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542200(&mut r) { self.gen_bt.push(0x5037AA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x503570, 0x5037AA);
                pc = 0x5037AA;
                continue;
            }
            0x5037AA => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x30;
                esp = esp.wrapping_add(0x30);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5037c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5037c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5037C0, 0);
        let mut pc = 0x5037C0u32;
        loop {
            match pc {
            0x5037C0 => {
                fl_a = esp; fl_b = 0x38;
                esp = esp.wrapping_sub(0x38);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x40));
                eax = self.m.r32(ebx.wrapping_add(0x100));
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(ebx.wrapping_add(0x88));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebx.wrapping_add(0x84));
                self.m.w32(esp.wrapping_add(0x24), (edi));
                self.m.w32(esp.wrapping_add(0x20), (ebp));
                if (fl_a as i32) >= 0 { pc = 0x50380B; continue; }
                pc = 0x5037EC;
                continue;
            }
            0x5037EC => {
                eax = self.m.r32(ecx.wrapping_add(0x3608));
                fl_a = eax; fl_b = 0x100;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5037FF; continue; }
                pc = 0x5037F9;
                continue;
            }
            0x5037F9 => {
                self.m.w32(esp.wrapping_add(0x4C), (eax));
                pc = 0x503816;
                continue;
            }
            0x5037FF => {
                eax = self.m.r32(ecx.wrapping_add(0x3604));
                self.m.w32(esp.wrapping_add(0x4C), (eax));
                pc = 0x503816;
                continue;
            }
            0x50380B => {
                edx = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x2600));
                self.m.w32(esp.wrapping_add(0x4C), (edx));
                pc = 0x503816;
                continue;
            }
            0x503816 => {
                eax = self.m.r32(ecx.wrapping_add(0x45D8));
                edx = self.m.r32(ebx.wrapping_add(0x124));
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                fl_a = edx; fl_b = 1;
                if fl_a == fl_b { pc = 0x503837; continue; }
                pc = 0x50382E;
                continue;
            }
            0x50382E => {
                fl_a = edx; fl_b = 4;
                if fl_a != fl_b { pc = 0x503977; continue; }
                pc = 0x503837;
                continue;
            }
            0x503837 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x7640)); fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x503977; continue; }
                pc = 0x503843;
                continue;
            }
            0x503843 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x7D84)); fl_b = 0;
                if fl_a != fl_b { pc = 0x503869; continue; }
                pc = 0x50384C;
                continue;
            }
            0x50384C => {
                fl_a = self.m.r32(ecx.wrapping_add(0x7648)); fl_b = 0;
                if fl_a == fl_b { pc = 0x503977; continue; }
                pc = 0x503859;
                continue;
            }
            0x503859 => {
                eax = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xDB08)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x503977; continue; }
                pc = 0x503869;
                continue;
            }
            0x503869 => {
                ebp = self.m.r32(ecx.wrapping_add(0x7644));
                fl_a = 0; fl_b = ebp;
                ebp = 0u32.wrapping_sub(ebp);
                ebp = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                ebp = ebp & 0x4000000;
                fl_a = ebp; fl_b = 0;
                fl_a = self.m.r32(ebx.wrapping_add(0x264)); fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (7));
                if fl_a == fl_b { pc = 0x5038AB; continue; }
                pc = 0x50388A;
                continue;
            }
            0x50388A => {
                edi = self.m.r32(ebx.wrapping_add(0x4A8));
                fl_a = edi; fl_b = 0xFFFFFFFF;
                if fl_a == fl_b { pc = 0x5038B5; continue; }
                pc = 0x503895;
                continue;
            }
            0x503895 => {
                ecx = self.m.r32(ecx.wrapping_add(0x51C));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5038B5; continue; }
                pc = 0x50389F;
                continue;
            }
            0x50389F => {
                esi = ecx.wrapping_add(4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5038A7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_507c20(&mut r) { self.gen_bt.push(0x5038A7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5037C0, 0x5038A7);
                ecx = self.m.r32(eax);
                pc = 0x5038B1;
                continue;
            }
            0x5038AB => {
                ecx = self.m.r32(ebx.wrapping_add(0x12C));
                pc = 0x5038B1;
                continue;
            }
            0x5038B1 => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5038BC; continue; }
                pc = 0x5038B5;
                continue;
            }
            0x5038B5 => {
                edi = 0x658104;
                pc = 0x503908;
                continue;
            }
            0x5038BC => {
                esi = self.m.r32(ebx.wrapping_add(0x2C));
                edx = (self.m.r8(esi.wrapping_add(0x7E3F)) as u32);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5038CE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565960(&mut r) { self.gen_bt.push(0x5038CE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5037C0, 0x5038CE);
                ecx = ecx.wrapping_mul(0x1D0);
                edx = self.m.r32(esi.wrapping_add(0x510));
                edi = self.m.r32(edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4));
                eax = (eax & 0xFF);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x503908; continue; }
                pc = 0x5038E5;
                continue;
            }
            0x5038E5 => {
                esi = self.m.r32(esi.wrapping_add(0x77D4));
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (3 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (3 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_a = (((eax & 0xFF) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x503908; continue; }
                pc = 0x503900;
                continue;
            }
            0x503900 => {
                self.m.w32(esp.wrapping_add(0x1C), (6));
                pc = 0x503908;
                continue;
            }
            0x503908 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(eax.wrapping_add(0x7324));
                eax = self.m.r32(eax.wrapping_add(0x7328));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x20);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x2C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebx.wrapping_add(0x4B0));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50393A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb070(&mut r) { self.gen_bt.push(0x50393A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5037C0, 0x50393A);
                ecx = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(esp.wrapping_add(0x18));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x54));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x2C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x34));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ecx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0xD0200);
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(0x524));
                let addo = 0xFFE00000;
                edx = edx.wrapping_add(0xFFE00000);
                fl_a = edx; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50396F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542200(&mut r) { self.gen_bt.push(0x50396F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5037C0, 0x50396F);
                ebp = self.m.r32(esp.wrapping_add(0x20));
                edi = self.m.r32(esp.wrapping_add(0x24));
                pc = 0x503977;
                continue;
            }
            0x503977 => {
                edx = esp.wrapping_add(0x24);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esp.wrapping_add(0x24);
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x503987);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_503390(&mut r) { self.gen_bt.push(0x503987); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5037C0, 0x503987);
                fl_a = self.m.r32(ebx.wrapping_add(0x124)); fl_b = 5;
                eax = self.m.r32(esp.wrapping_add(0x24));
                ecx = self.m.r32(esp.wrapping_add(0x20));
                edx = self.m.r32(esp.wrapping_add(0x4C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x5039B8; continue; }
                pc = 0x50399F;
                continue;
            }
            0x50399F => {
                ecx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0xF0000);
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(edx.wrapping_add(0x524));
                eax = ebp.wrapping_sub(0x40000);
                pc = 0x5039CB;
                continue;
            }
            0x5039B8 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(0x524));
                eax = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0xB0000);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                pc = 0x5039CB;
                continue;
            }
            0x5039CB => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5039D0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542060(&mut r) { self.gen_bt.push(0x5039D0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5037C0, 0x5039D0);
                eax = self.m.r32(ebx.wrapping_add(0x10C));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x503AC6; continue; }
                pc = 0x5039DE;
                continue;
            }
            0x5039DE => {
                fl_a = self.m.r32(ebx.wrapping_add(0xB0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x503AC6; continue; }
                pc = 0x5039EB;
                continue;
            }
            0x5039EB => {
                ecx = eax.wrapping_add(0x3E7);
                eax = 0x10624DD3;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (6 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (6 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = esp.wrapping_add(0x28);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x503A0C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565ad0(&mut r) { self.gen_bt.push(0x503A0C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5037C0, 0x503A0C);
                fl_a = self.m.r32(ebx.wrapping_add(0x10C)); fl_b = 0xBB8;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x503A5F; continue; }
                pc = 0x503A18;
                continue;
            }
            0x503A18 => {
                esi = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(esi.wrapping_add(0x77D4));
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (3 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (3 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_a = (((eax & 0xFF) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x503A3E; continue; }
                pc = 0x503A36;
                continue;
            }
            0x503A36 => {
                eax = self.m.r32(esi.wrapping_add(0x732C));
                pc = 0x503A44;
                continue;
            }
            0x503A3E => {
                eax = self.m.r32(esi.wrapping_add(0x7324));
                pc = 0x503A44;
                continue;
            }
            0x503A44 => {
                esi = self.m.r32(esi.wrapping_add(0x7328));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x20);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x503A81;
                continue;
            }
            0x503A5F => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x7324));
                eax = self.m.r32(eax.wrapping_add(0x7328));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x20);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x503A81;
                continue;
            }
            0x503A81 => {
                ecx = self.m.r32(ebx.wrapping_add(0x4B8));
                eax = esp.wrapping_add(0x40);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x503A92);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb070(&mut r) { self.gen_bt.push(0x503A92); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5037C0, 0x503A92);
                edx = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(esp.wrapping_add(0x18));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x5C));
                let addo = 0xFFE80000;
                edi = edi.wrapping_add(0xFFE80000);
                fl_a = edi; fl_b = addo;
                ecx = eax.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0xB0000);
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax.wrapping_add(0x524));
                edx = ebp.wrapping_sub(0x180000);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x503AC6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542200(&mut r) { self.gen_bt.push(0x503AC6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5037C0, 0x503AC6);
                pc = 0x503AC6;
                continue;
            }
            0x503AC6 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x38;
                esp = esp.wrapping_add(0x38);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x503ad0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_503ad0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x503AD0, 0);
        let mut pc = 0x503AD0u32;
        loop {
            match pc {
            0x503AD0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0x40C;
                esp = esp.wrapping_sub(0x40C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ecx;
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD9CC)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x503B03; continue; }
                pc = 0x503AF0;
                continue;
            }
            0x503AF0 => {
                fl_a = (((self.m.r8(eax.wrapping_add(0xD9B1)) as u32)) & 0xFF); fl_b = ((4) & 0xFF);
                if fl_a == fl_b { pc = 0x503B03; continue; }
                pc = 0x503AF9;
                continue;
            }
            0x503AF9 => {
                self.m.w32(ebx.wrapping_add(0x11C), (1));
                pc = 0x503B03;
                continue;
            }
            0x503B03 => {
                edi = self.m.r32(ebp.wrapping_add(0xC));
                eax = edi.wrapping_sub(2);
                fl_a = eax; fl_b = 0x5A;
                if fl_a > fl_b { pc = 0x503ED1; continue; }
                pc = 0x503B12;
                continue;
            }
            0x503B12 => {
                eax = (self.m.r8(eax.wrapping_add(0x503F10)) as u32);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x503EF0));
                continue;
            }
            0x503B20 => {
                eax = self.m.r32(ebx.wrapping_add(0x44));
                fl_a = eax; fl_b = 0x65;
                if fl_a == fl_b { pc = 0x503B31; continue; }
                pc = 0x503B28;
                continue;
            }
            0x503B28 => {
                fl_a = eax; fl_b = 0x64;
                if fl_a != fl_b { pc = 0x503EE5; continue; }
                pc = 0x503B31;
                continue;
            }
            0x503B31 => {
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 0x68; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                self.m.w32(ebx.wrapping_add(0x70), (0x3333));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x503B43);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x503B43); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x503AD0, 0x503B43);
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
            0x503B4C => {
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 0x67; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x503B57);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x503B57); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x503AD0, 0x503B57);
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
            0x503B60 => {
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(ebp.wrapping_add(0x10));
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x503B74);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff280(&mut r) { self.gen_bt.push(0x503B74); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x503AD0, 0x503B74);
                esi = self.m.r32(ebx.wrapping_add(0x84));
                edi = self.m.r32(ebx.wrapping_add(0x88));
                eax = ebx;
                self.m.w32(esp.wrapping_add(0xC), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x503B8B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb580(&mut r) { self.gen_bt.push(0x503B8B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x503AD0, 0x503B8B);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x503BBB; continue; }
                pc = 0x503B8F;
                continue;
            }
            0x503B8F => {
                ecx = self.m.r32(ebx.wrapping_add(0x100));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x600;
                eax = eax.wrapping_add(0x600);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x503BA3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541790(&mut r) { self.gen_bt.push(0x503BA3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x503AD0, 0x503BA3);
                { let v = 0xC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x503BAF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547d10(&mut r) { self.gen_bt.push(0x503BAF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x503AD0, 0x503BAF);
                edx = 0xC;
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x503BBB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547ed0(&mut r) { self.gen_bt.push(0x503BBB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x503AD0, 0x503BBB);
                pc = 0x503BBB;
                continue;
            }
            0x503BBB => {
                fl_a = self.m.r32(ebx.wrapping_add(0xB0)); fl_b = 0;
                if fl_a == fl_b { pc = 0x503BD5; continue; }
                pc = 0x503BC4;
                continue;
            }
            0x503BC4 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x44)); fl_b = 0x66;
                if fl_a == fl_b { pc = 0x503BD5; continue; }
                pc = 0x503BCA;
                continue;
            }
            0x503BCA => {
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 0x66; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x503BD5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x503BD5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x503AD0, 0x503BD5);
                pc = 0x503BD5;
                continue;
            }
            0x503BD5 => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x503BDC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb580(&mut r) { self.gen_bt.push(0x503BDC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x503AD0, 0x503BDC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x503C3B; continue; }
                pc = 0x503BE0;
                continue;
            }
            0x503BE0 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x124)); fl_b = 3;
                if fl_a != fl_b { pc = 0x503C3B; continue; }
                pc = 0x503BE9;
                continue;
            }
            0x503BE9 => {
                eax = self.m.r32(ebx.wrapping_add(0x10C));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x503C3B; continue; }
                pc = 0x503BF3;
                continue;
            }
            0x503BF3 => {
                let addo = 0xFFFFFFEC;
                eax = eax.wrapping_add(0xFFFFFFEC);
                fl_a = eax; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x10C), (eax));
                if (fl_a as i32) > 0 { pc = 0x503C3B; continue; }
                pc = 0x503C00;
                continue;
            }
            0x503C00 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x25C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x503C16; continue; }
                pc = 0x503C09;
                continue;
            }
            0x503C09 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(ecx.wrapping_add(0x4624), (4));
                pc = 0x503C16;
                continue;
            }
            0x503C16 => {
                self.m.w32(ebx.wrapping_add(0x10C), (0));
                pc = 0x503C20;
                continue;
            }
            0x503C20 => {
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x503C27);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_502fd0(&mut r) { self.gen_bt.push(0x503C27); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x503AD0, 0x503C27);
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x503C32);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x503C32); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x503AD0, 0x503C32);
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
            0x503C3B => {
                eax = self.m.r32(ebx.wrapping_add(0x44));
                fl_a = eax; fl_b = 0x67;
                if fl_a == fl_b { pc = 0x503C20; continue; }
                pc = 0x503C43;
                continue;
            }
            0x503C43 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                edx = edi;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0x5E4));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x503C7A; continue; }
                pc = 0x503C53;
                continue;
            }
            0x503C53 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x25C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x503C66; continue; }
                pc = 0x503C5C;
                continue;
            }
            0x503C5C => {
                self.m.w32(ecx.wrapping_add(0x4624), (4));
                pc = 0x503C66;
                continue;
            }
            0x503C66 => {
                eax = self.m.r32(ebx);
                edx = self.m.r32(eax.wrapping_add(4));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x503C71);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x503C71); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x503AD0, 0x503C71);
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
            0x503C7A => {
                fl_a = eax; fl_b = 0x64;
                eax = eax.wrapping_sub(0x64);
                if fl_a == fl_b { pc = 0x503D09; continue; }
                pc = 0x503C83;
                continue;
            }
            0x503C83 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x503CF4; continue; }
                pc = 0x503C88;
                continue;
            }
            0x503C88 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x503D47; continue; }
                pc = 0x503C91;
                continue;
            }
            0x503C91 => {
                let addo = 0x4000;
                { let v = (self.m.r32(ebx.wrapping_add(0x104)).wrapping_add(0x4000)); self.m.w32(ebx.wrapping_add(0x104), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x104)); fl_b = addo;
                eax = self.m.r32(ebx.wrapping_add(0x104));
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x503D47; continue; }
                pc = 0x503CAC;
                continue;
            }
            0x503CAC => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                let addo = 0xFFFF0000;
                { let v = (self.m.r32(ebx.wrapping_add(0x104)).wrapping_add(0xFFFF0000)); self.m.w32(ebx.wrapping_add(0x104), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x104)); fl_b = addo;
                eax = self.m.r32(ecx.wrapping_add(0x45F0));
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x45F0), (eax));
                eax = eax & 3;
                fl_a = eax; fl_b = 0;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x10));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x503CE6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5472c0(&mut r) { self.gen_bt.push(0x503CE6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x503AD0, 0x503CE6);
                fl_a = self.m.r32(ebx.wrapping_add(0x104)); fl_b = 0x10000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x503CAC; continue; }
                pc = 0x503CF2;
                continue;
            }
            0x503CF2 => {
                pc = 0x503D47;
                continue;
            }
            0x503CF4 => {
                eax = 0x64;
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x503D00);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_503510(&mut r) { self.gen_bt.push(0x503D00); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x503AD0, 0x503D00);
                fl_a = eax; fl_b = 0x64;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x503D47; continue; }
                pc = 0x503D05;
                continue;
            }
            0x503D05 => {
                { let v = 0x68; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x503D3E;
                continue;
            }
            0x503D09 => {
                let addo = 0x51E;
                { let v = (self.m.r32(ebx.wrapping_add(0x108)).wrapping_add(0x51E)); self.m.w32(ebx.wrapping_add(0x108), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x108)); fl_b = addo;
                eax = self.m.r32(ebx.wrapping_add(0x108));
                eax = eax & 0xFFFF0000;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x503D47; continue; }
                pc = 0x503D25;
                continue;
            }
            0x503D25 => {
                eax = 0xB4;
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x503D31);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_503510(&mut r) { self.gen_bt.push(0x503D31); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x503AD0, 0x503D31);
                fl_a = eax; fl_b = 0xB4;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x503D3C; continue; }
                pc = 0x503D38;
                continue;
            }
            0x503D38 => {
                { let v = 0x68; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x503D3E;
                continue;
            }
            0x503D3C => {
                { let v = 0x65; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x503D3E;
                continue;
            }
            0x503D3E => {
                eax = self.m.r32(ebx);
                edx = self.m.r32(eax.wrapping_add(0x38));
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x503D47);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x503D47); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x503AD0, 0x503D47);
                pc = 0x503D47;
                continue;
            }
            0x503D47 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                esi = 1;
                fl_a = self.m.r32(eax.wrapping_add(0x64D8)); fl_b = esi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x503EE5; continue; }
                pc = 0x503D5B;
                continue;
            }
            0x503D5B => {
                edi = 0x51C;
                pc = 0x503D60;
                continue;
            }
            0x503D60 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                fl_a = (((self.m.r8(edi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4628)) as u32) & 0x20) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x503D76; continue; }
                pc = 0x503D6D;
                continue;
            }
            0x503D6D => {
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(0x4C));
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x503D76);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x503D76); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x503AD0, 0x503D76);
                pc = 0x503D76;
                continue;
            }
            0x503D76 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 0x51C;
                edi = edi.wrapping_add(0x51C);
                fl_a = edi; fl_b = addo;
                fl_a = esi; fl_b = self.m.r32(ecx.wrapping_add(0x64D8));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x503D60; continue; }
                pc = 0x503D8A;
                continue;
            }
            0x503D8A => {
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
            0x503D93 => {
                eax = self.m.r32(ebx.wrapping_add(0x44));
                fl_a = eax; fl_b = 0x65;
                eax = eax.wrapping_sub(0x65);
                if fl_a == fl_b { pc = 0x503DD8; continue; }
                pc = 0x503D9B;
                continue;
            }
            0x503D9B => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x503DD8; continue; }
                pc = 0x503DA0;
                continue;
            }
            0x503DA0 => {
                fl_a = eax; fl_b = 2;
                eax = eax.wrapping_sub(2);
                if fl_a != fl_b { pc = 0x503EE5; continue; }
                pc = 0x503DA9;
                continue;
            }
            0x503DA9 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x124)); fl_b = 5;
                if fl_a != fl_b { pc = 0x503DC5; continue; }
                pc = 0x503DB2;
                continue;
            }
            0x503DB2 => {
                let addo = 0x28F;
                { let v = (self.m.r32(ebx.wrapping_add(0x4AC)).wrapping_add(0x28F)); self.m.w32(ebx.wrapping_add(0x4AC), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x4AC)); fl_b = addo;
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
            0x503DC5 => {
                let addo = 0xA3D;
                { let v = (self.m.r32(ebx.wrapping_add(0x4AC)).wrapping_add(0xA3D)); self.m.w32(ebx.wrapping_add(0x4AC), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x4AC)); fl_b = addo;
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
            0x503DD8 => {
                let addo = 0x51E;
                { let v = (self.m.r32(ebx.wrapping_add(0x4AC)).wrapping_add(0x51E)); self.m.w32(ebx.wrapping_add(0x4AC), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x4AC)); fl_b = addo;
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
            0x503DEB => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (eax & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x503DF3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5003d0(&mut r) { self.gen_bt.push(0x503DF3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x503AD0, 0x503DF3);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x503DF9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5037c0(&mut r) { self.gen_bt.push(0x503DF9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x503AD0, 0x503DF9);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x503DFF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_503570(&mut r) { self.gen_bt.push(0x503DFF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x503AD0, 0x503DFF);
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x503E06);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_500630(&mut r) { self.gen_bt.push(0x503E06); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x503AD0, 0x503E06);
                edx = self.m.r32(ebp.wrapping_add(0x14));
                eax = self.m.r32(ebp.wrapping_add(0x10));
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x503E1A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff280(&mut r) { self.gen_bt.push(0x503E1A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x503AD0, 0x503E1A);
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
            0x503E23 => {
                esi = self.m.r32(ebp.wrapping_add(0x14));
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = 0;
                if fl_a == fl_b { pc = 0x503E68; continue; }
                pc = 0x503E2C;
                continue;
            }
            0x503E2C => {
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x4E;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x503E68; continue; }
                pc = 0x503E38;
                continue;
            }
            0x503E38 => {
                edx = self.m.r32(ebp.wrapping_add(0xC));
                ecx = 0x102;
                edi = esp.wrapping_add(0x10);
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                eax = esp.wrapping_add(0x10);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                self.m.w32(esp.wrapping_add(0x34), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x503E63);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff280(&mut r) { self.gen_bt.push(0x503E63); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x503AD0, 0x503E63);
                esi = self.m.r32(ebp.wrapping_add(0x14));
                pc = 0x503E80;
                continue;
            }
            0x503E68 => {
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                edx = self.m.r32(ebp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                self.m.w32(esi.wrapping_add(0x14), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x503E80);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff280(&mut r) { self.gen_bt.push(0x503E80); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x503AD0, 0x503E80);
                pc = 0x503E80;
                continue;
            }
            0x503E80 => {
                eax = self.m.r32(ebx.wrapping_add(0xD4));
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0xD4), (0));
                if fl_a == 0 { pc = 0x503EE5; continue; }
                pc = 0x503E94;
                continue;
            }
            0x503E94 => {
                eax = self.m.r32(ebx);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x67; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x503E9F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x503E9F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x503AD0, 0x503E9F);
                eax = self.m.r32(esi.wrapping_add(0x18));
                self.m.w32(ebx.wrapping_add(0x4A4), (eax));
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
            0x503EB1 => {
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 0x67; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x503EBC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x503EBC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x503AD0, 0x503EBC);
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(ecx.wrapping_add(0x18));
                self.m.w32(ebx.wrapping_add(0x4A4), (edx));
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
            0x503ED1 => {
                eax = self.m.r32(ebp.wrapping_add(0x14));
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                edx = self.m.r32(ebp.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x503EE5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff280(&mut r) { self.gen_bt.push(0x503EE5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x503AD0, 0x503EE5);
                pc = 0x503EE5;
                continue;
            }
            0x503EE5 => {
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
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x503f70 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_503f70(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x503F70, 0);
        let mut pc = 0x503F70u32;
        loop {
            match pc {
            0x503F70 => {
                fl_a = self.m.r32(esp.wrapping_add(4)); fl_b = 0x7D8;
                if fl_a == fl_b { pc = 0x503F7F; continue; }
                pc = 0x503F7A;
                continue;
            }
            0x503F7A => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x503F7F => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x14));
                esi = ecx.wrapping_add(0x110);
                ecx = 0xE5;
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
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

    /// WA 0x503fa0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_503fa0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x503FA0, 0);
        let mut pc = 0x503FA0u32;
        loop {
            match pc {
            0x503FA0 => {
                eax = self.m.r32(ecx.wrapping_add(0x4A4));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x503fb0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_503fb0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x503FB0, 0);
        let mut pc = 0x503FB0u32;
        loop {
            match pc {
            0x503FB0 => {
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi.wrapping_add(0x264));
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x5040CC; continue; }
                pc = 0x503FC7;
                continue;
            }
            0x503FC7 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x5041C6; continue; }
                pc = 0x503FD0;
                continue;
            }
            0x503FD0 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x5CC));
                let addo = self.m.r32(ecx.wrapping_add(0x45EC));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(0x45EC)));
                fl_a = eax; fl_b = addo;
                edx = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x45EC), (eax));
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                let addo = 0x3C5C;
                ecx = ecx.wrapping_add(0x3C5C);
                fl_a = ecx; fl_b = addo;
                fl_c = (eax >> (8 - 1)) & 1;
                eax = (eax >> (8 & 31));
                fl_a = eax; fl_b = 0;
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                { let n = ((edx as u64) << 32) | eax as u64; let d = self.m.r32(ecx.wrapping_add(0x190)) as u64; if d == 0 { return Err(Gap::Insn(0x504003)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                eax = self.m.r32(ecx.wrapping_add(0x324));
                edi = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(4)));
                self.m.w32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x194), (edi));
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(ecx.wrapping_add(0x190)).wrapping_add(0xFFFFFFFF)); self.m.w32(ecx.wrapping_add(0x190), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x190)); fl_b = addo;
                let addo = 1;
                { let v = (self.m.r32(ecx.wrapping_add(0x324)).wrapping_add(1)); self.m.w32(ecx.wrapping_add(0x324), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x324)); fl_b = addo;
                eax = self.m.r32(ecx.wrapping_add(0x190));
                eax = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(4)));
                self.m.w32(ecx.wrapping_add(edx.wrapping_mul(4)), (eax));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0x190)); fl_b = edx;
                if fl_a != fl_b { pc = 0x504077; continue; }
                pc = 0x50403D;
                continue;
            }
            0x50403D => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0x324)); fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x504065; continue; }
                pc = 0x504047;
                continue;
            }
            0x504047 => {
                pc = 0x504050;
                continue;
            }
            0x504050 => {
                ebx = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x194));
                self.m.w32(ecx.wrapping_add(eax.wrapping_mul(4)), (ebx));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0x324));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x504050; continue; }
                pc = 0x504065;
                continue;
            }
            0x504065 => {
                eax = self.m.r32(ecx.wrapping_add(0x324));
                self.m.w32(ecx.wrapping_add(0x190), (eax));
                self.m.w32(ecx.wrapping_add(0x324), (edx));
                pc = 0x504077;
                continue;
            }
            0x504077 => {
                fl_a = edi; fl_b = 0x3E;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x504088; continue; }
                pc = 0x50407C;
                continue;
            }
            0x50407C => {
                fl_a = edi; fl_b = 0x46;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x504088; continue; }
                pc = 0x504081;
                continue;
            }
            0x504081 => {
                eax = 1;
                pc = 0x50408A;
                continue;
            }
            0x504088 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x50408A;
                continue;
            }
            0x50408A => {
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                eax = eax & 3;
                fl_a = eax; fl_b = 0;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(0x124)); fl_b = eax;
                if fl_a != fl_b { pc = 0x503FD0; continue; }
                pc = 0x5040A0;
                continue;
            }
            0x5040A0 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = edi;
                eax = eax.wrapping_mul(0x1D0);
                self.m.w32(esi.wrapping_add(0x12C), (edi));
                ecx = self.m.r32(ecx.wrapping_add(0x510));
                eax = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x28));
                self.m.w32(esi.wrapping_add(0x128), (eax));
                self.m.w32(esi.wrapping_add(0x264), (edx));
                pc = 0x504190;
                continue;
            }
            0x5040CC => {
                { let v = 0x258; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x18), (0x47));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5040DE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5040DE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x503FB0, 0x5040DE);
                { let v = 0x238; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5040ED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5040ED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x503FB0, 0x5040ED);
                edx = self.m.r32(esi.wrapping_add(0x268));
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = edx & edx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                self.m.w32(esp.wrapping_add(0x10), (edx));
                if (fl_a as i32) <= 0 { pc = 0x504125; continue; }
                pc = 0x504102;
                continue;
            }
            0x504102 => {
                ecx = ebx;
                eax = esi.wrapping_add(0x26C);
                pc = 0x504110;
                continue;
            }
            0x504110 => {
                edi = self.m.r32(eax);
                self.m.w32(ecx, (edi));
                edi = self.m.r32(eax.wrapping_add(4));
                self.m.w32(ecx.wrapping_add(4), (edi));
                let addo = 8;
                eax = eax.wrapping_add(8);
                fl_a = eax; fl_b = addo;
                let addo = 8;
                ecx = ecx.wrapping_add(8);
                fl_a = ecx; fl_b = addo;
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x504110; continue; }
                pc = 0x504125;
                continue;
            }
            0x504125 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x5CC));
                let addo = self.m.r32(ecx.wrapping_add(0x45EC));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(0x45EC)));
                fl_a = eax; fl_b = addo;
                edx = esp.wrapping_add(0x10);
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x45EC), (eax));
                ecx = esp.wrapping_add(0xC);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (eax >> (8 - 1)) & 1;
                eax = (eax >> (8 & 31));
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x504158);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5419c0(&mut r) { self.gen_bt.push(0x504158); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x503FB0, 0x504158);
                edi = self.m.r32(esp.wrapping_add(0xC));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = edi;
                ecx = ecx.wrapping_mul(0x1D0);
                self.m.w32(esi.wrapping_add(0x12C), (edi));
                edx = self.m.r32(eax.wrapping_add(0x510));
                eax = self.m.r32(edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x28));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x128), (eax));
                self.m.w32(esi.wrapping_add(0x264), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50418D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x50418D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x503FB0, 0x50418D);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x504190;
                continue;
            }
            0x504190 => {
                ebx = self.m.r32(esi.wrapping_add(0x4A8));
                fl_a = ebx; fl_b = 0xFFFFFFFF;
                if fl_a == fl_b { pc = 0x5041C6; continue; }
                pc = 0x50419B;
                continue;
            }
            0x50419B => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                esi = self.m.r32(ecx.wrapping_add(0x51C));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5041C6; continue; }
                pc = 0x5041A8;
                continue;
            }
            0x5041A8 => {
                ecx = self.m.r32(esi.wrapping_add(8));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5041BB; continue; }
                pc = 0x5041AF;
                continue;
            }
            0x5041AF => {
                eax = self.m.r32(esi.wrapping_add(0xC));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = ebx; fl_b = eax;
                if fl_a < fl_b { pc = 0x5041C0; continue; }
                pc = 0x5041BB;
                continue;
            }
            0x5041BB => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5041C0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x5041C0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x503FB0, 0x5041C0);
                pc = 0x5041C0;
                continue;
            }
            0x5041C0 => {
                edx = self.m.r32(esi.wrapping_add(8));
                self.m.w32(edx.wrapping_add(ebx.wrapping_mul(4)), (edi));
                pc = 0x5041C6;
                continue;
            }
            0x5041C6 => {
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

}
