//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x5c466f (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c466f(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C466F, 0);
        let mut pc = 0x5C466Fu32;
        loop {
            match pc {
            0x5C466F => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4677);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cddd3(&mut r) { self.gen_bt.push(0x5C4677); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C466F, 0x5C4677);
                { let v = 0x5C3B0A; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x6B1B48;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4686);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cd04c(&mut r) { self.gen_bt.push(0x5C4686); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C466F, 0x5C4686);
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5C4691; continue; }
                pc = 0x5C468C;
                continue;
            }
            0x5C468C => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4691);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0be1(&mut r) { self.gen_bt.push(0x5C4691); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C466F, 0x5C4691);
                pc = 0x5C4691;
                continue;
            }
            0x5C4691 => {
                fl_a = self.m.r32(esi.wrapping_add(8)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5C46CF; continue; }
                pc = 0x5C4697;
                continue;
            }
            0x5C4697 => {
                { let v = 0x61C83C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C46A1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c20ec(&mut r) { self.gen_bt.push(0x5C46A1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C466F, 0x5C46A1);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(4), (eax));
                if fl_a != 0 { pc = 0x5C46AD; continue; }
                pc = 0x5C46A9;
                continue;
            }
            0x5C46A9 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C46E9;
                continue;
            }
            0x5C46AD => {
                { let v = 0x61C830; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A2E4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C46B9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C46B9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C466F, 0x5C46B9);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(8), (eax));
                if fl_a != 0 { pc = 0x5C46CF; continue; }
                pc = 0x5C46C0;
                continue;
            }
            0x5C46C0 => {
                { let v = self.m.r32(esi.wrapping_add(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A2E8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C46C9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C46C9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C466F, 0x5C46C9);
                { let v = (self.m.r32(esi.wrapping_add(4)) & 0); self.m.w32(esi.wrapping_add(4), v); }
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = 0;
                pc = 0x5C46A9;
                continue;
            }
            0x5C46CF => {
                { let v = 0xC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C46D6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cde40(&mut r) { self.gen_bt.push(0x5C46D6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C466F, 0x5C46D6);
                { let v = self.m.r32(esp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(esi.wrapping_add(8));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C46E9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C46E9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C466F, 0x5C46E9);
                pc = 0x5C46E9;
                continue;
            }
            0x5C46E9 => {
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

    /// WA 0x5c46ed (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c46ed(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C46ED, 0);
        let mut pc = 0x5C46EDu32;
        loop {
            match pc {
            0x5C46ED => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x2C;
                esp = esp.wrapping_sub(0x2C);
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = (eax & 0xFFFF);
                fl_c = (eax >> (16 - 1)) & 1;
                eax = (eax >> (0x10 & 31));
                fl_a = eax; fl_b = 0;
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = ebx;
                esi = ecx;
                self.m.w32(ebp.wrapping_add(8), (eax));
                if fl_a != fl_b { pc = 0x5C473C; continue; }
                pc = 0x5C470B;
                continue;
            }
            0x5C470B => {
                fl_a = edi; fl_b = ebx;
                if fl_a != fl_b { pc = 0x5C4713; continue; }
                pc = 0x5C470F;
                continue;
            }
            0x5C470F => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C477D;
                continue;
            }
            0x5C4713 => {
                ecx = ebp.wrapping_sub(0x2C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C471B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c1a21(&mut r) { self.gen_bt.push(0x5C471B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C46ED, 0x5C471B);
                eax = self.m.r32(esi);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(0x2C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                self.m.w32(ebp.wrapping_sub(0x28), (edi));
                let tgt = self.m.r32(eax.wrapping_add(0xC));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C472D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C472D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C46ED, 0x5C472D);
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5C4737; continue; }
                pc = 0x5C4732;
                continue;
            }
            0x5C4732 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x5C477D;
                continue;
            }
            0x5C4737 => {
                self.m.w32(ebp.wrapping_add(8), (ebx));
                pc = 0x5C4770;
                continue;
            }
            0x5C473C => {
                { let v = 0x5C0BFB; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x6B1B7C;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C474B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cd543(&mut r) { self.gen_bt.push(0x5C474B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C46ED, 0x5C474B);
                fl_a = eax; fl_b = ebx;
                if fl_a != fl_b { pc = 0x5C4754; continue; }
                pc = 0x5C474F;
                continue;
            }
            0x5C474F => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4754);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0be1(&mut r) { self.gen_bt.push(0x5C4754); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C46ED, 0x5C4754);
                pc = 0x5C4754;
                continue;
            }
            0x5C4754 => {
                eax = self.m.r32(eax.wrapping_add(0xDC));
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x20));
                if fl_a == fl_b { pc = 0x5C4732; continue; }
                pc = 0x5C475F;
                continue;
            }
            0x5C475F => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4768);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c3ef9(&mut r) { self.gen_bt.push(0x5C4768); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C46ED, 0x5C4768);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C4732; continue; }
                pc = 0x5C476C;
                continue;
            }
            0x5C476C => {
                fl_a = edi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5C470F; continue; }
                pc = 0x5C4770;
                continue;
            }
            0x5C4770 => {
                eax = self.m.r32(esi);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(eax.wrapping_add(0xC));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C477D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C477D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C46ED, 0x5C477D);
                pc = 0x5C477D;
                continue;
            }
            0x5C477D => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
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

    /// WA 0x5c4784 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c4784(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C4784, 0);
        let mut pc = 0x5C4784u32;
        loop {
            match pc {
            0x5C4784 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(0xC));
                ebx = self.m.r32(esi);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                let tgt = self.m.r32(0x61A494);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C479B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C479B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4784, 0x5C479B);
                eax = (eax & 0xFFFF);
                self.m.w32(ebp.wrapping_sub(4), (eax));
                eax = self.m.r32(esi.wrapping_add(8));
                { let v = 0x5C0BFB; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x6B1B7C;
                self.m.w32(ebp.wrapping_add(0xC), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C47B6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cd543(&mut r) { self.gen_bt.push(0x5C47B6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4784, 0x5C47B6);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C47BF; continue; }
                pc = 0x5C47BA;
                continue;
            }
            0x5C47BA => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C47BF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0be1(&mut r) { self.gen_bt.push(0x5C47BF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4784, 0x5C47BF);
                pc = 0x5C47BF;
                continue;
            }
            0x5C47BF => {
                eax = self.m.r32(eax.wrapping_add(0xDC));
                fl_a = eax; fl_b = self.m.r32(edi.wrapping_add(0x20));
                if fl_a != fl_b { pc = 0x5C47CF; continue; }
                pc = 0x5C47CA;
                continue;
            }
            0x5C47CA => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x5C4800;
                continue;
            }
            0x5C47CF => {
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C47D8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c3ef9(&mut r) { self.gen_bt.push(0x5C47D8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4784, 0x5C47D8);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C47CA; continue; }
                pc = 0x5C47DC;
                continue;
            }
            0x5C47DC => {
                eax = self.m.r32(ebp.wrapping_add(0x10));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(0xC);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = (self.m.r16(ebp.wrapping_add(0xC)) as u32);
                ecx = ecx | 0x4E0000;
                fl_a = ecx; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(0xC), (eax));
                eax = self.m.r32(edi);
                ecx = edi;
                self.m.w32(ebp.wrapping_sub(8), (esi));
                let tgt = self.m.r32(eax.wrapping_add(0xC));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4800);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C4800); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4784, 0x5C4800);
                pc = 0x5C4800;
                continue;
            }
            0x5C4800 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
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

    /// WA 0x5c4807 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c4807(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C4807, 0);
        let mut pc = 0x5C4807u32;
        loop {
            match pc {
            0x5C4807 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4812);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c3566(&mut r) { self.gen_bt.push(0x5C4812); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4807, 0x5C4812);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C4826; continue; }
                pc = 0x5C4816;
                continue;
            }
            0x5C4816 => {
                ecx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C481D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4e3150(&mut r) { self.gen_bt.push(0x5C481D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4807, 0x5C481D);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C4848; continue; }
                pc = 0x5C4821;
                continue;
            }
            0x5C4821 => {
                eax = self.m.r32(eax.wrapping_add(0x20));
                pc = 0x5C4848;
                continue;
            }
            0x5C4826 => {
                { let v = 0xFFFFFFF0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A650);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C482F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C482F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4807, 0x5C482F);
                fl_a = eax & 0x40000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5C483F; continue; }
                pc = 0x5C4836;
                continue;
            }
            0x5C4836 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A634);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C483D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C483D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4807, 0x5C483D);
                pc = 0x5C4848;
                continue;
            }
            0x5C483F => {
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A48C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4848);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C4848); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4807, 0x5C4848);
                pc = 0x5C4848;
                continue;
            }
            0x5C4848 => {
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

    /// WA 0x5c484c (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c484c(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C484C, 0);
        let mut pc = 0x5C484Cu32;
        loop {
            match pc {
            0x5C484C => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5C4857; continue; }
                pc = 0x5C4850;
                continue;
            }
            0x5C4850 => {
                eax = self.m.r32(ecx.wrapping_add(0x20));
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C485A; continue; }
                pc = 0x5C4857;
                continue;
            }
            0x5C4857 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5C485A => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5C4863;
                continue;
            }
            0x5C4860 => {
                esi = eax;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5C4863;
                continue;
            }
            0x5C4863 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4868);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c4807(&mut r) { self.gen_bt.push(0x5C4868); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C484C, 0x5C4868);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C4860; continue; }
                pc = 0x5C486C;
                continue;
            }
            0x5C486C => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4872);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c353f(&mut r) { self.gen_bt.push(0x5C4872); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C484C, 0x5C4872);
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

    /// WA 0x5c494e (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c494e(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C494E, 0);
        let mut pc = 0x5C494Eu32;
        loop {
            match pc {
            0x5C494E => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                self.m.w32(esi.wrapping_add(0x14), (eax));
                self.m.w32(esi.wrapping_add(8), (eax));
                self.m.w32(esi.wrapping_add(0xC), (eax));
                self.m.w32(esi, (0x61C87C));
                self.m.w32(esi.wrapping_add(4), (0x61C864));
                self.m.w32(esi.wrapping_add(0x10), (0x61C84C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4975);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ce479(&mut r) { self.gen_bt.push(0x5C4975); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C494E, 0x5C4975);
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

    /// WA 0x5c4b57 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c4b57(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C4B57, 0);
        let mut pc = 0x5C4B57u32;
        loop {
            match pc {
            0x5C4B57 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_add(8));
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4B67);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c631c(&mut r) { self.gen_bt.push(0x5C4B67); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4B57, 0x5C4B67);
                fl_a = eax & 0x40000000; fl_b = 0;
                if fl_a != 0 { pc = 0x5C4BC8; continue; }
                pc = 0x5C4B6E;
                continue;
            }
            0x5C4B6E => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4B76);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c484c(&mut r) { self.gen_bt.push(0x5C4B76); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4B57, 0x5C4B76);
                ebx = eax;
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x5C4BC7; continue; }
                pc = 0x5C4B7C;
                continue;
            }
            0x5C4B7C => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(0x10));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5C4B9C; continue; }
                pc = 0x5C4B84;
                continue;
            }
            0x5C4B84 => {
                { let v = self.m.r32(esi.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A578);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4B8D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C4B8D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4B57, 0x5C4B8D);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C4B9C; continue; }
                pc = 0x5C4B91;
                continue;
            }
            0x5C4B91 => {
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4B98);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c484c(&mut r) { self.gen_bt.push(0x5C4B98); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4B57, 0x5C4B98);
                fl_a = ebx; fl_b = eax;
                if fl_a == fl_b { pc = 0x5C4BC6; continue; }
                pc = 0x5C4B9C;
                continue;
            }
            0x5C4B9C => {
                fl_a = esi & esi; fl_b = 0;
                eax = self.m.r32(edi.wrapping_add(0x20));
                self.m.w32(ebp.wrapping_sub(8), (eax));
                if fl_a != 0 { pc = 0x5C4BAB; continue; }
                pc = 0x5C4BA6;
                continue;
            }
            0x5C4BA6 => {
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & esi); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                pc = 0x5C4BB1;
                continue;
            }
            0x5C4BAB => {
                eax = self.m.r32(esi.wrapping_add(0x20));
                self.m.w32(ebp.wrapping_sub(4), (eax));
                pc = 0x5C4BB1;
                continue;
            }
            0x5C4BB1 => {
                eax = ebp.wrapping_sub(8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x36E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebx.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A65C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4BC6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C4BC6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4B57, 0x5C4BC6);
                pc = 0x5C4BC6;
                continue;
            }
            0x5C4BC6 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5C4BC7;
                continue;
            }
            0x5C4BC7 => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5C4BC8;
                continue;
            }
            0x5C4BC8 => {
                edi = self.m.r32(esp);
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

    /// WA 0x5c4bcd (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c4bcd(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C4BCD, 0);
        let mut pc = 0x5C4BCDu32;
        loop {
            match pc {
            0x5C4BCD => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = 0xFFFFFFFE;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x5C4C3C; continue; }
                pc = 0x5C4BD7;
                continue;
            }
            0x5C4BD7 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = 0x201;
                if fl_a == fl_b { pc = 0x5C4BF2; continue; }
                pc = 0x5C4BE0;
                continue;
            }
            0x5C4BE0 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = 0x207;
                if fl_a == fl_b { pc = 0x5C4BF2; continue; }
                pc = 0x5C4BE9;
                continue;
            }
            0x5C4BE9 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = 0x204;
                if fl_a != fl_b { pc = 0x5C4C3C; continue; }
                pc = 0x5C4BF2;
                continue;
            }
            0x5C4BF2 => {
                ecx = self.m.r32(ebp.wrapping_add(8));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4BFA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c484c(&mut r) { self.gen_bt.push(0x5C4BFA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4BCD, 0x5C4BFA);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C4C3C; continue; }
                pc = 0x5C4BFE;
                continue;
            }
            0x5C4BFE => {
                { let v = self.m.r32(eax.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A54C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4C07);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C4C07); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4BCD, 0x5C4C07);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4C0D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c353f(&mut r) { self.gen_bt.push(0x5C4C0D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4BCD, 0x5C4C0D);
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5C4C3C; continue; }
                pc = 0x5C4C13;
                continue;
            }
            0x5C4C13 => {
                let tgt = self.m.r32(0x61A540);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4C19);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C4C19); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4BCD, 0x5C4C19);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4C1F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c353f(&mut r) { self.gen_bt.push(0x5C4C1F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4BCD, 0x5C4C1F);
                fl_a = esi; fl_b = eax;
                if fl_a == fl_b { pc = 0x5C4C3C; continue; }
                pc = 0x5C4C23;
                continue;
            }
            0x5C4C23 => {
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4C2A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c645f(&mut r) { self.gen_bt.push(0x5C4C2A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4BCD, 0x5C4C2A);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C4C3C; continue; }
                pc = 0x5C4C2E;
                continue;
            }
            0x5C4C2E => {
                { let v = self.m.r32(esi.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A688);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4C37);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C4C37); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4BCD, 0x5C4C37);
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x5C4C3E;
                continue;
            }
            0x5C4C3C => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C4C3E;
                continue;
            }
            0x5C4C3E => {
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

    /// WA 0x5c4c43 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c4c43(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C4C43, 0);
        let mut pc = 0x5C4C43u32;
        loop {
            match pc {
            0x5C4C43 => {
                { let v = 0x40; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x60942B;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4C4F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d95ad(&mut r) { self.gen_bt.push(0x5C4C4F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4C43, 0x5C4C4F);
                edi = self.m.r32(ebp.wrapping_add(8));
                esi = 0x61C384;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A4B4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4C5F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C4C5F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4C43, 0x5C4C5F);
                { let v = (self.m.r32(ebp.wrapping_sub(0x14)) & 0); self.m.w32(ebp.wrapping_sub(0x14), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x14)); fl_b = 0;
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x18), (eax));
                eax = self.m.r32(ebp.wrapping_add(0xC));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = 0;
                fl_a = eax; fl_b = 6;
                eax = eax.wrapping_sub(6);
                if fl_a == fl_b { pc = 0x5C4D19; continue; }
                pc = 0x5C4C79;
                continue;
            }
            0x5C4C79 => {
                fl_a = eax; fl_b = 0x1A;
                eax = eax.wrapping_sub(0x1A);
                if fl_a == fl_b { pc = 0x5C4CF8; continue; }
                pc = 0x5C4C7E;
                continue;
            }
            0x5C4C7E => {
                fl_a = eax; fl_b = 0x62;
                eax = eax.wrapping_sub(0x62);
                if fl_a == fl_b { pc = 0x5C4CD4; continue; }
                pc = 0x5C4C83;
                continue;
            }
            0x5C4C83 => {
                fl_a = eax; fl_b = 0x8E;
                eax = eax.wrapping_sub(0x8E);
                if fl_a != fl_b { pc = 0x5C4D37; continue; }
                pc = 0x5C4C8E;
                continue;
            }
            0x5C4C8E => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4C94);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c353f(&mut r) { self.gen_bt.push(0x5C4C94); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4C43, 0x5C4C94);
                esi = eax;
                eax = ebp.wrapping_sub(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x30);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4CA4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c2248(&mut r) { self.gen_bt.push(0x5C4CA4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4C43, 0x5C4CA4);
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x110; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A490);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4CB9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C4CB9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4C43, 0x5C4CB9);
                { let v = self.m.r32(ebp.wrapping_sub(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(0x14), (eax));
                eax = ebp.wrapping_sub(0x30);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4CC9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c3b1f(&mut r) { self.gen_bt.push(0x5C4CC9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4C43, 0x5C4CC9);
                pc = 0x5C4CC9;
                continue;
            }
            0x5C4CC9 => {
                eax = self.m.r32(ebp.wrapping_sub(0x14));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4CD1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9619(&mut r) { self.gen_bt.push(0x5C4CD1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4C43, 0x5C4CD1);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5C4CD4 => {
                { let v = self.m.r32(ebp.wrapping_sub(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xFFFFFFFC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A654);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4CE0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C4CE0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4C43, 0x5C4CE0);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A4B0);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4CE8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C4CE8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4C43, 0x5C4CE8);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A184);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4CEF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C4CEF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4C43, 0x5C4CEF);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A180);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4CF6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C4CF6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4C43, 0x5C4CF6);
                pc = 0x5C4D37;
                continue;
            }
            0x5C4CF8 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4CFE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c353f(&mut r) { self.gen_bt.push(0x5C4CFE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4C43, 0x5C4CFE);
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                fl_c = (ecx >> (16 - 1)) & 1;
                ecx = (ecx >> (0x10 & 31));
                fl_a = ecx; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = (((self.m.r16(ebp.wrapping_add(0x14)) as u32) as u16 as i16 as i32) as u32);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4D10);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c4bcd(&mut r) { self.gen_bt.push(0x5C4D10); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4C43, 0x5C4D10);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                ebx = (ebx & !0xFF) | (((fl_a == 0) as u32) & 0xFF);
                pc = 0x5C4D33;
                continue;
            }
            0x5C4D19 => {
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4D21);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c353f(&mut r) { self.gen_bt.push(0x5C4D21); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4C43, 0x5C4D21);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4D29);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c353f(&mut r) { self.gen_bt.push(0x5C4D29); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4C43, 0x5C4D29);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4D33);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c4b57(&mut r) { self.gen_bt.push(0x5C4D33); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4C43, 0x5C4D33);
                pc = 0x5C4D33;
                continue;
            }
            0x5C4D33 => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x5C4CC9; continue; }
                pc = 0x5C4D37;
                continue;
            }
            0x5C4D37 => {
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A490);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4D4A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C4D4A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4C43, 0x5C4D4A);
                self.m.w32(ebp.wrapping_sub(0x14), (eax));
                pc = 0x5C4CC9;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c4d8d (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c4d8d(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C4D8D, 0);
        let mut pc = 0x5C4D8Du32;
        loop {
            match pc {
            0x5C4D8D => {
                { let v = 0x148; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x60944E;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4D9C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d95e3(&mut r) { self.gen_bt.push(0x5C4D9C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4D8D, 0x5C4D9C);
                esi = self.m.r32(ebp.wrapping_add(0x10));
                ebx = self.m.r32(ebp.wrapping_add(0xC));
                { let v = 0x5C0BFB; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x6B1B7C;
                self.m.w32(ebp.wrapping_sub(0x120), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4DB7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cd543(&mut r) { self.gen_bt.push(0x5C4DB7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4D8D, 0x5C4DB7);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                ecx = (ecx & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                self.m.w32(ebp.wrapping_sub(0x11C), (eax));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5C4DCD; continue; }
                pc = 0x5C4DC8;
                continue;
            }
            0x5C4DC8 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4DCD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0be1(&mut r) { self.gen_bt.push(0x5C4DCD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4D8D, 0x5C4DCD);
                pc = 0x5C4DCD;
                continue;
            }
            0x5C4DCD => {
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = 3;
                if fl_a == fl_b { pc = 0x5C4DE6; continue; }
                pc = 0x5C4DD3;
                continue;
            }
            0x5C4DD3 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(eax.wrapping_add(0x28)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A418);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4DE1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C4DE1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4D8D, 0x5C4DE1);
                pc = 0x5C4FD8;
                continue;
            }
            0x5C4DE6 => {
                edi = self.m.r32(esi);
                esi = self.m.r32(eax.wrapping_add(0x14));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4DF0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x5C4DF0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4D8D, 0x5C4DF0);
                fl_a = esi & esi; fl_b = 0;
                eax = (self.m.r8(eax.wrapping_add(0x14)) as u32);
                self.m.w32(ebp.wrapping_sub(0x124), (eax));
                if fl_a != 0 { pc = 0x5C4E13; continue; }
                pc = 0x5C4DFE;
                continue;
            }
            0x5C4DFE => {
                fl_a = self.m.r32(edi.wrapping_add(0x20)) & 0x40000000; fl_b = 0;
                if fl_a != 0 { pc = 0x5C4FA6; continue; }
                pc = 0x5C4E0B;
                continue;
            }
            0x5C4E0B => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C4FA6; continue; }
                pc = 0x5C4E13;
                continue;
            }
            0x5C4E13 => {
                fl_a = self.m.r32(0x6B1F9C); fl_b = 0;
                if fl_a == fl_b { pc = 0x5C4E67; continue; }
                pc = 0x5C4E1C;
                continue;
            }
            0x5C4E1C => {
                { let v = 0xFFFFFFE6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A4BC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4E25);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C4E25); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4D8D, 0x5C4E25);
                fl_a = eax & 0x10000; fl_b = 0;
                if fl_a != 0 { pc = 0x5C4FA6; continue; }
                pc = 0x5C4E30;
                continue;
            }
            0x5C4E30 => {
                eax = self.m.r32(edi.wrapping_add(0x28));
                fl_a = eax; fl_b = 0xFFFF;
                if fl_a > fl_b { pc = 0x5C4E52; continue; }
                pc = 0x5C4E3A;
                continue;
            }
            0x5C4E3A => {
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (self.m.r16(edi.wrapping_add(0x28)) as u32);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(ebp.wrapping_sub(0x18), (0) as u8);
                let tgt = self.m.r32(0x61A18C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4E4F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C4E4F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4D8D, 0x5C4E4F);
                eax = ebp.wrapping_sub(0x18);
                pc = 0x5C4E52;
                continue;
            }
            0x5C4E52 => {
                { let v = 0x61C94C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4E5D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c21a0(&mut r) { self.gen_bt.push(0x5C4E5D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4D8D, 0x5C4E5D);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x5C4FA6; continue; }
                pc = 0x5C4E67;
                continue;
            }
            0x5C4E67 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5C4ED1; continue; }
                pc = 0x5C4E6B;
                continue;
            }
            0x5C4E6B => {
                { let v = self.m.r32(esi.wrapping_add(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(0x18);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4E76);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c843d(&mut r) { self.gen_bt.push(0x5C4E76); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4D8D, 0x5C4E76);
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4E82);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c3580(&mut r) { self.gen_bt.push(0x5C4E82); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4D8D, 0x5C4E82);
                eax = self.m.r32(esi);
                ecx = esi;
                let tgt = self.m.r32(eax.wrapping_add(0x50));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4E89);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C4E89); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4D8D, 0x5C4E89);
                eax = self.m.r32(esi);
                ecx = esi;
                let tgt = self.m.r32(eax.wrapping_add(0xF0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4E93);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C4E93); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4D8D, 0x5C4E93);
                esi = 0x5C3C8E;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xFFFFFFFC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                let tgt = self.m.r32(0x61A654);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4EA4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C4EA4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4D8D, 0x5C4EA4);
                fl_a = eax; fl_b = esi;
                if fl_a == fl_b { pc = 0x5C4EAA; continue; }
                pc = 0x5C4EA8;
                continue;
            }
            0x5C4EA8 => {
                self.m.w32(edi, (eax));
                pc = 0x5C4EAA;
                continue;
            }
            0x5C4EAA => {
                eax = self.m.r32(ebp.wrapping_sub(0x11C));
                { let v = (self.m.r32(eax.wrapping_add(0x14)) & 0); self.m.w32(eax.wrapping_add(0x14), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = 0;
                { let v = (self.m.r32(ebp.wrapping_sub(4)) | 0xFFFFFFFF); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_sub(0x14)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5C4FA6; continue; }
                pc = 0x5C4EC2;
                continue;
            }
            0x5C4EC2 => {
                { let v = self.m.r32(ebp.wrapping_sub(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4ECC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c7bdf(&mut r) { self.gen_bt.push(0x5C4ECC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4D8D, 0x5C4ECC);
                pc = 0x5C4FA6;
                continue;
            }
            0x5C4ED1 => {
                fl_a = (((self.m.r16(0x6B1B44) as u32)) & 0xFFFF); fl_b = ((0) & 0xFFFF);
                if fl_a != fl_b { pc = 0x5C4F15; continue; }
                pc = 0x5C4EDB;
                continue;
            }
            0x5C4EDB => {
                { let v = 0x30; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x154);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4EED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5C4EED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4D8D, 0x5C4EED);
                eax = ebp.wrapping_sub(0x154);
                self.m.w32(ebp.wrapping_sub(0x154), (esi));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0x662C84;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4F07);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c1f12(&mut r) { self.gen_bt.push(0x5C4F07); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4D8D, 0x5C4F07);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                fl_a = (((eax & 0xFFFF) & (eax & 0xFFFF)) & 0xFFFF); fl_b = 0;
                self.m.w16(0x6B1B44, ((eax & 0xFFFF)) as u16);
                if fl_a == 0 { pc = 0x5C4F2C; continue; }
                pc = 0x5C4F15;
                continue;
            }
            0x5C4F15 => {
                { let v = 0xFFFFFFE0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A4BC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4F1E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C4F1E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4D8D, 0x5C4F1E);
                eax = (eax & 0xFFFF);
                fl_a = (((eax & 0xFFFF)) & 0xFFFF); fl_b = (((self.m.r16(0x6B1B44) as u32)) & 0xFFFF);
                if fl_a != fl_b { pc = 0x5C4F5A; continue; }
                pc = 0x5C4F2A;
                continue;
            }
            0x5C4F2A => {
                pc = 0x5C4FA6;
                continue;
            }
            0x5C4F2C => {
                { let v = 0x100; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x118);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A450);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4F3F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C4F3F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4D8D, 0x5C4F3F);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C4F5A; continue; }
                pc = 0x5C4F43;
                continue;
            }
            0x5C4F43 => {
                eax = ebp.wrapping_sub(0x118);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(ebp.wrapping_sub(0x19), (0) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4F54);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1bce(&mut r) { self.gen_bt.push(0x5C4F54); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4D8D, 0x5C4F54);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x5C4FA6; continue; }
                pc = 0x5C4F5A;
                continue;
            }
            0x5C4F5A => {
                { let v = 0xFFFFFFFC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A650);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4F63);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C4F63); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4D8D, 0x5C4F63);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x14), (eax));
                if fl_a == 0 { pc = 0x5C4FA6; continue; }
                pc = 0x5C4F6A;
                continue;
            }
            0x5C4F6A => {
                edi = self.m.r32(0x61A4B4);
                esi = 0x61C384;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4F79);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C4F79); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4D8D, 0x5C4F79);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C4FA6; continue; }
                pc = 0x5C4F7D;
                continue;
            }
            0x5C4F7D => {
                { let v = self.m.r32(ebp.wrapping_sub(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A4B8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4F88);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C4F88); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4D8D, 0x5C4F88);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4F8C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C4F8C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4D8D, 0x5C4F8C);
                fl_a = eax; fl_b = self.m.r32(ebp.wrapping_sub(0x14));
                if fl_a != fl_b { pc = 0x5C4FA6; continue; }
                pc = 0x5C4F91;
                continue;
            }
            0x5C4F91 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A188);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4F98);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C4F98); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4D8D, 0x5C4F98);
                { let v = 0x5C4C43; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xFFFFFFFC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A654);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4FA6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C4FA6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4D8D, 0x5C4FA6);
                pc = 0x5C4FA6;
                continue;
            }
            0x5C4FA6 => {
                { let v = self.m.r32(ebp.wrapping_sub(0x120)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_sub(0x11C));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(edi.wrapping_add(0x28)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A418);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4FBE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C4FBE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4D8D, 0x5C4FBE);
                fl_a = self.m.r32(ebp.wrapping_sub(0x124)); fl_b = 0;
                esi = eax;
                if fl_a == fl_b { pc = 0x5C4FD6; continue; }
                pc = 0x5C4FC9;
                continue;
            }
            0x5C4FC9 => {
                { let v = self.m.r32(edi.wrapping_add(0x28)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A420);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4FD2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C4FD2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4D8D, 0x5C4FD2);
                { let v = (self.m.r32(edi.wrapping_add(0x28)) & 0); self.m.w32(edi.wrapping_add(0x28), v); }
                fl_a = self.m.r32(edi.wrapping_add(0x28)); fl_b = 0;
                pc = 0x5C4FD6;
                continue;
            }
            0x5C4FD6 => {
                eax = esi;
                pc = 0x5C4FD8;
                continue;
            }
            0x5C4FD8 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4FDD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d962d(&mut r) { self.gen_bt.push(0x5C4FDD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4D8D, 0x5C4FDD);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c4fe0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c4fe0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C4FE0, 0);
        let mut pc = 0x5C4FE0u32;
        loop {
            match pc {
            0x5C4FE0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x5C0BFB; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x6B1B7C;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4FF0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cd543(&mut r) { self.gen_bt.push(0x5C4FF0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4FE0, 0x5C4FF0);
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5C4FFB; continue; }
                pc = 0x5C4FF6;
                continue;
            }
            0x5C4FF6 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C4FFB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0be1(&mut r) { self.gen_bt.push(0x5C4FFB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4FE0, 0x5C4FFB);
                pc = 0x5C4FFB;
                continue;
            }
            0x5C4FFB => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0xC));
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = edi;
                if fl_a == fl_b { pc = 0x5C5030; continue; }
                pc = 0x5C5005;
                continue;
            }
            0x5C5005 => {
                fl_a = self.m.r32(esi.wrapping_add(0x28)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5C502D; continue; }
                pc = 0x5C500B;
                continue;
            }
            0x5C500B => {
                let tgt = self.m.r32(0x61A2D8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5011);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C5011); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4FE0, 0x5C5011);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x5C4D8D; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A684);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5021);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C5021); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4FE0, 0x5C5021);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x28), (eax));
                if fl_a != 0 { pc = 0x5C502D; continue; }
                pc = 0x5C5028;
                continue;
            }
            0x5C5028 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C502D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0bad(&mut r) { self.gen_bt.push(0x5C502D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C4FE0, 0x5C502D);
                pc = 0x5C502D;
                continue;
            }
            0x5C502D => {
                self.m.w32(esi.wrapping_add(0x14), (edi));
                pc = 0x5C5030;
                continue;
            }
            0x5C5030 => {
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

    /// WA 0x5c5035 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c5035(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C5035, 0);
        let mut pc = 0x5C5035u32;
        loop {
            match pc {
            0x5C5035 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x30;
                esp = esp.wrapping_sub(0x30);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_add(0x10));
                fl_a = edi & edi; fl_b = 0;
                esi = ecx;
                if fl_a == 0 { pc = 0x5C5057; continue; }
                pc = 0x5C5046;
                continue;
            }
            0x5C5046 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C504E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ce53d(&mut r) { self.gen_bt.push(0x5C504E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5035, 0x5C504E);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C5057; continue; }
                pc = 0x5C5052;
                continue;
            }
            0x5C5052 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5057);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0be1(&mut r) { self.gen_bt.push(0x5C5057); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5035, 0x5C5057);
                pc = 0x5C5057;
                continue;
            }
            0x5C5057 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                self.m.w32(ebp.wrapping_sub(4), (eax));
                eax = self.m.r32(ebp.wrapping_add(0xC));
                self.m.w32(ebp.wrapping_sub(8), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x14));
                self.m.w32(ebp.wrapping_sub(0x10), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x18));
                self.m.w32(ebp.wrapping_sub(0x14), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x1C));
                self.m.w32(ebp.wrapping_sub(0x18), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x20));
                self.m.w32(ebp.wrapping_sub(0x1C), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x24));
                self.m.w32(ebp.wrapping_sub(0x20), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x28));
                self.m.w32(ebp.wrapping_sub(0x24), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                self.m.w32(ebp.wrapping_sub(0xC), (edi));
                self.m.w32(ebp.wrapping_sub(0x28), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5095);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x5C5095); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5035, 0x5C5095);
                eax = self.m.r32(eax.wrapping_add(8));
                self.m.w32(ebp.wrapping_sub(0x2C), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x30));
                ecx = ebp.wrapping_sub(0x30);
                self.m.w32(ebp.wrapping_sub(0x30), (eax));
                eax = self.m.r32(esi);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = self.m.r32(eax.wrapping_add(0x64));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C50AC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C50AC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5035, 0x5C50AC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C50BE; continue; }
                pc = 0x5C50B0;
                continue;
            }
            0x5C50B0 => {
                eax = self.m.r32(esi);
                ecx = esi;
                let tgt = self.m.r32(eax.wrapping_add(0x114));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C50BA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C50BA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5035, 0x5C50BA);
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C510C;
                continue;
            }
            0x5C50BE => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C50C4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c4fe0(&mut r) { self.gen_bt.push(0x5C50C4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5035, 0x5C50C4);
                { let v = self.m.r32(ebp.wrapping_sub(0x30)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x2C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x28)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x24)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C50ED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c1fa6(&mut r) { self.gen_bt.push(0x5C50ED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5035, 0x5C50ED);
                let addo = 0x30;
                esp = esp.wrapping_add(0x30);
                fl_a = esp; fl_b = addo;
                edi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C50F7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c35e7(&mut r) { self.gen_bt.push(0x5C50F7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5035, 0x5C50F7);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C5105; continue; }
                pc = 0x5C50FB;
                continue;
            }
            0x5C50FB => {
                eax = self.m.r32(esi);
                ecx = esi;
                let tgt = self.m.r32(eax.wrapping_add(0x114));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5105);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C5105); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5035, 0x5C5105);
                pc = 0x5C5105;
                continue;
            }
            0x5C5105 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi & edi; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                pc = 0x5C510C;
                continue;
            }
            0x5C510C => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x30);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c5112 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c5112(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C5112, 0);
        let mut pc = 0x5C5112u32;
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
                self.m.ctx = (0x5C5112, 0x5C0BFA);
                return Err(Gap::Insn(0x5C0BFA));
            }
            0x5C5112 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(eax.wrapping_add(0x120));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C511F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C511F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5112, 0x5C511F);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C512D; continue; }
                pc = 0x5C5123;
                continue;
            }
            0x5C5123 => {
                eax = self.m.r32(esi);
                ecx = esi;
                let tgt = self.m.r32(eax.wrapping_add(0x170));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C512D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C512D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5112, 0x5C512D);
                pc = 0x5C512D;
                continue;
            }
            0x5C512D => {
                edi = self.m.r32(0x61A65C);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C513E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C513E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5112, 0x5C513E);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C514E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c3e7c(&mut r) { self.gen_bt.push(0x5C514E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5112, 0x5C514E);
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5155);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c484c(&mut r) { self.gen_bt.push(0x5C5155); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5112, 0x5C5155);
                esi = eax;
                fl_a = esi; fl_b = ebx;
                if fl_a != fl_b { pc = 0x5C5160; continue; }
                pc = 0x5C515B;
                continue;
            }
            0x5C515B => {
                pc = 0x5C0BE1;
                continue;
            }
            0x5C5160 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5169);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C5169); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5112, 0x5C5169);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5179);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c3e7c(&mut r) { self.gen_bt.push(0x5C5179); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5112, 0x5C5179);
                let tgt = self.m.r32(0x61A614);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C517F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C517F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5112, 0x5C517F);
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5C518A; continue; }
                pc = 0x5C5183;
                continue;
            }
            0x5C5183 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C518A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C518A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5112, 0x5C518A);
                pc = 0x5C518A;
                continue;
            }
            0x5C518A => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c518e (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c518e(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C518E, 0);
        let mut pc = 0x5C518Eu32;
        loop {
            match pc {
            0x5C518E => {
                { let v = 0x70; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x609496;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C519A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d957a(&mut r) { self.gen_bt.push(0x5C519A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C519A);
                edi = ecx;
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x10), (eax));
                self.m.w32(ebp.wrapping_sub(0x14), (0x7FFFFFFF));
                ebx = self.m.r32(ebp.wrapping_add(8));
                fl_a = ebx; fl_b = 0x111;
                self.m.w32(ebp.wrapping_sub(4), (eax));
                if fl_a != fl_b { pc = 0x5C51D8; continue; }
                pc = 0x5C51B6;
                continue;
            }
            0x5C51B6 => {
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi);
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(eax.wrapping_add(0xE8));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C51C4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C51C4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C51C4);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C539E; continue; }
                pc = 0x5C51CC;
                continue;
            }
            0x5C51CC => {
                self.m.w32(ebp.wrapping_sub(0x10), (1));
                pc = 0x5C5685;
                continue;
            }
            0x5C51D8 => {
                fl_a = ebx; fl_b = 0x4E;
                if fl_a != fl_b { pc = 0x5C5207; continue; }
                pc = 0x5C51DD;
                continue;
            }
            0x5C51DD => {
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                fl_a = self.m.r32(ecx); fl_b = eax;
                if fl_a == fl_b { pc = 0x5C539E; continue; }
                pc = 0x5C51E8;
                continue;
            }
            0x5C51E8 => {
                eax = self.m.r32(edi);
                edx = ebp.wrapping_sub(0x10);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = self.m.r32(eax.wrapping_add(0xEC));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C51FA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C51FA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C51FA);
                pc = 0x5C51FA;
                continue;
            }
            0x5C51FA => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C5685; continue; }
                pc = 0x5C5202;
                continue;
            }
            0x5C5202 => {
                pc = 0x5C539E;
                continue;
            }
            0x5C5207 => {
                fl_a = ebx; fl_b = 6;
                esi = self.m.r32(ebp.wrapping_add(0x10));
                if fl_a != fl_b { pc = 0x5C521F; continue; }
                pc = 0x5C520F;
                continue;
            }
            0x5C520F => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5215);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c353f(&mut r) { self.gen_bt.push(0x5C5215); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C5215);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C521F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c4b57(&mut r) { self.gen_bt.push(0x5C521F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C521F);
                pc = 0x5C521F;
                continue;
            }
            0x5C521F => {
                fl_a = ebx; fl_b = 0x20;
                if fl_a != fl_b { pc = 0x5C5238; continue; }
                pc = 0x5C5224;
                continue;
            }
            0x5C5224 => {
                eax = esi;
                fl_c = (eax >> (16 - 1)) & 1;
                eax = (eax >> (0x10 & 31));
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (((esi & 0xFFFF) as u16 as i16 as i32) as u32);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5234);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c4bcd(&mut r) { self.gen_bt.push(0x5C5234); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C5234);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C51CC; continue; }
                pc = 0x5C5238;
                continue;
            }
            0x5C5238 => {
                eax = self.m.r32(edi.wrapping_add(0x4C));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C528C; continue; }
                pc = 0x5C523F;
                continue;
            }
            0x5C523F => {
                fl_a = self.m.r32(eax.wrapping_add(0x74)); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5C528C; continue; }
                pc = 0x5C5245;
                continue;
            }
            0x5C5245 => {
                fl_a = ebx; fl_b = 0x200;
                if fl_a < fl_b { pc = 0x5C5255; continue; }
                pc = 0x5C524D;
                continue;
            }
            0x5C524D => {
                fl_a = ebx; fl_b = 0x209;
                if fl_a <= fl_b { pc = 0x5C5270; continue; }
                pc = 0x5C5255;
                continue;
            }
            0x5C5255 => {
                fl_a = ebx; fl_b = 0x100;
                if fl_a < fl_b { pc = 0x5C5265; continue; }
                pc = 0x5C525D;
                continue;
            }
            0x5C525D => {
                fl_a = ebx; fl_b = 0x10F;
                if fl_a <= fl_b { pc = 0x5C5270; continue; }
                pc = 0x5C5265;
                continue;
            }
            0x5C5265 => {
                eax = ebx.wrapping_sub(0x281);
                fl_a = eax; fl_b = 0x10;
                if fl_a > fl_b { pc = 0x5C528C; continue; }
                pc = 0x5C5270;
                continue;
            }
            0x5C5270 => {
                ecx = self.m.r32(edi.wrapping_add(0x4C));
                eax = self.m.r32(ecx);
                edx = ebp.wrapping_sub(0x10);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(eax.wrapping_add(0x94));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5284);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C5284); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C5284);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C5685; continue; }
                pc = 0x5C528C;
                continue;
            }
            0x5C528C => {
                eax = self.m.r32(edi);
                ecx = edi;
                let tgt = self.m.r32(eax.wrapping_add(0x28));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5293);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C5293); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C5293);
                ebx = eax;
                ebx = ebx ^ self.m.r32(ebp.wrapping_add(8));
                fl_a = ebx; fl_b = 0;
                { let v = 7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(0x14);
                self.m.w32(ebp.wrapping_add(0x10), (eax));
                ebx = ebx & 0x1FF;
                fl_a = ebx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C52AB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c21bc(&mut r) { self.gen_bt.push(0x5C52AB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C52AB);
                ebx = ebx.wrapping_mul(0xC);
                eax = self.m.r32(ebp.wrapping_add(8));
                let addo = 0x6B01B8;
                ebx = ebx.wrapping_add(0x6B01B8);
                fl_a = ebx; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(ebx);
                self.m.w32(ebp.wrapping_sub(0x18), (ebx));
                if fl_a != fl_b { pc = 0x5C52EC; continue; }
                pc = 0x5C52BE;
                continue;
            }
            0x5C52BE => {
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                eax = ebx;
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(8));
                if fl_a != fl_b { pc = 0x5C52EC; continue; }
                pc = 0x5C52C8;
                continue;
            }
            0x5C52C8 => {
                ebx = self.m.r32(eax.wrapping_add(4));
                ecx = ebp.wrapping_sub(0x14);
                self.m.w32(ebp.wrapping_add(0x10), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C52D6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c21eb(&mut r) { self.gen_bt.push(0x5C52D6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C52D6);
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x5C539E; continue; }
                pc = 0x5C52DE;
                continue;
            }
            0x5C52DE => {
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = 0xC000;
                if fl_a < fl_b { pc = 0x5C532C; continue; }
                pc = 0x5C52E7;
                continue;
            }
            0x5C52E7 => {
                pc = 0x5C5677;
                continue;
            }
            0x5C52EC => {
                eax = self.m.r32(ebp.wrapping_sub(0x18));
                ebx = self.m.r32(ebp.wrapping_add(0x10));
                ecx = self.m.r32(ebp.wrapping_add(8));
                self.m.w32(eax, (ecx));
                self.m.w32(eax.wrapping_add(8), (ebx));
                pc = 0x5C5386;
                continue;
            }
            0x5C52FF => {
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = 0xC000;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a >= fl_b { pc = 0x5C5348; continue; }
                pc = 0x5C530C;
                continue;
            }
            0x5C530C => {
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebx.wrapping_add(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5317);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c199d(&mut r) { self.gen_bt.push(0x5C5317); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C5317);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(ebp.wrapping_add(0x10), (eax));
                if fl_a == 0 { pc = 0x5C537F; continue; }
                pc = 0x5C531E;
                continue;
            }
            0x5C531E => {
                ecx = self.m.r32(ebp.wrapping_sub(0x18));
                self.m.w32(ecx.wrapping_add(4), (eax));
                ecx = ebp.wrapping_sub(0x14);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C532C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c21eb(&mut r) { self.gen_bt.push(0x5C532C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C532C);
                pc = 0x5C532C;
                continue;
            }
            0x5C532C => {
                eax = self.m.r32(ebp.wrapping_add(0x10));
                ebx = self.m.r32(eax.wrapping_add(0x14));
                eax = self.m.r32(eax.wrapping_add(0x10));
                ecx = eax.wrapping_sub(1);
                fl_a = ecx; fl_b = 0x44;
                if fl_a > fl_b { pc = 0x5C5685; continue; }
                pc = 0x5C5341;
                continue;
            }
            0x5C5341 => {
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x5C56A6));
                continue;
            }
            0x5C5348 => {
                eax = self.m.r32(ebp.wrapping_add(0x10));
                eax = self.m.r32(eax.wrapping_add(4));
                { let v = 0xC000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5C5371;
                continue;
            }
            0x5C5356 => {
                eax = self.m.r32(ebx.wrapping_add(0x10));
                ecx = self.m.r32(ebp.wrapping_add(8));
                fl_a = self.m.r32(eax); fl_b = ecx;
                if fl_a == fl_b { pc = 0x5C5669; continue; }
                pc = 0x5C5364;
                continue;
            }
            0x5C5364 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xC000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x18;
                ebx = ebx.wrapping_add(0x18);
                fl_a = ebx; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5C5371;
                continue;
            }
            0x5C5371 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5376);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c199d(&mut r) { self.gen_bt.push(0x5C5376); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C5376);
                ebx = eax;
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a != 0 { pc = 0x5C5356; continue; }
                pc = 0x5C537C;
                continue;
            }
            0x5C537C => {
                ebx = self.m.r32(ebp.wrapping_add(0x10));
                pc = 0x5C537F;
                continue;
            }
            0x5C537F => {
                let tgt = self.m.r32(ebx);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5381);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C5381); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C5381);
                ebx = eax;
                self.m.w32(ebp.wrapping_add(0x10), (ebx));
                pc = 0x5C5386;
                continue;
            }
            0x5C5386 => {
                fl_a = self.m.r32(ebx); fl_b = 0;
                if fl_a != fl_b { pc = 0x5C52FF; continue; }
                pc = 0x5C538F;
                continue;
            }
            0x5C538F => {
                eax = self.m.r32(ebp.wrapping_sub(0x18));
                { let v = (self.m.r32(eax.wrapping_add(4)) & 0); self.m.w32(eax.wrapping_add(4), v); }
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = 0;
                ecx = ebp.wrapping_sub(0x14);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C539E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c21eb(&mut r) { self.gen_bt.push(0x5C539E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C539E);
                pc = 0x5C539E;
                continue;
            }
            0x5C539E => {
                { let v = (self.m.r32(ebp.wrapping_sub(4)) | 0xFFFFFFFF); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                ecx = ebp.wrapping_sub(0x14);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C53AA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c21eb(&mut r) { self.gen_bt.push(0x5C53AA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C53AA);
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C53AC;
                continue;
            }
            0x5C53AC => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C53B1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9619(&mut r) { self.gen_bt.push(0x5C53B1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C53B1);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5C53B4 => {
                eax = (((esi & 0xFFFF) as u16 as i16 as i32) as u32);
                fl_c = (esi >> (16 - 1)) & 1;
                esi = (esi >> (0x10 & 31));
                fl_a = esi; fl_b = 0;
                ecx = (((esi & 0xFFFF) as u16 as i16 as i32) as u32);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5C53BE;
                continue;
            }
            0x5C53BE => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5C567E;
                continue;
            }
            0x5C53C4 => {
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C53CC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ca5fa(&mut r) { self.gen_bt.push(0x5C53CC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C53CC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5C53CD;
                continue;
            }
            0x5C53CD => {
                ecx = edi;
                let tgt = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C53D1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C53D1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C53D1);
                pc = 0x5C5682;
                continue;
            }
            0x5C53D6 => {
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5C53CD;
                continue;
            }
            0x5C53DB => {
                ecx = edi;
                let tgt = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C53DF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C53DF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C53DF);
                pc = 0x5C5682;
                continue;
            }
            0x5C53E4 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C53EA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c353f(&mut r) { self.gen_bt.push(0x5C53EA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C53EA);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5C55F3;
                continue;
            }
            0x5C53F0 => {
                eax = esi;
                fl_c = (eax >> (16 - 1)) & 1;
                eax = (eax >> (0x10 & 31));
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (esi & 0xFFFF);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5402);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c353f(&mut r) { self.gen_bt.push(0x5C5402); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C5402);
                pc = 0x5C5402;
                continue;
            }
            0x5C5402 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5407);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C5407); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C5407);
                pc = 0x5C5682;
                continue;
            }
            0x5C540C => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5415);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c353f(&mut r) { self.gen_bt.push(0x5C5415); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C5415);
                pc = 0x5C53BE;
                continue;
            }
            0x5C5417 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5C53CD;
                continue;
            }
            0x5C541A => {
                ecx = ebp.wrapping_sub(0x28);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5422);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ca1a9(&mut r) { self.gen_bt.push(0x5C5422); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C5422);
                eax = self.m.r32(esi.wrapping_add(4));
                ecx = ebp.wrapping_sub(0x7C);
                self.m.w8(ebp.wrapping_sub(4), (1) as u8);
                self.m.w32(ebp.wrapping_sub(0x24), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5434);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c2205(&mut r) { self.gen_bt.push(0x5C5434); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C5434);
                eax = self.m.r32(esi);
                esi = self.m.r32(esi.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(ebp.wrapping_sub(4), (2) as u8);
                self.m.w32(ebp.wrapping_sub(0x5C), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5446);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c3566(&mut r) { self.gen_bt.push(0x5C5446); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C5446);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C5466; continue; }
                pc = 0x5C544A;
                continue;
            }
            0x5C544A => {
                eax = self.m.r32(edi.wrapping_add(0x4C));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C5463; continue; }
                pc = 0x5C5451;
                continue;
            }
            0x5C5451 => {
                { let v = self.m.r32(ebp.wrapping_sub(0x5C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax.wrapping_add(0x24);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C545C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cdf36(&mut r) { self.gen_bt.push(0x5C545C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C545C);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C5463; continue; }
                pc = 0x5C5460;
                continue;
            }
            0x5C5460 => {
                self.m.w32(ebp.wrapping_sub(0x2C), (eax));
                pc = 0x5C5463;
                continue;
            }
            0x5C5463 => {
                eax = ebp.wrapping_sub(0x7C);
                pc = 0x5C5466;
                continue;
            }
            0x5C5466 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x28);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5470);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C5470); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C5470);
                { let v = (self.m.r32(ebp.wrapping_sub(0x24)) & 0); self.m.w32(ebp.wrapping_sub(0x24), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x24)); fl_b = 0;
                { let v = (self.m.r32(ebp.wrapping_sub(0x5C)) & 0); self.m.w32(ebp.wrapping_sub(0x5C), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x5C)); fl_b = 0;
                ecx = ebp.wrapping_sub(0x7C);
                self.m.w32(ebp.wrapping_sub(0x10), (eax));
                self.m.w8(ebp.wrapping_sub(4), (1) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5487);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c3cd9(&mut r) { self.gen_bt.push(0x5C5487); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C5487);
                pc = 0x5C54AD;
                continue;
            }
            0x5C5489 => {
                ecx = ebp.wrapping_sub(0x28);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5491);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ca1a9(&mut r) { self.gen_bt.push(0x5C5491); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C5491);
                eax = self.m.r32(esi.wrapping_add(4));
                { let v = self.m.r32(esi.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(0x24), (eax));
                eax = ebp.wrapping_sub(0x28);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                self.m.w8(ebp.wrapping_sub(4), (3) as u8);
                let tgt = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C54A6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C54A6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C54A6);
                { let v = (self.m.r32(ebp.wrapping_sub(0x24)) & 0); self.m.w32(ebp.wrapping_sub(0x24), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x24)); fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x10), (eax));
                pc = 0x5C54AD;
                continue;
            }
            0x5C54AD => {
                ecx = ebp.wrapping_sub(0x28);
                self.m.w8(ebp.wrapping_sub(4), (0) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C54B9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ca682(&mut r) { self.gen_bt.push(0x5C54B9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C54B9);
                pc = 0x5C5685;
                continue;
            }
            0x5C54BE => {
                eax = self.m.r32(ebp.wrapping_add(0xC));
                fl_c = (eax >> (16 - 1)) & 1;
                eax = (eax >> (0x10 & 31));
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C54CB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c353f(&mut r) { self.gen_bt.push(0x5C54CB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C54CB);
                pc = 0x5C54CB;
                continue;
            }
            0x5C54CB => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (self.m.r16(ebp.wrapping_add(0xC)) as u32);
                pc = 0x5C5402;
                continue;
            }
            0x5C54D5 => {
                eax = self.m.r32(ebp.wrapping_add(0xC));
                fl_c = (eax >> (16 - 1)) & 1;
                eax = (eax >> (0x10 & 31));
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (self.m.r16(ebp.wrapping_add(0xC)) as u32);
                pc = 0x5C53BE;
                continue;
            }
            0x5C54E5 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C54EB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cdce0(&mut r) { self.gen_bt.push(0x5C54EB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C54EB);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0xC));
                fl_c = (eax >> (16 - 1)) & 1;
                eax = (eax >> (0x10 & 31));
                fl_a = eax; fl_b = 0;
                pc = 0x5C54CB;
                continue;
            }
            0x5C54F4 => {
                ecx = edi;
                let tgt = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C54F8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C54F8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C54F8);
                pc = 0x5C5685;
                continue;
            }
            0x5C54FD => {
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5C5600;
                continue;
            }
            0x5C5505 => {
                eax = self.m.r32(ebp.wrapping_add(0xC));
                fl_c = (eax >> (16 - 1)) & 1;
                eax = (eax >> (0x10 & 31));
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (self.m.r16(ebp.wrapping_add(0xC)) as u32);
                pc = 0x5C55B6;
                continue;
            }
            0x5C5515 => {
                eax = esi;
                fl_c = (eax >> (16 - 1)) & 1;
                eax = (eax >> (0x10 & 31));
                fl_a = eax; fl_b = 0;
                eax = (((eax & 0xFFFF) as u16 as i16 as i32) as u32);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (((esi & 0xFFFF) as u16 as i16 as i32) as u32);
                pc = 0x5C55B6;
                continue;
            }
            0x5C5526 => {
                eax = esi;
                fl_c = (eax >> (16 - 1)) & 1;
                eax = (eax >> (0x10 & 31));
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (esi & 0xFFFF);
                pc = 0x5C561F;
                continue;
            }
            0x5C5534 => {
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C553C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c353f(&mut r) { self.gen_bt.push(0x5C553C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C553C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5543);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c353f(&mut r) { self.gen_bt.push(0x5C5543); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C5543);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edi.wrapping_add(0x20)); fl_b = esi;
                eax = (eax & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                pc = 0x5C5612;
                continue;
            }
            0x5C5551 => {
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5559);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ca5fa(&mut r) { self.gen_bt.push(0x5C5559); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C5559);
                pc = 0x5C558A;
                continue;
            }
            0x5C555B => {
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5563);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cdce0(&mut r) { self.gen_bt.push(0x5C5563); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C5563);
                pc = 0x5C558A;
                continue;
            }
            0x5C5565 => {
                eax = esi;
                fl_c = (eax >> (16 - 1)) & 1;
                eax = (eax >> (0x10 & 31));
                fl_a = eax; fl_b = 0;
                eax = (((eax & 0xFFFF) as u16 as i16 as i32) as u32);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (((esi & 0xFFFF) as u16 as i16 as i32) as u32);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C557A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cdce0(&mut r) { self.gen_bt.push(0x5C557A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C557A);
                pc = 0x5C5612;
                continue;
            }
            0x5C557F => {
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5C5585;
                continue;
            }
            0x5C5584 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5C5585;
                continue;
            }
            0x5C5585 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C558A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c353f(&mut r) { self.gen_bt.push(0x5C558A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C558A);
                pc = 0x5C558A;
                continue;
            }
            0x5C558A => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5C5600;
                continue;
            }
            0x5C558D => {
                eax = esi;
                fl_c = (eax >> (16 - 1)) & 1;
                eax = (eax >> (0x10 & 31));
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (esi & 0xFFFF);
                pc = 0x5C55A2;
                continue;
            }
            0x5C5598 => {
                eax = (((esi & 0xFFFF) as u16 as i16 as i32) as u32);
                fl_c = (esi >> (16 - 1)) & 1;
                esi = (esi >> (0x10 & 31));
                fl_a = esi; fl_b = 0;
                ecx = (((esi & 0xFFFF) as u16 as i16 as i32) as u32);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5C55A2;
                continue;
            }
            0x5C55A2 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C55AB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c353f(&mut r) { self.gen_bt.push(0x5C55AB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C55AB);
                pc = 0x5C5612;
                continue;
            }
            0x5C55AD => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C55B6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c353f(&mut r) { self.gen_bt.push(0x5C55B6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C55B6);
                pc = 0x5C55B6;
                continue;
            }
            0x5C55B6 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5C55F6;
                continue;
            }
            0x5C55B9 => {
                eax = self.m.r32(ebp.wrapping_add(0xC));
                fl_c = (eax >> (16 - 1)) & 1;
                eax = (eax >> (0x10 & 31));
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C55C6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c353f(&mut r) { self.gen_bt.push(0x5C55C6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C55C6);
                pc = 0x5C560D;
                continue;
            }
            0x5C55C8 => {
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                edx = (((ecx & 0xFFFF) as u16 as i16 as i32) as u32);
                fl_c = (ecx >> (16 - 1)) & 1;
                ecx = (ecx >> (0x10 & 31));
                fl_a = ecx; fl_b = 0;
                fl_a = eax; fl_b = 0x2A;
                ecx = (((ecx & 0xFFFF) as u16 as i16 as i32) as u32);
                self.m.w32(ebp.wrapping_add(8), (edx));
                self.m.w32(ebp.wrapping_add(0xC), (ecx));
                if fl_a != fl_b { pc = 0x5C55EE; continue; }
                pc = 0x5C55DF;
                continue;
            }
            0x5C55DF => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C55E5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c353f(&mut r) { self.gen_bt.push(0x5C55E5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C55E5);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5C5623;
                continue;
            }
            0x5C55EE => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5C55F6;
                continue;
            }
            0x5C55F2 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5C55F3;
                continue;
            }
            0x5C55F3 => {
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5C55F6;
                continue;
            }
            0x5C55F6 => {
                ecx = edi;
                let tgt = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C55FA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C55FA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C55FA);
                pc = 0x5C5685;
                continue;
            }
            0x5C55FF => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5C5600;
                continue;
            }
            0x5C5600 => {
                ecx = edi;
                let tgt = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5604);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C5604); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C5604);
                pc = 0x5C5685;
                continue;
            }
            0x5C5606 => {
                eax = self.m.r32(ebp.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (eax >> (16 - 1)) & 1;
                eax = (eax >> (0x10 & 31));
                fl_a = eax; fl_b = 0;
                pc = 0x5C560D;
                continue;
            }
            0x5C560D => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (self.m.r16(ebp.wrapping_add(0xC)) as u32);
                pc = 0x5C5612;
                continue;
            }
            0x5C5612 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5C5623;
                continue;
            }
            0x5C5615 => {
                eax = (((esi & 0xFFFF) as u16 as i16 as i32) as u32);
                fl_c = (esi >> (16 - 1)) & 1;
                esi = (esi >> (0x10 & 31));
                fl_a = esi; fl_b = 0;
                ecx = (((esi & 0xFFFF) as u16 as i16 as i32) as u32);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5C561F;
                continue;
            }
            0x5C561F => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5C5623;
                continue;
            }
            0x5C5623 => {
                ecx = edi;
                let tgt = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5627);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C5627); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C5627);
                pc = 0x5C5685;
                continue;
            }
            0x5C5629 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5631);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C5631); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C5631);
                pc = 0x5C51CC;
                continue;
            }
            0x5C5636 => {
                eax = (((esi & 0xFFFF) as u16 as i16 as i32) as u32);
                fl_c = (esi >> (16 - 1)) & 1;
                esi = (esi >> (0x10 & 31));
                fl_a = esi; fl_b = 0;
                ecx = (((esi & 0xFFFF) as u16 as i16 as i32) as u32);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0xC));
                fl_c = (eax >> (16 - 1)) & 1;
                eax = (eax >> (0x10 & 31));
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (self.m.r16(ebp.wrapping_add(0xC)) as u32);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5651);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C5651); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C5651);
                self.m.w32(ebp.wrapping_sub(0x10), (eax));
                pc = 0x5C51FA;
                continue;
            }
            0x5C5659 => {
                ecx = edi;
                let tgt = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C565D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C565D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C565D);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x10), (eax));
                if fl_a == 0 { pc = 0x5C5685; continue; }
                pc = 0x5C5664;
                continue;
            }
            0x5C5664 => {
                pc = 0x5C539E;
                continue;
            }
            0x5C5669 => {
                eax = self.m.r32(ebp.wrapping_sub(0x18));
                ecx = ebp.wrapping_sub(0x14);
                self.m.w32(eax.wrapping_add(4), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5677);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c21eb(&mut r) { self.gen_bt.push(0x5C5677); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C5677);
                pc = 0x5C5677;
                continue;
            }
            0x5C5677 => {
                ebx = self.m.r32(ebx.wrapping_add(0x14));
                pc = 0x5C567A;
                continue;
            }
            0x5C567A => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5C567E;
                continue;
            }
            0x5C567E => {
                ecx = edi;
                let tgt = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5682);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C5682); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C5682);
                pc = 0x5C5682;
                continue;
            }
            0x5C5682 => {
                self.m.w32(ebp.wrapping_sub(0x10), (eax));
                pc = 0x5C5685;
                continue;
            }
            0x5C5685 => {
                eax = self.m.r32(ebp.wrapping_add(0x14));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C5691; continue; }
                pc = 0x5C568C;
                continue;
            }
            0x5C568C => {
                ecx = self.m.r32(ebp.wrapping_sub(0x10));
                self.m.w32(eax, (ecx));
                pc = 0x5C5691;
                continue;
            }
            0x5C5691 => {
                { let v = (self.m.r32(ebp.wrapping_sub(4)) | 0xFFFFFFFF); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                ecx = ebp.wrapping_sub(0x14);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C569D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c21eb(&mut r) { self.gen_bt.push(0x5C569D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C518E, 0x5C569D);
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x5C53AC;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c58cb (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c58cb(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C58CB, 0);
        let mut pc = 0x5C58CBu32;
        loop {
            match pc {
            0x5C58CB => {
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x6094BB;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C58D7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d95ad(&mut r) { self.gen_bt.push(0x5C58D7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C58CB, 0x5C58D7);
                esi = self.m.r32(ebp.wrapping_add(8));
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi; fl_b = edi;
                if fl_a != fl_b { pc = 0x5C58E7; continue; }
                pc = 0x5C58E0;
                continue;
            }
            0x5C58E0 => {
                eax = 0x80004003;
                pc = 0x5C5935;
                continue;
            }
            0x5C58E7 => {
                { let v = 0x18; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi, (edi));
                self.m.w32(ebp.wrapping_sub(0x14), (0x8007000E));
                self.m.w32(ebp.wrapping_sub(4), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C58FA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ab8(&mut r) { self.gen_bt.push(0x5C58FA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C58CB, 0x5C58FA);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = eax;
                self.m.w32(ebp.wrapping_sub(0x1C), (ecx));
                fl_a = ecx; fl_b = edi;
                self.m.w8(ebp.wrapping_sub(4), (1) as u8);
                if fl_a == fl_b { pc = 0x5C5910; continue; }
                pc = 0x5C5908;
                continue;
            }
            0x5C5908 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C590E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c494e(&mut r) { self.gen_bt.push(0x5C590E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C58CB, 0x5C590E);
                pc = 0x5C5929;
                continue;
            }
            0x5C5910 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C5929;
                continue;
            }
            0x5C5929 => {
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x5C5930; continue; }
                pc = 0x5C592D;
                continue;
            }
            0x5C592D => {
                self.m.w32(ebp.wrapping_sub(0x14), (edi));
                pc = 0x5C5930;
                continue;
            }
            0x5C5930 => {
                self.m.w32(esi, (eax));
                eax = self.m.r32(ebp.wrapping_sub(0x14));
                pc = 0x5C5935;
                continue;
            }
            0x5C5935 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C593A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9619(&mut r) { self.gen_bt.push(0x5C593A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C58CB, 0x5C593A);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c593d (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c593d(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C593D, 0);
        let mut pc = 0x5C593Du32;
        loop {
            match pc {
            0x5C593D => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x200;
                esp = esp.wrapping_sub(0x200);
                ebp = esp.wrapping_sub(4);
                eax = self.m.r32(0x696330);
                eax = eax ^ ebp;
                fl_a = eax; fl_b = 0;
                self.m.w32(ebp.wrapping_add(0x200), (eax));
                { let v = 0xC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x6094DE;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5961);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d95ad(&mut r) { self.gen_bt.push(0x5C5961); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C593D, 0x5C5961);
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C596A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x5C596A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C593D, 0x5C596A);
                ecx = self.m.r32(eax.wrapping_add(4));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5972);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c691c(&mut r) { self.gen_bt.push(0x5C5972); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C593D, 0x5C5972);
                ecx = self.m.r32(ebp.wrapping_sub(0xC));
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(ebp.wrapping_add(0x200));
                ecx = ecx ^ ebp;
                fl_a = ecx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C598D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d956b(&mut r) { self.gen_bt.push(0x5C598D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C593D, 0x5C598D);
                let addo = 0x204;
                ebp = ebp.wrapping_add(0x204);
                fl_a = ebp; fl_b = addo;
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c5a2d (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c5a2d(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C5A2D, 0);
        let mut pc = 0x5C5A2Du32;
        loop {
            match pc {
            0x5C5A2D => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x60950E;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5A39);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d957a(&mut r) { self.gen_bt.push(0x5C5A39); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5A2D, 0x5C5A39);
                edi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5A40);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x5C5A40); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5A2D, 0x5C5A40);
                esi = self.m.r32(eax.wrapping_add(4));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5A48);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x5C5A48); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5A2D, 0x5C5A48);
                ecx = self.m.r32(eax.wrapping_add(4));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5A50);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c6907(&mut r) { self.gen_bt.push(0x5C5A50); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5A2D, 0x5C5A50);
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5A5B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c5112(&mut r) { self.gen_bt.push(0x5C5A5B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5A2D, 0x5C5A5B);
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5A62);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c484c(&mut r) { self.gen_bt.push(0x5C5A62); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5A2D, 0x5C5A62);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C5A6B; continue; }
                pc = 0x5C5A66;
                continue;
            }
            0x5C5A66 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5A6B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0be1(&mut r) { self.gen_bt.push(0x5C5A6B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5A2D, 0x5C5A6B);
                pc = 0x5C5A6B;
                continue;
            }
            0x5C5A6B => {
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi.wrapping_add(0x64)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(eax.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A4C0);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5A7D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C5A7D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5A2D, 0x5C5A7D);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C5A8E; continue; }
                pc = 0x5C5A81;
                continue;
            }
            0x5C5A81 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xF107; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5A8E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c9c49(&mut r) { self.gen_bt.push(0x5C5A8E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5A2D, 0x5C5A8E);
                pc = 0x5C5A8E;
                continue;
            }
            0x5C5A8E => {
                { let v = (self.m.r32(ebp.wrapping_sub(4)) | 0xFFFFFFFF); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                ecx = ebp.wrapping_add(0xB);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5A9A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c593d(&mut r) { self.gen_bt.push(0x5C5A9A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5A2D, 0x5C5A9A);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5A9F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9619(&mut r) { self.gen_bt.push(0x5C5A9F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5A2D, 0x5C5A9F);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c5aa2 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c5aa2(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C5AA2, 0);
        let mut pc = 0x5C5AA2u32;
        loop {
            match pc {
            0x5C5AA2 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x60950E;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5AAE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d957a(&mut r) { self.gen_bt.push(0x5C5AAE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5AA2, 0x5C5AAE);
                edi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5AB5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x5C5AB5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5AA2, 0x5C5AB5);
                esi = self.m.r32(eax.wrapping_add(4));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5ABD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x5C5ABD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5AA2, 0x5C5ABD);
                ecx = self.m.r32(eax.wrapping_add(4));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5AC5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c6907(&mut r) { self.gen_bt.push(0x5C5AC5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5AA2, 0x5C5AC5);
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5AD0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c5112(&mut r) { self.gen_bt.push(0x5C5AD0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5AA2, 0x5C5AD0);
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5AD7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c484c(&mut r) { self.gen_bt.push(0x5C5AD7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5AA2, 0x5C5AD7);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C5AE0; continue; }
                pc = 0x5C5ADB;
                continue;
            }
            0x5C5ADB => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5AE0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0be1(&mut r) { self.gen_bt.push(0x5C5AE0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5AA2, 0x5C5AE0);
                pc = 0x5C5AE0;
                continue;
            }
            0x5C5AE0 => {
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi.wrapping_add(0x64)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(eax.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5AF1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c466f(&mut r) { self.gen_bt.push(0x5C5AF1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5AA2, 0x5C5AF1);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C5B02; continue; }
                pc = 0x5C5AF5;
                continue;
            }
            0x5C5AF5 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xF107; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5B02);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c9c49(&mut r) { self.gen_bt.push(0x5C5B02); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5AA2, 0x5C5B02);
                pc = 0x5C5B02;
                continue;
            }
            0x5C5B02 => {
                { let v = (self.m.r32(ebp.wrapping_sub(4)) | 0xFFFFFFFF); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                ecx = ebp.wrapping_add(0xB);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5B0E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c593d(&mut r) { self.gen_bt.push(0x5C5B0E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5AA2, 0x5C5B0E);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5B13);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9619(&mut r) { self.gen_bt.push(0x5C5B13); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5AA2, 0x5C5B13);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c5b1c (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c5b1c(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C5B1C, 0);
        let mut pc = 0x5C5B1Cu32;
        loop {
            match pc {
            0x5C57BA => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                eax = self.m.r32(ebp.wrapping_add(8));
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                edx = 0x111;
                fl_a = eax; fl_b = edx;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a > fl_b { pc = 0x5C5839; continue; }
                pc = 0x5C57CD;
                continue;
            }
            0x5C57CD => {
                if fl_a == fl_b { pc = 0x5C5811; continue; }
                pc = 0x5C57CF;
                continue;
            }
            0x5C57CF => {
                fl_a = eax; fl_b = 0x2B;
                if fl_a < fl_b { pc = 0x5C5864; continue; }
                pc = 0x5C57D8;
                continue;
            }
            0x5C57D8 => {
                fl_a = eax; fl_b = 0x2F;
                if fl_a <= fl_b { pc = 0x5C584E; continue; }
                pc = 0x5C57DD;
                continue;
            }
            0x5C57DD => {
                fl_a = eax; fl_b = 0x39;
                if fl_a == fl_b { pc = 0x5C584E; continue; }
                pc = 0x5C57E2;
                continue;
            }
            0x5C57E2 => {
                fl_a = eax; fl_b = 0x4E;
                if fl_a != fl_b { pc = 0x5C5864; continue; }
                pc = 0x5C57E7;
                continue;
            }
            0x5C57E7 => {
                esi = self.m.r32(ebp.wrapping_add(0x14));
                eax = self.m.r32(ebp.wrapping_add(0x10));
                edx = self.m.r32(eax.wrapping_add(8));
                self.m.w32(ebp.wrapping_sub(8), (esi));
                self.m.w32(ebp.wrapping_sub(4), (eax));
                esi = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (edx & 0xFFFF);
                eax = eax | 0xBC4E0000;
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C580C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c6710(&mut r) { self.gen_bt.push(0x5C580C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5B1C, 0x5C580C);
                pc = 0x5C589A;
                continue;
            }
            0x5C5811 => {
                eax = self.m.r32(ebp.wrapping_add(0xC));
                esi = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (eax >> (16 - 1)) & 1;
                eax = (eax >> (0x10 & 31));
                fl_a = eax; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = eax | 0xBD110000;
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5827);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c6710(&mut r) { self.gen_bt.push(0x5C5827); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5B1C, 0x5C5827);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C5898; continue; }
                pc = 0x5C582B;
                continue;
            }
            0x5C582B => {
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                fl_a = ecx; fl_b = esi;
                if fl_a == fl_b { pc = 0x5C589A; continue; }
                pc = 0x5C5835;
                continue;
            }
            0x5C5835 => {
                self.m.w32(ecx, (eax));
                pc = 0x5C589A;
                continue;
            }
            0x5C5839 => {
                fl_a = eax; fl_b = 0x114;
                if fl_a < fl_b { pc = 0x5C5864; continue; }
                pc = 0x5C5840;
                continue;
            }
            0x5C5840 => {
                fl_a = eax; fl_b = 0x115;
                if fl_a <= fl_b { pc = 0x5C584E; continue; }
                pc = 0x5C5847;
                continue;
            }
            0x5C5847 => {
                fl_a = eax; fl_b = 0x210;
                if fl_a != fl_b { pc = 0x5C5864; continue; }
                pc = 0x5C584E;
                continue;
            }
            0x5C584E => {
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0xBC00;
                eax = eax.wrapping_add(0xBC00);
                fl_a = eax; fl_b = addo;
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5862);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c518e(&mut r) { self.gen_bt.push(0x5C5862); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5B1C, 0x5C5862);
                pc = 0x5C589A;
                continue;
            }
            0x5C5864 => {
                edx = eax.wrapping_sub(0x132);
                fl_a = edx; fl_b = 6;
                if fl_a > fl_b { pc = 0x5C5898; continue; }
                pc = 0x5C586F;
                continue;
            }
            0x5C586F => {
                edx = self.m.r32(ebp.wrapping_add(0xC));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_add(0x14));
                let addo = 0xFFFFFECE;
                eax = eax.wrapping_add(0xFFFFFECE);
                fl_a = eax; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(4), (eax));
                eax = ebp.wrapping_sub(0xC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xBC19; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(8), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5893);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c518e(&mut r) { self.gen_bt.push(0x5C5893); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5B1C, 0x5C5893);
                fl_a = self.m.r32(edi); fl_b = esi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a != fl_b { pc = 0x5C589A; continue; }
                pc = 0x5C5898;
                continue;
            }
            0x5C5898 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C589A;
                continue;
            }
            0x5C589A => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5C5B1C => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = self.m.r32(ecx.wrapping_add(0x50)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5C5B61; continue; }
                pc = 0x5C5B25;
                continue;
            }
            0x5C5B25 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(8));
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(0x2000);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ecx.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A65C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5B3F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C5B3F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5B1C, 0x5C5B3F);
                let addo = 0xFFFFFECE;
                esi = esi.wrapping_add(0xFFFFFECE);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = 6;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a > fl_b { pc = 0x5C5B53; continue; }
                pc = 0x5C5B4B;
                continue;
            }
            0x5C5B4B => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C5B53; continue; }
                pc = 0x5C5B4F;
                continue;
            }
            0x5C5B4F => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5C5B53 => {
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5C5B5C; continue; }
                pc = 0x5C5B5A;
                continue;
            }
            0x5C5B5A => {
                self.m.w32(ecx, (eax));
                pc = 0x5C5B5C;
                continue;
            }
            0x5C5B5C => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x5C5B4F;
                continue;
            }
            0x5C5B61 => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5C57BA;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c5b67 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c5b67(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C5B67, 0);
        let mut pc = 0x5C5B67u32;
        loop {
            match pc {
            0x5C5B67 => {
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x609531;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5B73);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d957a(&mut r) { self.gen_bt.push(0x5C5B73); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5B67, 0x5C5B73);
                esi = ecx;
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = 0xFFFFFFFC;
                edi = 0x80004005;
                if fl_a != fl_b { pc = 0x5C5C1C; continue; }
                pc = 0x5C5B84;
                continue;
            }
            0x5C5B84 => {
                eax = self.m.r32(esi);
                let tgt = self.m.r32(eax.wrapping_add(0x88));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5B8C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C5B8C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5B67, 0x5C5B8C);
                edi = eax;
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x5C5C1C; continue; }
                pc = 0x5C5B96;
                continue;
            }
            0x5C5B96 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C5C07; continue; }
                pc = 0x5C5B9D;
                continue;
            }
            0x5C5B9D => {
                eax = ebp.wrapping_sub(0x10);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5BA6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c58cb(&mut r) { self.gen_bt.push(0x5C5BA6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5B67, 0x5C5BA6);
                edi = eax;
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x5C5C1C; continue; }
                pc = 0x5C5BAC;
                continue;
            }
            0x5C5BAC => {
                { let v = (self.m.r32(ebp.wrapping_add(0xC)) & 0); self.m.w32(ebp.wrapping_add(0xC), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = 0;
                eax = self.m.r32(ebp.wrapping_sub(0x10));
                ecx = self.m.r32(eax);
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                edx = ebp.wrapping_add(0xC);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x61C7EC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(ecx);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5BC5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C5BC5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5B67, 0x5C5BC5);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x5C5BF2; continue; }
                pc = 0x5C5BC9;
                continue;
            }
            0x5C5BC9 => {
                eax = self.m.r32(ebp.wrapping_add(0xC));
                edx = esi.wrapping_add(0x34);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esi.wrapping_add(0x30);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x2C), (eax));
                ecx = self.m.r32(eax);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(ecx.wrapping_add(0xC));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5BDD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C5BDD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5B67, 0x5C5BDD);
                { let v = self.m.r32(esi.wrapping_add(0x2C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x61C7DC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5BED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_60504c(&mut r) { self.gen_bt.push(0x5C5BED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5B67, 0x5C5BED);
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                self.m.w32(ecx, (eax));
                pc = 0x5C5BF2;
                continue;
            }
            0x5C5BF2 => {
                eax = self.m.r32(ebp.wrapping_add(0xC));
                { let v = (self.m.r32(ebp.wrapping_sub(4)) | 0xFFFFFFFF); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C5C1C; continue; }
                pc = 0x5C5BFF;
                continue;
            }
            0x5C5BFF => {
                ecx = self.m.r32(eax);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(ecx.wrapping_add(8));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5C05);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C5C05); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5B67, 0x5C5C05);
                pc = 0x5C5C1C;
                continue;
            }
            0x5C5C07 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x61C7DC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5C15);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_60504c(&mut r) { self.gen_bt.push(0x5C5C15); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5B67, 0x5C5C15);
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                self.m.w32(ecx, (eax));
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C5C1C;
                continue;
            }
            0x5C5C1C => {
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5C23);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9619(&mut r) { self.gen_bt.push(0x5C5C23); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5B67, 0x5C5C23);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c5c26 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c5c26(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C5C26, 0);
        let mut pc = 0x5C5C26u32;
        loop {
            match pc {
            0x5C5C26 => {
                { let v = 0x30; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x60954C;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5C32);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d95ad(&mut r) { self.gen_bt.push(0x5C5C32); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5C26, 0x5C5C32);
                esi = self.m.r32(ebp.wrapping_add(8));
                eax = ebp.wrapping_sub(0x38);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi.wrapping_add(0x24)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5C44);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c1e7e(&mut r) { self.gen_bt.push(0x5C5C44); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5C26, 0x5C5C44);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C5C98; continue; }
                pc = 0x5C5C4B;
                continue;
            }
            0x5C5C4B => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5C51);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c1deb(&mut r) { self.gen_bt.push(0x5C5C51); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5C26, 0x5C5C51);
                fl_a = (((eax & 0xFFFF) & (eax & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a != 0 { pc = 0x5C5C5B; continue; }
                pc = 0x5C5C57;
                continue;
            }
            0x5C5C57 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C5C9B;
                continue;
            }
            0x5C5C5B => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5C60);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x5C5C60); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5C26, 0x5C5C60);
                fl_a = (((self.m.r8(eax.wrapping_add(0x14)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5C5C98; continue; }
                pc = 0x5C5C66;
                continue;
            }
            0x5C5C66 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5C6D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cddd3(&mut r) { self.gen_bt.push(0x5C5C6D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5C26, 0x5C5C6D);
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5C76);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x5C5C76); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5C26, 0x5C5C76);
                ecx = self.m.r32(esi.wrapping_add(0x24));
                esi = eax.wrapping_add(0x34);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5C84);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_444f50(&mut r) { self.gen_bt.push(0x5C5C84); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5C26, 0x5C5C84);
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5C8D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_40f9c0(&mut r) { self.gen_bt.push(0x5C5C8D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5C26, 0x5C5C8D);
                { let v = (self.m.r32(ebp.wrapping_sub(4)) | 0xFFFFFFFF); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5C98);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cde40(&mut r) { self.gen_bt.push(0x5C5C98); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5C26, 0x5C5C98);
                pc = 0x5C5C98;
                continue;
            }
            0x5C5C98 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x5C5C9B;
                continue;
            }
            0x5C5C9B => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5CA0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9619(&mut r) { self.gen_bt.push(0x5C5CA0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5C26, 0x5C5CA0);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c5db7 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c5db7(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C5DB7, 0);
        let mut pc = 0x5C5DB7u32;
        loop {
            match pc {
            0x5C5DB7 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x34;
                esp = esp.wrapping_sub(0x34);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(8));
                fl_a = esi & esi; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                self.m.w32(ebp.wrapping_sub(8), (edi));
                self.m.w32(ebp.wrapping_sub(4), (1));
                if fl_a == 0 { pc = 0x5C5EB0; continue; }
                pc = 0x5C5DD6;
                continue;
            }
            0x5C5DD6 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(0x61A4C4);
                pc = 0x5C5DDD;
                continue;
            }
            0x5C5DDD => {
                eax = (self.m.r16(esi) as u32);
                fl_a = (((eax & 0xFFFF) & (eax & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5C5EA9; continue; }
                pc = 0x5C5DE9;
                continue;
            }
            0x5C5DE9 => {
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                ecx = (eax & 0xFFFF);
                eax = (self.m.r16(esi) as u32);
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                edx = self.m.r32(esi);
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                fl_a = (((eax & 0xFFFF)) & 0xFFFF); fl_b = ((0x1234) & 0xFFFF);
                self.m.w32(ebp.wrapping_sub(0xC), (ecx));
                self.m.w32(ebp.wrapping_sub(0x10), (edx));
                if fl_a == fl_b { pc = 0x5C5E22; continue; }
                pc = 0x5C5E04;
                continue;
            }
            0x5C5E04 => {
                fl_a = (((eax & 0xFFFF)) & 0xFFFF); fl_b = ((0x401) & 0xFFFF);
                if fl_a != fl_b { pc = 0x5C5E11; continue; }
                pc = 0x5C5E0A;
                continue;
            }
            0x5C5E0A => {
                eax = 0x180;
                pc = 0x5C5E83;
                continue;
            }
            0x5C5E11 => {
                fl_a = (((eax & 0xFFFF)) & 0xFFFF); fl_b = ((0x403) & 0xFFFF);
                if fl_a != fl_b { pc = 0x5C5E1C; continue; }
                pc = 0x5C5E17;
                continue;
            }
            0x5C5E17 => {
                eax = 0x143;
                pc = 0x5C5E1C;
                continue;
            }
            0x5C5E1C => {
                fl_a = (((eax & 0xFFFF)) & 0xFFFF); fl_b = ((0x401) & 0xFFFF);
                if fl_a != fl_b { pc = 0x5C5E77; continue; }
                pc = 0x5C5E22;
                continue;
            }
            0x5C5E22 => {
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = ebp.wrapping_sub(0x30);
                while ecx != 0 { self.m.w32(edi, eax); edi = edi.wrapping_add(4); ecx -= 1; }
                { let v = (self.m.r32(ebp.wrapping_sub(0x30)) | 0xFFFFFFFF); self.m.w32(ebp.wrapping_sub(0x30), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x30)); fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_add(8);
                self.m.w32(ebp.wrapping_sub(0x34), (1));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5E40);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4019f0(&mut r) { self.gen_bt.push(0x5C5E40); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5DB7, 0x5C5E40);
                eax = self.m.r32(ebp.wrapping_add(8));
                self.m.w32(ebp.wrapping_sub(0x2C), (eax));
                eax = ebp.wrapping_sub(0x34);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (self.m.r16(ebp.wrapping_sub(0xC)) as u32);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x401; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_sub(8));
                { let v = self.m.r32(eax.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5E5E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C5E5E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5DB7, 0x5C5E5E);
                fl_a = eax; fl_b = 0xFFFFFFFF;
                if fl_a != fl_b { pc = 0x5C5E67; continue; }
                pc = 0x5C5E63;
                continue;
            }
            0x5C5E63 => {
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                pc = 0x5C5E67;
                continue;
            }
            0x5C5E67 => {
                ecx = self.m.r32(ebp.wrapping_add(8));
                let addo = 0xFFFFFFF0;
                ecx = ecx.wrapping_add(0xFFFFFFF0);
                fl_a = ecx; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5E72);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401370(&mut r) { self.gen_bt.push(0x5C5E72); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5DB7, 0x5C5E72);
                edi = self.m.r32(ebp.wrapping_sub(8));
                pc = 0x5C5E9C;
                continue;
            }
            0x5C5E77 => {
                fl_a = (((eax & 0xFFFF)) & 0xFFFF); fl_b = ((0x180) & 0xFFFF);
                if fl_a == fl_b { pc = 0x5C5E83; continue; }
                pc = 0x5C5E7D;
                continue;
            }
            0x5C5E7D => {
                fl_a = (((eax & 0xFFFF)) & 0xFFFF); fl_b = ((0x143) & 0xFFFF);
                if fl_a != fl_b { pc = 0x5C5E9C; continue; }
                pc = 0x5C5E83;
                continue;
            }
            0x5C5E83 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (eax & 0xFFFF);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (ecx & 0xFFFF);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(edi.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5E93);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C5E93); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5DB7, 0x5C5E93);
                fl_a = eax; fl_b = 0xFFFFFFFF;
                if fl_a != fl_b { pc = 0x5C5E9C; continue; }
                pc = 0x5C5E98;
                continue;
            }
            0x5C5E98 => {
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                pc = 0x5C5E9C;
                continue;
            }
            0x5C5E9C => {
                let addo = self.m.r32(ebp.wrapping_sub(0x10));
                esi = esi.wrapping_add(self.m.r32(ebp.wrapping_sub(0x10)));
                fl_a = esi; fl_b = addo;
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5C5DDD; continue; }
                pc = 0x5C5EA9;
                continue;
            }
            0x5C5EA9 => {
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == fl_b { pc = 0x5C5EC3; continue; }
                pc = 0x5C5EB0;
                continue;
            }
            0x5C5EB0 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x364; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(edi.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5EC3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c3e7c(&mut r) { self.gen_bt.push(0x5C5EC3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5DB7, 0x5C5EC3);
                pc = 0x5C5EC3;
                continue;
            }
            0x5C5EC3 => {
                eax = self.m.r32(ebp.wrapping_sub(4));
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

    /// WA 0x5c5ecc (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c5ecc(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C5ECC, 0);
        let mut pc = 0x5C5ECCu32;
        loop {
            match pc {
            0x5C5ECC => {
                eax = self.m.r32(esp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x24), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5EDE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x5C5EDE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5ECC, 0x5C5EDE);
                ecx = (self.m.r16(esp.wrapping_add(0x14)) as u32);
                eax = self.m.r32(eax.wrapping_add(0xC));
                edi = self.m.r32(0x61A538);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5EF0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C5EF0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5ECC, 0x5C5EF0);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x14), (eax));
                if fl_a != 0 { pc = 0x5C5F02; continue; }
                pc = 0x5C5EF7;
                continue;
            }
            0x5C5EF7 => {
                { let v = 0x7F00; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5EFF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C5EFF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5ECC, 0x5C5EFF);
                self.m.w32(esi.wrapping_add(0x14), (eax));
                pc = 0x5C5F02;
                continue;
            }
            0x5C5F02 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5F08);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c5c26(&mut r) { self.gen_bt.push(0x5C5F08); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5ECC, 0x5C5F08);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x5c5f0d (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c5f0d(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C5F0D, 0);
        let mut pc = 0x5C5F0Du32;
        loop {
            match pc {
            0x5C5F0D => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x34;
                esp = esp.wrapping_sub(0x34);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5F18);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x5C5F18); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5F0D, 0x5C5F18);
                self.m.w32(ebp.wrapping_sub(4), (eax));
                eax = self.m.r32(eax.wrapping_add(0x18));
                eax = !eax;
                { let v = (self.m.r32(ebp.wrapping_add(8)) & eax); self.m.w32(ebp.wrapping_add(8), v); }
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = 0;
                if fl_a != 0 { pc = 0x5C5F2D; continue; }
                pc = 0x5C5F25;
                continue;
            }
            0x5C5F25 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x5C61DC;
                continue;
            }
            0x5C5F2D => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x28; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                eax = ebp.wrapping_sub(0x34);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5F40);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5C5F40); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5F0D, 0x5C5F40);
                eax = self.m.r32(0x61A438);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(ebp.wrapping_sub(0x30), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5F50);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x5C5F50); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5F0D, 0x5C5F50);
                fl_a = (((self.m.r8(ebp.wrapping_add(8)) as u32) & 1) & 0xFF); fl_b = 0;
                eax = self.m.r32(eax.wrapping_add(8));
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(0x24), (eax));
                eax = self.m.r32(0x6B1D88);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp.wrapping_sub(0x1C), (eax));
                self.m.w32(ebp.wrapping_sub(0xC), (ebx));
                if fl_a == 0 { pc = 0x5C5F86; continue; }
                pc = 0x5C5F6A;
                continue;
            }
            0x5C5F6A => {
                eax = ebp.wrapping_sub(0x34);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(0x34), (0xB));
                self.m.w32(ebp.wrapping_sub(0x10), (0x61C32C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5F81);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c5c26(&mut r) { self.gen_bt.push(0x5C5F81); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5F0D, 0x5C5F81);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C5F86; continue; }
                pc = 0x5C5F85;
                continue;
            }
            0x5C5F85 => {
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                pc = 0x5C5F86;
                continue;
            }
            0x5C5F86 => {
                fl_a = (((self.m.r8(ebp.wrapping_add(8)) as u32) & 0x20) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5C5FAA; continue; }
                pc = 0x5C5F8C;
                continue;
            }
            0x5C5F8C => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x34)) | 0x8B); self.m.w32(ebp.wrapping_sub(0x34), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x34)); fl_b = 0;
                eax = ebp.wrapping_sub(0x34);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(0x10), (0x61C370));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5FA3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c5c26(&mut r) { self.gen_bt.push(0x5C5FA3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5F0D, 0x5C5FA3);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C5FAA; continue; }
                pc = 0x5C5FA7;
                continue;
            }
            0x5C5FA7 => {
                esi = esi | 0x20;
                fl_a = esi; fl_b = 0;
                pc = 0x5C5FAA;
                continue;
            }
            0x5C5FAA => {
                fl_a = (((self.m.r8(ebp.wrapping_add(8)) as u32) & 2) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5C5FD1; continue; }
                pc = 0x5C5FB0;
                continue;
            }
            0x5C5FB0 => {
                eax = ebp.wrapping_sub(0x34);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(0x34), (edi));
                self.m.w32(ebp.wrapping_sub(0x10), (0x61C338));
                self.m.w32(ebp.wrapping_sub(0x18), (0x10));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5FCA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c5c26(&mut r) { self.gen_bt.push(0x5C5FCA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5F0D, 0x5C5FCA);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C5FD1; continue; }
                pc = 0x5C5FCE;
                continue;
            }
            0x5C5FCE => {
                esi = esi | 2;
                fl_a = esi; fl_b = 0;
                pc = 0x5C5FD1;
                continue;
            }
            0x5C5FD1 => {
                fl_a = (((self.m.r8(ebp.wrapping_add(8)) as u32) & 4) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5C5FF7; continue; }
                pc = 0x5C5FD7;
                continue;
            }
            0x5C5FD7 => {
                { let v = 0x7A01; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x61C34C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x34);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(0x34), (ebx));
                self.m.w32(ebp.wrapping_sub(0x18), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C5FF0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c5ecc(&mut r) { self.gen_bt.push(0x5C5FF0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5F0D, 0x5C5FF0);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C5FF7; continue; }
                pc = 0x5C5FF4;
                continue;
            }
            0x5C5FF4 => {
                esi = esi | 4;
                fl_a = esi; fl_b = 0;
                pc = 0x5C5FF7;
                continue;
            }
            0x5C5FF7 => {
                fl_a = (((self.m.r8(ebp.wrapping_add(8)) as u32) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5C6023; continue; }
                pc = 0x5C5FFC;
                continue;
            }
            0x5C5FFC => {
                { let v = 0x7A02; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x61C35C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x34);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(0x34), (0xB));
                self.m.w32(ebp.wrapping_sub(0x18), (6));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C601D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c5ecc(&mut r) { self.gen_bt.push(0x5C601D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5F0D, 0x5C601D);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C6023; continue; }
                pc = 0x5C6021;
                continue;
            }
            0x5C6021 => {
                esi = esi | ebx;
                fl_a = esi; fl_b = 0;
                pc = 0x5C6023;
                continue;
            }
            0x5C6023 => {
                fl_a = (((self.m.r8(ebp.wrapping_add(8)) as u32) & 0x10) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5C6047; continue; }
                pc = 0x5C6029;
                continue;
            }
            0x5C6029 => {
                { let v = 0x3FC0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0xC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(8), (0xFF));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C603E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c3ab3(&mut r) { self.gen_bt.push(0x5C603E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5F0D, 0x5C603E);
                esi = esi | eax;
                fl_a = esi; fl_b = 0;
                { let v = (self.m.r32(ebp.wrapping_add(8)) & 0xFFFFC03F); self.m.w32(ebp.wrapping_add(8), v); }
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = 0;
                pc = 0x5C6047;
                continue;
            }
            0x5C6047 => {
                fl_a = (((self.m.r8(ebp.wrapping_add(8)) as u32) & 0x40) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5C6061; continue; }
                pc = 0x5C604D;
                continue;
            }
            0x5C604D => {
                { let v = 0x40; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0xC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(8), (0x10));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C605F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c3ab3(&mut r) { self.gen_bt.push(0x5C605F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5F0D, 0x5C605F);
                esi = esi | eax;
                fl_a = esi; fl_b = 0;
                pc = 0x5C6061;
                continue;
            }
            0x5C6061 => {
                fl_a = (((self.m.r8(ebp.wrapping_add(8)) as u32) & 0x80) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5C607E; continue; }
                pc = 0x5C6067;
                continue;
            }
            0x5C6067 => {
                { let v = 0x80; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0xC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(8), (2));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C607C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c3ab3(&mut r) { self.gen_bt.push(0x5C607C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5F0D, 0x5C607C);
                esi = esi | eax;
                fl_a = esi; fl_b = 0;
                pc = 0x5C607E;
                continue;
            }
            0x5C607E => {
                eax = 0x100;
                fl_a = self.m.r32(ebp.wrapping_add(8)) & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C6097; continue; }
                pc = 0x5C6088;
                continue;
            }
            0x5C6088 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0xC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(8), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C6095);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c3ab3(&mut r) { self.gen_bt.push(0x5C6095); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5F0D, 0x5C6095);
                esi = esi | eax;
                fl_a = esi; fl_b = 0;
                pc = 0x5C6097;
                continue;
            }
            0x5C6097 => {
                eax = 0x200;
                fl_a = self.m.r32(ebp.wrapping_add(8)) & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C60B4; continue; }
                pc = 0x5C60A1;
                continue;
            }
            0x5C60A1 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0xC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(8), (0x20));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C60B2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c3ab3(&mut r) { self.gen_bt.push(0x5C60B2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5F0D, 0x5C60B2);
                esi = esi | eax;
                fl_a = esi; fl_b = 0;
                pc = 0x5C60B4;
                continue;
            }
            0x5C60B4 => {
                ebx = 0x400;
                fl_a = self.m.r32(ebp.wrapping_add(8)) & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x5C60D1; continue; }
                pc = 0x5C60BE;
                continue;
            }
            0x5C60BE => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0xC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(8), (1));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C60CF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c3ab3(&mut r) { self.gen_bt.push(0x5C60CF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5F0D, 0x5C60CF);
                esi = esi | eax;
                fl_a = esi; fl_b = 0;
                pc = 0x5C60D1;
                continue;
            }
            0x5C60D1 => {
                edi = 0x800;
                fl_a = self.m.r32(ebp.wrapping_add(8)) & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x5C60EE; continue; }
                pc = 0x5C60DB;
                continue;
            }
            0x5C60DB => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0xC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(8), (0x40));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C60EC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c3ab3(&mut r) { self.gen_bt.push(0x5C60EC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5F0D, 0x5C60EC);
                esi = esi | eax;
                fl_a = esi; fl_b = 0;
                pc = 0x5C60EE;
                continue;
            }
            0x5C60EE => {
                eax = 0x1000;
                fl_a = self.m.r32(ebp.wrapping_add(8)) & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C610B; continue; }
                pc = 0x5C60F8;
                continue;
            }
            0x5C60F8 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0xC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(8), (4));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C6109);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c3ab3(&mut r) { self.gen_bt.push(0x5C6109); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5F0D, 0x5C6109);
                esi = esi | eax;
                fl_a = esi; fl_b = 0;
                pc = 0x5C610B;
                continue;
            }
            0x5C610B => {
                eax = 0x2000;
                fl_a = self.m.r32(ebp.wrapping_add(8)) & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C6128; continue; }
                pc = 0x5C6115;
                continue;
            }
            0x5C6115 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0xC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(8), (0x80));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C6126);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c3ab3(&mut r) { self.gen_bt.push(0x5C6126); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5F0D, 0x5C6126);
                esi = esi | eax;
                fl_a = esi; fl_b = 0;
                pc = 0x5C6128;
                continue;
            }
            0x5C6128 => {
                eax = 0x4000;
                fl_a = self.m.r32(ebp.wrapping_add(8)) & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C6141; continue; }
                pc = 0x5C6132;
                continue;
            }
            0x5C6132 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0xC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(8), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C613F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c3ab3(&mut r) { self.gen_bt.push(0x5C613F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5F0D, 0x5C613F);
                esi = esi | eax;
                fl_a = esi; fl_b = 0;
                pc = 0x5C6141;
                continue;
            }
            0x5C6141 => {
                edi = 0x8000;
                fl_a = self.m.r32(ebp.wrapping_add(8)) & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x5C615A; continue; }
                pc = 0x5C614B;
                continue;
            }
            0x5C614B => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0xC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(8), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C6158);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c3ab3(&mut r) { self.gen_bt.push(0x5C6158); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5F0D, 0x5C6158);
                esi = esi | eax;
                fl_a = esi; fl_b = 0;
                pc = 0x5C615A;
                continue;
            }
            0x5C615A => {
                eax = 0x10000;
                fl_a = self.m.r32(ebp.wrapping_add(8)) & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C6177; continue; }
                pc = 0x5C6164;
                continue;
            }
            0x5C6164 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0xC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(8), (0x200));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C6175);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c3ab3(&mut r) { self.gen_bt.push(0x5C6175); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5F0D, 0x5C6175);
                esi = esi | eax;
                fl_a = esi; fl_b = 0;
                pc = 0x5C6177;
                continue;
            }
            0x5C6177 => {
                eax = 0x20000;
                fl_a = self.m.r32(ebp.wrapping_add(8)) & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C6194; continue; }
                pc = 0x5C6181;
                continue;
            }
            0x5C6181 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0xC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(8), (0x100));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C6192);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c3ab3(&mut r) { self.gen_bt.push(0x5C6192); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5F0D, 0x5C6192);
                esi = esi | eax;
                fl_a = esi; fl_b = 0;
                pc = 0x5C6194;
                continue;
            }
            0x5C6194 => {
                eax = 0x40000;
                fl_a = self.m.r32(ebp.wrapping_add(8)) & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C61AD; continue; }
                pc = 0x5C619E;
                continue;
            }
            0x5C619E => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0xC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(8), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C61AB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c3ab3(&mut r) { self.gen_bt.push(0x5C61AB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C5F0D, 0x5C61AB);
                esi = esi | eax;
                fl_a = esi; fl_b = 0;
                pc = 0x5C61AD;
                continue;
            }
            0x5C61AD => {
                ecx = self.m.r32(ebp.wrapping_sub(4));
                { let v = (self.m.r32(ecx.wrapping_add(0x18)) | esi); self.m.w32(ecx.wrapping_add(0x18), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x18)); fl_b = 0;
                eax = self.m.r32(ecx.wrapping_add(0x18));
                edx = 0x3FC0;
                edi = eax;
                edi = edi & edx;
                fl_a = edi; fl_b = 0;
                fl_a = edi; fl_b = edx;
                if fl_a != fl_b { pc = 0x5C61CC; continue; }
                pc = 0x5C61C3;
                continue;
            }
            0x5C61C3 => {
                eax = eax | 0x10;
                fl_a = eax; fl_b = 0;
                self.m.w32(ecx.wrapping_add(0x18), (eax));
                esi = esi | 0x10;
                fl_a = esi; fl_b = 0;
                pc = 0x5C61CC;
                continue;
            }
            0x5C61CC => {
                eax = esi;
                eax = eax & self.m.r32(ebp.wrapping_add(8));
                fl_a = eax; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = eax; fl_b = self.m.r32(ebp.wrapping_add(8));
                eax = eax.wrapping_sub(self.m.r32(ebp.wrapping_add(8)));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5C61DC;
                continue;
            }
            0x5C61DC => {
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c61e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c61e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C61E0, 0);
        let mut pc = 0x5C61E0u32;
        loop {
            match pc {
            0x5C61E0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(8));
                fl_a = self.m.r32(esi.wrapping_add(0x28)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5C61F9; continue; }
                pc = 0x5C61EB;
                continue;
            }
            0x5C61EB => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C61F2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c5f0d(&mut r) { self.gen_bt.push(0x5C61F2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C61E0, 0x5C61F2);
                self.m.w32(esi.wrapping_add(0x28), (0x61C32C));
                pc = 0x5C61F9;
                continue;
            }
            0x5C61F9 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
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

    /// WA 0x5c6200 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c6200(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C6200, 0);
        let mut pc = 0x5C6200u32;
        loop {
            match pc {
            0x5C6200 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = edi;
                ebp = ecx;
                if fl_a == fl_b { pc = 0x5C6243; continue; }
                pc = 0x5C6210;
                continue;
            }
            0x5C6210 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C6215);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x5C6215); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C6200, 0x5C6215);
                esi = self.m.r32(eax.wrapping_add(0xC));
                { let v = 0xF0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A3B4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C6228);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C6228); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C6200, 0x5C6228);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C6243; continue; }
                pc = 0x5C622C;
                continue;
            }
            0x5C622C => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A3B8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C6234);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C6234); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C6200, 0x5C6234);
                edi = eax;
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x5C625E; continue; }
                pc = 0x5C623A;
                continue;
            }
            0x5C623A => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A3C0);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C6241);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C6241); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C6200, 0x5C6241);
                ebx = eax;
                pc = 0x5C6243;
                continue;
            }
            0x5C6243 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C624B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c5db7(&mut r) { self.gen_bt.push(0x5C624B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C6200, 0x5C624B);
                fl_a = ebx & ebx; fl_b = 0;
                esi = eax;
                if fl_a == 0 { pc = 0x5C625C; continue; }
                pc = 0x5C6251;
                continue;
            }
            0x5C6251 => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x5C625C; continue; }
                pc = 0x5C6255;
                continue;
            }
            0x5C6255 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A3AC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C625C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C625C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C6200, 0x5C625C);
                pc = 0x5C625C;
                continue;
            }
            0x5C625C => {
                eax = esi;
                pc = 0x5C625E;
                continue;
            }
            0x5C625E => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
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

    /// WA 0x5c6265 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c6265(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C6265, 0);
        let mut pc = 0x5C6265u32;
        loop {
            match pc {
            0x5C6265 => {
                ecx = self.m.r32(ecx.wrapping_add(0x4C));
                eax = self.m.r32(ecx);
                pc = self.m.r32(eax.wrapping_add(0x58));
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c626d (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c626d(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C626D, 0);
        let mut pc = 0x5C626Du32;
        loop {
            match pc {
            0x5C626D => {
                eax = self.m.r32(ecx.wrapping_add(0x50));
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C6275; continue; }
                pc = 0x5C6274;
                continue;
            }
            0x5C6274 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5C6275 => {
                eax = self.m.r32(eax.wrapping_add(0x50));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c628f (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c628f(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C628F, 0);
        let mut pc = 0x5C628Fu32;
        loop {
            match pc {
            0x5C628F => {
                fl_a = self.m.r32(ecx.wrapping_add(0x4C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5C629D; continue; }
                pc = 0x5C6295;
                continue;
            }
            0x5C6295 => {
                ecx = self.m.r32(ecx.wrapping_add(0x4C));
                eax = self.m.r32(ecx);
                pc = self.m.r32(eax.wrapping_add(0x54));
                continue;
            }
            0x5C629D => {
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

    /// WA 0x5c62a2 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c62a2(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C62A2, 0);
        let mut pc = 0x5C62A2u32;
        loop {
            match pc {
            0x5C62A2 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x4C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5C62BE; continue; }
                pc = 0x5C62A8;
                continue;
            }
            0x5C62A8 => {
                { let v = self.m.r32(esp.wrapping_add(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ecx.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A66C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C62B5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C62B5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C62A2, 0x5C62B5);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C62BB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c353f(&mut r) { self.gen_bt.push(0x5C62BB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C62A2, 0x5C62BB);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5C62BE => {
                ecx = self.m.r32(ecx.wrapping_add(0x4C));
                eax = self.m.r32(ecx);
                pc = self.m.r32(eax.wrapping_add(0x74));
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c62c6 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c62c6(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C62C6, 0);
        let mut pc = 0x5C62C6u32;
        loop {
            match pc {
            0x5C62C6 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x4C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5C62E2; continue; }
                pc = 0x5C62CC;
                continue;
            }
            0x5C62CC => {
                { let v = self.m.r32(esp.wrapping_add(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ecx.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A66C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C62D9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C62D9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C62C6, 0x5C62D9);
                ecx = self.m.r32(esp.wrapping_add(8));
                self.m.w32(ecx, (eax));
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5C62E2 => {
                ecx = self.m.r32(ecx.wrapping_add(0x4C));
                eax = self.m.r32(ecx);
                pc = self.m.r32(eax.wrapping_add(0x70));
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c62ea (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c62ea(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C62EA, 0);
        let mut pc = 0x5C62EAu32;
        loop {
            match pc {
            0x5C62EA => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                fl_a = (((self.m.r16(esi.wrapping_add(0x3C)) as u32) & 0x100) & 0xFFFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5C630B; continue; }
                pc = 0x5C62F5;
                continue;
            }
            0x5C62F5 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C62FA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x5C62FA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C62EA, 0x5C62FA);
                eax = self.m.r32(eax.wrapping_add(0x3C));
                { let v = self.m.r32(esp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = self.m.r32(edx.wrapping_add(0x28));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C6309);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C6309); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C62EA, 0x5C6309);
                pc = 0x5C6318;
                continue;
            }
            0x5C630B => {
                { let v = self.m.r32(esp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A4C8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C6318);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C6318); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C62EA, 0x5C6318);
                pc = 0x5C6318;
                continue;
            }
            0x5C6318 => {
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

    /// WA 0x5c631c (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c631c(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C631C, 0);
        let mut pc = 0x5C631Cu32;
        loop {
            match pc {
            0x5C631C => {
                fl_a = self.m.r32(ecx.wrapping_add(0x50)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5C632E; continue; }
                pc = 0x5C6322;
                continue;
            }
            0x5C6322 => {
                { let v = 0xFFFFFFF0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ecx.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A650);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C632D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C632D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C631C, 0x5C632D);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5C632E => {
                ecx = self.m.r32(ecx.wrapping_add(0x50));
                eax = self.m.r32(ecx);
                pc = self.m.r32(eax.wrapping_add(0x78));
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c6336 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c6336(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C6336, 0);
        let mut pc = 0x5C6336u32;
        loop {
            match pc {
            0x5C6336 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x50)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5C6348; continue; }
                pc = 0x5C633C;
                continue;
            }
            0x5C633C => {
                { let v = 0xFFFFFFEC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ecx.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A650);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C6347);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C6347); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C6336, 0x5C6347);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5C6348 => {
                ecx = self.m.r32(ecx.wrapping_add(0x50));
                eax = self.m.r32(ecx);
                pc = self.m.r32(eax.wrapping_add(0x7C));
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c637a (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c637a(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C637A, 0);
        let mut pc = 0x5C637Au32;
        loop {
            match pc {
            0x5C637A => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = self.m.r32(ecx.wrapping_add(0x50)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5C6398; continue; }
                pc = 0x5C6383;
                continue;
            }
            0x5C6383 => {
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ecx.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C6394);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c1882(&mut r) { self.gen_bt.push(0x5C6394); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C637A, 0x5C6394);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5C6398 => {
                ecx = self.m.r32(ecx.wrapping_add(0x50));
                eax = self.m.r32(ecx);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = self.m.r32(eax.wrapping_add(0x84));
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c63a4 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c63a4(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C63A4, 0);
        let mut pc = 0x5C63A4u32;
        loop {
            match pc {
            0x5C63A4 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5C63B0; continue; }
                pc = 0x5C63AB;
                continue;
            }
            0x5C63AB => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C63B0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0be1(&mut r) { self.gen_bt.push(0x5C63B0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C63A4, 0x5C63B0);
                pc = 0x5C63B0;
                continue;
            }
            0x5C63B0 => {
                { let v = self.m.r32(esi.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A578);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C63B9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C63B9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C63A4, 0x5C63B9);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C63CE; continue; }
                pc = 0x5C63BD;
                continue;
            }
            0x5C63BD => {
                fl_a = self.m.r32(esi.wrapping_add(0x50)); fl_b = eax;
                if fl_a == fl_b { pc = 0x5C63AB; continue; }
                pc = 0x5C63C2;
                continue;
            }
            0x5C63C2 => {
                ecx = self.m.r32(esi.wrapping_add(0x50));
                eax = self.m.r32(ecx);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = self.m.r32(eax.wrapping_add(0x88));
                continue;
            }
            0x5C63CE => {
                fl_a = self.m.r32(esi.wrapping_add(0x50)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5C63C2; continue; }
                pc = 0x5C63D4;
                continue;
            }
            0x5C63D4 => {
                { let v = self.m.r32(esp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A680);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C63E1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C63E1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C63A4, 0x5C63E1);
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

    /// WA 0x5c6400 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c6400(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C6400, 0);
        let mut pc = 0x5C6400u32;
        loop {
            match pc {
            0x5C6400 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = self.m.r32(ecx.wrapping_add(0x50)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5C6423; continue; }
                pc = 0x5C6409;
                continue;
            }
            0x5C6409 => {
                { let v = self.m.r32(ebp.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ecx.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A584);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C6421);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C6421); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C6400, 0x5C6421);
                pc = 0x5C643A;
                continue;
            }
            0x5C6423 => {
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ecx.wrapping_add(0x50));
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ecx);
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(eax.wrapping_add(0x98));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C643A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C643A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C6400, 0x5C643A);
                pc = 0x5C643A;
                continue;
            }
            0x5C643A => {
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

    /// WA 0x5c643e (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c643e(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C643E, 0);
        let mut pc = 0x5C643Eu32;
        loop {
            match pc {
            0x5C643E => {
                fl_a = self.m.r32(ecx.wrapping_add(0x50)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5C6454; continue; }
                pc = 0x5C6444;
                continue;
            }
            0x5C6444 => {
                { let v = self.m.r32(esp.wrapping_add(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ecx.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A52C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C6451);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C6451); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C643E, 0x5C6451);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5C6454 => {
                ecx = self.m.r32(ecx.wrapping_add(0x50));
                eax = self.m.r32(ecx);
                pc = self.m.r32(eax.wrapping_add(0xA0));
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c645f (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c645f(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C645F, 0);
        let mut pc = 0x5C645Fu32;
        loop {
            match pc {
            0x5C645F => {
                fl_a = self.m.r32(ecx.wrapping_add(0x50)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5C646F; continue; }
                pc = 0x5C6465;
                continue;
            }
            0x5C6465 => {
                { let v = self.m.r32(ecx.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A5C4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C646E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C646E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C645F, 0x5C646E);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5C646F => {
                ecx = self.m.r32(ecx.wrapping_add(0x50));
                eax = self.m.r32(ecx);
                pc = self.m.r32(eax.wrapping_add(0xA4));
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c647a (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c647a(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C647A, 0);
        let mut pc = 0x5C647Au32;
        loop {
            match pc {
            0x5C647A => {
                fl_a = self.m.r32(ecx.wrapping_add(0x50)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5C6490; continue; }
                pc = 0x5C6480;
                continue;
            }
            0x5C6480 => {
                { let v = self.m.r32(esp.wrapping_add(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ecx.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A660);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C648D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C648D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C647A, 0x5C648D);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5C6490 => {
                ecx = self.m.r32(ecx.wrapping_add(0x50));
                eax = self.m.r32(ecx);
                pc = self.m.r32(eax.wrapping_add(0xA8));
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c64bc (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c64bc(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C64BC, 0);
        let mut pc = 0x5C64BCu32;
        loop {
            match pc {
            0x5C64BC => {
                fl_a = self.m.r32(ecx.wrapping_add(0x50)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5C64DE; continue; }
                pc = 0x5C64C2;
                continue;
            }
            0x5C64C2 => {
                eax = self.m.r32(esp.wrapping_add(4));
                fl_a = self.m.r32(eax.wrapping_add(0x4C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5C64DE; continue; }
                pc = 0x5C64CC;
                continue;
            }
            0x5C64CC => {
                { let v = self.m.r32(esp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(eax.wrapping_add(0x4C));
                edx = self.m.r32(eax);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = self.m.r32(edx.wrapping_add(0x9C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C64DE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C64DE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C64BC, 0x5C64DE);
                pc = 0x5C64DE;
                continue;
            }
            0x5C64DE => {
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c64e1 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c64e1(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C64E1, 0);
        let mut pc = 0x5C64E1u32;
        loop {
            match pc {
            0x5C64E1 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = self.m.r32(ecx.wrapping_add(0x50)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5C6511; continue; }
                pc = 0x5C64EA;
                continue;
            }
            0x5C64EA => {
                eax = self.m.r32(ebp.wrapping_add(8));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C64F4; continue; }
                pc = 0x5C64F1;
                continue;
            }
            0x5C64F1 => {
                eax = self.m.r32(eax.wrapping_add(0x20));
                pc = 0x5C64F4;
                continue;
            }
            0x5C64F4 => {
                { let v = self.m.r32(ebp.wrapping_add(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ecx.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A550);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C650D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C650D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C64E1, 0x5C650D);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x1C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5C6511 => {
                ecx = self.m.r32(ecx.wrapping_add(0x50));
                eax = self.m.r32(ecx);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = self.m.r32(eax.wrapping_add(0x9C));
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c651d (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c651d(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C651D, 0);
        let mut pc = 0x5C651Du32;
        loop {
            match pc {
            0x5C651D => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5C655A; continue; }
                pc = 0x5C6524;
                continue;
            }
            0x5C6524 => {
                fl_a = self.m.r32(esi.wrapping_add(0x50)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5C655A; continue; }
                pc = 0x5C652A;
                continue;
            }
            0x5C652A => {
                { let v = self.m.r32(esi.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A634);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C6533);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C6533); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C651D, 0x5C6533);
                ecx = self.m.r32(esp.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x1C;
                ecx = ecx.wrapping_add(0x1C);
                fl_a = ecx; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C6540);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cdf36(&mut r) { self.gen_bt.push(0x5C6540); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C651D, 0x5C6540);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C655A; continue; }
                pc = 0x5C6544;
                continue;
            }
            0x5C6544 => {
                fl_a = self.m.r32(eax.wrapping_add(0x4C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5C655A; continue; }
                pc = 0x5C654A;
                continue;
            }
            0x5C654A => {
                eax = self.m.r32(eax.wrapping_add(0x4C));
                edx = self.m.r32(eax);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = self.m.r32(edx.wrapping_add(0x9C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C655A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C655A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C651D, 0x5C655A);
                pc = 0x5C655A;
                continue;
            }
            0x5C655A => {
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

    /// WA 0x5c65b5 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c65b5(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C65B5, 0);
        let mut pc = 0x5C65B5u32;
        loop {
            match pc {
            0x5C65B5 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C65BA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x5C65BA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C65B5, 0x5C65BA);
                eax = self.m.r32(eax.wrapping_add(0xC));
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c65c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c65c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C65C0, 0);
        let mut pc = 0x5C65C0u32;
        loop {
            match pc {
            0x5C65C0 => {
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C65CF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9a05(&mut r) { self.gen_bt.push(0x5C65CF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C65C0, 0x5C65CF);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c65d8 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c65d8(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C65D8, 0);
        let mut pc = 0x5C65D8u32;
        loop {
            match pc {
            0x5C65D8 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                ecx = self.m.r32(ebp.wrapping_add(8));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5C65E7; continue; }
                pc = 0x5C65E2;
                continue;
            }
            0x5C65E2 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C65E7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0be1(&mut r) { self.gen_bt.push(0x5C65E7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C65D8, 0x5C65E7);
                pc = 0x5C65E7;
                continue;
            }
            0x5C65E7 => {
                eax = self.m.r32(ebp.wrapping_add(0x20));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C6601; continue; }
                pc = 0x5C65F2;
                continue;
            }
            0x5C65F2 => {
                self.m.w32(eax, (ecx));
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                self.m.w32(eax.wrapping_add(4), (ecx));
                eax = ebx;
                pc = 0x5C66D8;
                continue;
            }
            0x5C6601 => {
                eax = self.m.r32(ebp.wrapping_add(0x1C));
                let addo = 0xFFFFFFC8;
                eax = eax.wrapping_add(0xFFFFFFC8);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0xB;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a > fl_b { pc = 0x5C66D5; continue; }
                pc = 0x5C6611;
                continue;
            }
            0x5C6611 => {
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x5C66E0));
                continue;
            }
            0x5C6618 => {
                let tgt = self.m.r32(ebp.wrapping_add(0x14));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C661B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C661B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C65D8, 0x5C661B);
                pc = 0x5C66D1;
                continue;
            }
            0x5C6620 => {
                let tgt = self.m.r32(ebp.wrapping_add(0x14));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C6623);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C6623); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C65D8, 0x5C6623);
                pc = 0x5C66CF;
                continue;
            }
            0x5C6628 => {
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5C662B;
                continue;
            }
            0x5C662B => {
                let tgt = self.m.r32(ebp.wrapping_add(0x14));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C662E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C662E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C65D8, 0x5C662E);
                pc = 0x5C66D1;
                continue;
            }
            0x5C6633 => {
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5C66CC;
                continue;
            }
            0x5C663B => {
                eax = self.m.r32(ebp.wrapping_add(0x18));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C65E2; continue; }
                pc = 0x5C6642;
                continue;
            }
            0x5C6642 => {
                { let v = self.m.r32(eax); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(eax.wrapping_add(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(ebp.wrapping_add(0x14));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C664A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C664A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C65D8, 0x5C664A);
                pc = 0x5C66D1;
                continue;
            }
            0x5C664F => {
                eax = self.m.r32(ebp.wrapping_add(0x18));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C65E2; continue; }
                pc = 0x5C6656;
                continue;
            }
            0x5C6656 => {
                { let v = self.m.r32(eax); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(eax.wrapping_add(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(ebp.wrapping_add(0x14));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C665E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C665E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C65D8, 0x5C665E);
                pc = 0x5C66CF;
                continue;
            }
            0x5C6660 => {
                eax = self.m.r32(ebp.wrapping_add(0x18));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C65E2; continue; }
                pc = 0x5C666B;
                continue;
            }
            0x5C666B => {
                { let v = self.m.r32(eax); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(eax.wrapping_add(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(ebp.wrapping_add(0x14));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C6676);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C6676); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C65D8, 0x5C6676);
                pc = 0x5C66D1;
                continue;
            }
            0x5C6678 => {
                eax = self.m.r32(ebp.wrapping_add(0x18));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C65E2; continue; }
                pc = 0x5C6683;
                continue;
            }
            0x5C6683 => {
                { let v = self.m.r32(eax); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(eax.wrapping_add(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(ebp.wrapping_add(0x14));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C668E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C668E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C65D8, 0x5C668E);
                pc = 0x5C66CF;
                continue;
            }
            0x5C6690 => {
                esi = self.m.r32(ebp.wrapping_add(0x18));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5C65E2; continue; }
                pc = 0x5C669B;
                continue;
            }
            0x5C669B => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(ebp.wrapping_add(0x14));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C669F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C669F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C65D8, 0x5C669F);
                pc = 0x5C669F;
                continue;
            }
            0x5C669F => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x1C)); fl_b = ebx;
                ebx = (ebx & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                { let v = (self.m.r32(esi.wrapping_add(0x1C)) & 0); self.m.w32(esi.wrapping_add(0x1C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x1C)); fl_b = 0;
                pc = 0x5C66D1;
                continue;
            }
            0x5C66AD => {
                esi = self.m.r32(ebp.wrapping_add(0x18));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5C65E2; continue; }
                pc = 0x5C66B8;
                continue;
            }
            0x5C66B8 => {
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(ebp.wrapping_add(0x14));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C66BF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C66BF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C65D8, 0x5C66BF);
                pc = 0x5C669F;
                continue;
            }
            0x5C66C1 => {
                { let v = self.m.r32(ebp.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5C662B;
                continue;
            }
            0x5C66C9 => {
                { let v = self.m.r32(ebp.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5C66CC;
                continue;
            }
            0x5C66CC => {
                let tgt = self.m.r32(ebp.wrapping_add(0x14));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C66CF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C66CF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C65D8, 0x5C66CF);
                pc = 0x5C66CF;
                continue;
            }
            0x5C66CF => {
                ebx = eax;
                pc = 0x5C66D1;
                continue;
            }
            0x5C66D1 => {
                eax = ebx;
                pc = 0x5C66D7;
                continue;
            }
            0x5C66D5 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C66D7;
                continue;
            }
            0x5C66D7 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5C66D8;
                continue;
            }
            0x5C66D8 => {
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

    /// WA 0x5c6710 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c6710(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C6710, 0);
        let mut pc = 0x5C6710u32;
        loop {
            match pc {
            0x5C6710 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                eax = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = eax; fl_b = 0xFFFFFFFE;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                if fl_a != fl_b { pc = 0x5C674C; continue; }
                pc = 0x5C671E;
                continue;
            }
            0x5C671E => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C6723);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x5C6723); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C6710, 0x5C6723);
                fl_a = self.m.r32(eax.wrapping_add(0x3C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5C672E; continue; }
                pc = 0x5C6729;
                continue;
            }
            0x5C6729 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C672E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0be1(&mut r) { self.gen_bt.push(0x5C672E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C6710, 0x5C672E);
                pc = 0x5C672E;
                continue;
            }
            0x5C672E => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C6733);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x5C6733); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C6710, 0x5C6733);
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(eax.wrapping_add(0x3C));
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax);
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(edx.wrapping_add(4));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C6747);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C6747); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C6710, 0x5C6747);
                pc = 0x5C680B;
                continue;
            }
            0x5C674C => {
                fl_a = eax; fl_b = 0xFFFFFFFD;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x5C67CD; continue; }
                pc = 0x5C6753;
                continue;
            }
            0x5C6753 => {
                ebx = self.m.r32(ebp.wrapping_add(0x10));
                { let v = (self.m.r32(ebp.wrapping_add(0xC)) & 0); self.m.w32(ebp.wrapping_add(0xC), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = 0;
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x5C6729; continue; }
                pc = 0x5C675E;
                continue;
            }
            0x5C675E => {
                eax = self.m.r32(ebx.wrapping_add(0x30));
                self.m.w32(ebp.wrapping_add(0x10), (eax));
                eax = self.m.r32(edi);
                let tgt = self.m.r32(eax.wrapping_add(0x2C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C6769);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C6769); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C6710, 0x5C6769);
                edi = eax;
                pc = 0x5C67C4;
                continue;
            }
            0x5C676D => {
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5C67C8; continue; }
                pc = 0x5C6773;
                continue;
            }
            0x5C6773 => {
                esi = self.m.r32(edi.wrapping_add(4));
                pc = 0x5C67BB;
                continue;
            }
            0x5C6778 => {
                fl_a = self.m.r32(esi.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5C67C2; continue; }
                pc = 0x5C677E;
                continue;
            }
            0x5C677E => {
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5C67C2; continue; }
                pc = 0x5C6784;
                continue;
            }
            0x5C6784 => {
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = eax;
                if fl_a != fl_b { pc = 0x5C67B8; continue; }
                pc = 0x5C6789;
                continue;
            }
            0x5C6789 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5C6796; continue; }
                pc = 0x5C678F;
                continue;
            }
            0x5C678F => {
                fl_a = self.m.r32(esi); fl_b = 0;
                if fl_a == fl_b { pc = 0x5C67AB; continue; }
                pc = 0x5C6794;
                continue;
            }
            0x5C6794 => {
                pc = 0x5C67B8;
                continue;
            }
            0x5C6796 => {
                eax = self.m.r32(esi);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C67B8; continue; }
                pc = 0x5C679C;
                continue;
            }
            0x5C679C => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C67A5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c65c0(&mut r) { self.gen_bt.push(0x5C67A5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C6710, 0x5C67A5);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x5C67B8; continue; }
                pc = 0x5C67AB;
                continue;
            }
            0x5C67AB => {
                eax = self.m.r32(esi.wrapping_add(8));
                self.m.w32(ebx.wrapping_add(4), (eax));
                self.m.w32(ebp.wrapping_add(0xC), (1));
                pc = 0x5C67B8;
                continue;
            }
            0x5C67B8 => {
                let addo = 0xC;
                esi = esi.wrapping_add(0xC);
                fl_a = esi; fl_b = addo;
                pc = 0x5C67BB;
                continue;
            }
            0x5C67BB => {
                eax = self.m.r32(esi.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C6778; continue; }
                pc = 0x5C67C2;
                continue;
            }
            0x5C67C2 => {
                edi = self.m.r32(edi);
                pc = 0x5C67C4;
                continue;
            }
            0x5C67C4 => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x5C676D; continue; }
                pc = 0x5C67C8;
                continue;
            }
            0x5C67C8 => {
                eax = self.m.r32(ebp.wrapping_add(0xC));
                pc = 0x5C6809;
                continue;
            }
            0x5C67CD => {
                fl_a = eax; fl_b = 0xFFFFFFFF;
                if fl_a == fl_b { pc = 0x5C67DF; continue; }
                pc = 0x5C67D2;
                continue;
            }
            0x5C67D2 => {
                ebx = eax;
                fl_c = (ebx >> (16 - 1)) & 1;
                ebx = (ebx >> (0x10 & 31));
                fl_a = ebx; fl_b = 0;
                eax = (eax & 0xFFFF);
                self.m.w32(ebp.wrapping_add(0xC), (eax));
                if fl_a != 0 { pc = 0x5C67E4; continue; }
                pc = 0x5C67DF;
                continue;
            }
            0x5C67DF => {
                ebx = 0x111;
                pc = 0x5C67E4;
                continue;
            }
            0x5C67E4 => {
                eax = self.m.r32(edi);
                let tgt = self.m.r32(eax.wrapping_add(0x28));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C67E9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C67E9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C6710, 0x5C67E9);
                pc = 0x5C6800;
                continue;
            }
            0x5C67EB => {
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi.wrapping_add(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C67FA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c199d(&mut r) { self.gen_bt.push(0x5C67FA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C6710, 0x5C67FA);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C6810; continue; }
                pc = 0x5C67FE;
                continue;
            }
            0x5C67FE => {
                let tgt = self.m.r32(esi);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C6800);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C6800); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C6710, 0x5C6800);
                pc = 0x5C6800;
                continue;
            }
            0x5C6800 => {
                esi = eax;
                fl_a = self.m.r32(esi); fl_b = 0;
                if fl_a != fl_b { pc = 0x5C67EB; continue; }
                pc = 0x5C6807;
                continue;
            }
            0x5C6807 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C6809;
                continue;
            }
            0x5C6809 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5C680B;
                continue;
            }
            0x5C680B => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5C6810 => {
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(eax.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(eax.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C6828);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c65d8(&mut r) { self.gen_bt.push(0x5C6828); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C6710, 0x5C6828);
                pc = 0x5C6809;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c682a (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c682a(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C682A, 0);
        let mut pc = 0x5C682Au32;
        loop {
            match pc {
            0x5C682A => {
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

    /// WA 0x5c6830 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c6830(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C6830, 0);
        let mut pc = 0x5C6830u32;
        loop {
            match pc {
            0x5C6830 => {
                eax = 0x80029C4A;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c6838 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c6838(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C6838, 0);
        let mut pc = 0x5C6838u32;
        loop {
            match pc {
            0x5C6838 => {
                eax = 0x61CCC4;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c683e (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c683e(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C683E, 0);
        let mut pc = 0x5C683Eu32;
        loop {
            match pc {
            0x5C683E => {
                eax = 0x61CCFC;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c6878 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c6878(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C6878, 0);
        let mut pc = 0x5C6878u32;
        loop {
            match pc {
            0x5C6878 => {
                eax = 0x61CD28;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c687e (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c687e(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C687E, 0);
        let mut pc = 0x5C687Eu32;
        loop {
            match pc {
            0x5C687E => {
                eax = 0x61CD3C;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c6884 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c6884(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C6884, 0);
        let mut pc = 0x5C6884u32;
        loop {
            match pc {
            0x5C6884 => {
                eax = ecx;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax, (0x61CD74));
                self.m.w32(eax.wrapping_add(0x20), (ecx));
                self.m.w32(eax.wrapping_add(8), (ecx));
                self.m.w32(eax.wrapping_add(4), (ecx));
                self.m.w32(eax.wrapping_add(0x24), (ecx));
                self.m.w32(eax.wrapping_add(0x10), (ecx));
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                self.m.w32(eax.wrapping_add(0x1C), (ecx));
                self.m.w32(eax.wrapping_add(0x18), (ecx));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c68cc (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c68cc(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C68CC, 0);
        let mut pc = 0x5C68CCu32;
        loop {
            match pc {
            0x5C68CC => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C68D4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x5C68D4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C68CC, 0x5C68D4);
                self.m.w32(esi.wrapping_add(0x1C), (eax));
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esi.wrapping_add(4), (eax));
                self.m.w32(esi.wrapping_add(0x14), (eax));
                self.m.w32(esi.wrapping_add(8), (ecx));
                self.m.w32(esi.wrapping_add(0xC), (ecx));
                self.m.w32(esi.wrapping_add(0x10), (ecx));
                self.m.w32(esi.wrapping_add(0x18), (ecx));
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

    /// WA 0x5c68f2 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c68f2(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C68F2, 0);
        let mut pc = 0x5C68F2u32;
        loop {
            match pc {
            0x5C68F2 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                ecx = esi.wrapping_add(0x10);
                eax = self.m.r32(ecx);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C6901; continue; }
                pc = 0x5C68FE;
                continue;
            }
            0x5C68FE => {
                let tgt = self.m.r32(eax.wrapping_add(0x1C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C6901);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C6901); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C68F2, 0x5C6901);
                pc = 0x5C6901;
                continue;
            }
            0x5C6901 => {
                { let v = (self.m.r32(esi.wrapping_add(0x1C)) & 0); self.m.w32(esi.wrapping_add(0x1C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x1C)); fl_b = 0;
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

    /// WA 0x5c6907 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c6907(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C6907, 0);
        let mut pc = 0x5C6907u32;
        loop {
            match pc {
            0x5C6907 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C690C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x5C690C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C6907, 0x5C690C);
                eax = self.m.r32(eax.wrapping_add(4));
                edx = self.m.r32(eax);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = self.m.r32(edx.wrapping_add(0x9C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C691B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C691B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C6907, 0x5C691B);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c691c (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c691c(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C691C, 0);
        let mut pc = 0x5C691Cu32;
        loop {
            match pc {
            0x5C691C => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C6921);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x5C6921); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C691C, 0x5C6921);
                eax = self.m.r32(eax.wrapping_add(4));
                edx = self.m.r32(eax);
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = self.m.r32(edx.wrapping_add(0x9C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C6930);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C6930); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C691C, 0x5C6930);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c73d1 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c73d1(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C73D1, 0);
        let mut pc = 0x5C73D1u32;
        loop {
            match pc {
            0x5C73D1 => {
                eax = 0x6B1B4C;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c73d7 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c73d7(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C73D7, 0);
        let mut pc = 0x5C73D7u32;
        loop {
            match pc {
            0x5C73D7 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(8));
                fl_a = esi & esi; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                if (fl_a as i32) >= 0 { pc = 0x5C73E7; continue; }
                pc = 0x5C73E3;
                continue;
            }
            0x5C73E3 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C740D;
                continue;
            }
            0x5C73E7 => {
                eax = esi.wrapping_add(1);
                eax = eax.wrapping_mul(self.m.r32(esp.wrapping_add(0x10)));
                let addo = 0x10;
                eax = eax.wrapping_add(0x10);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C73F8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0f65(&mut r) { self.gen_bt.push(0x5C73F8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C73D7, 0x5C73F8);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x5C73E3; continue; }
                pc = 0x5C73FD;
                continue;
            }
            0x5C73FD => {
                { let v = (self.m.r32(eax.wrapping_add(4)) & 0); self.m.w32(eax.wrapping_add(4), v); }
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = 0;
                self.m.w32(eax, (edi));
                self.m.w32(eax.wrapping_add(0xC), (1));
                self.m.w32(eax.wrapping_add(8), (esi));
                pc = 0x5C740D;
                continue;
            }
            0x5C740D => {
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

    /// WA 0x5c7412 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c7412(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C7412, 0);
        let mut pc = 0x5C7412u32;
        loop {
            match pc {
            0x5C7412 => {
                { let v = self.m.r32(esp.wrapping_add(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C741B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5C741B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C7412, 0x5C741B);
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

    /// WA 0x5c741f (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c741f(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C741F, 0);
        let mut pc = 0x5C741Fu32;
        loop {
            match pc {
            0x5C741F => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0xC));
                fl_a = esi & esi; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x5C742C; continue; }
                pc = 0x5C7428;
                continue;
            }
            0x5C7428 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C744A;
                continue;
            }
            0x5C742C => {
                eax = esi.wrapping_add(1);
                eax = eax.wrapping_mul(self.m.r32(esp.wrapping_add(0x10)));
                let addo = 0x10;
                eax = eax.wrapping_add(0x10);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C7441);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0a97(&mut r) { self.gen_bt.push(0x5C7441); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C741F, 0x5C7441);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x5C7428; continue; }
                pc = 0x5C7447;
                continue;
            }
            0x5C7447 => {
                self.m.w32(eax.wrapping_add(8), (esi));
                pc = 0x5C744A;
                continue;
            }
            0x5C744A => {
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

    /// WA 0x5c744e (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c744e(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C744E, 0);
        let mut pc = 0x5C744Eu32;
        loop {
            match pc {
            0x5C744E => {
                eax = ecx;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// CAfxStringMgr constructor 0x5C747B (ECX = the manager)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c747b(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C747B, 0);
        let mut pc = 0x5C747Bu32;
        loop {
            match pc {
            0x5C747B => {
                eax = ecx;
                self.m.w32(eax, (0x61CD88));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax.wrapping_add(0x10), (2));
                self.m.w32(eax.wrapping_add(8), (ecx));
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                self.m.w16(eax.wrapping_add(0x14), ((ecx & 0xFFFF)) as u16);
                self.m.w16(eax.wrapping_add(0x16), ((ecx & 0xFFFF)) as u16);
                self.m.w32(eax.wrapping_add(4), (eax));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c749e (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c749e(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C749E, 0);
        let mut pc = 0x5C749Eu32;
        loop {
            match pc {
            0x5C749E => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                eax = ecx.wrapping_add(0x10);
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = 0;
                { let t = self.m.r32(eax); let n = t.wrapping_add(edx);
                self.m.w32(eax, (n));
                edx = t;
                fl_a = n; fl_b = 0; }
                eax = ecx.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c78c3 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c78c3(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C78C3, 0);
        let mut pc = 0x5C78C3u32;
        loop {
            match pc {
            0x5C789C => {
                eax = ecx;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C78A7; continue; }
                pc = 0x5C78A2;
                continue;
            }
            0x5C78A2 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C78A7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0be1(&mut r) { self.gen_bt.push(0x5C78A7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C78C3, 0x5C78A7);
                pc = 0x5C78A7;
                continue;
            }
            0x5C78A7 => {
                fl_a = self.m.r32(esp.wrapping_add(4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5C78A2; continue; }
                pc = 0x5C78AE;
                continue;
            }
            0x5C78AE => {
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(4));
                if fl_a == fl_b { pc = 0x5C78BE; continue; }
                pc = 0x5C78B4;
                continue;
            }
            0x5C78B4 => {
                eax = self.m.r32(eax.wrapping_add(0x10));
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C78AE; continue; }
                pc = 0x5C78BB;
                continue;
            }
            0x5C78BB => {
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5C78BE => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x5C78BB;
                continue;
            }
            0x5C78C3 => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5C78CC; continue; }
                pc = 0x5C78C7;
                continue;
            }
            0x5C78C7 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C78CC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0be1(&mut r) { self.gen_bt.push(0x5C78CC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C78C3, 0x5C78CC);
                pc = 0x5C78CC;
                continue;
            }
            0x5C78CC => {
                eax = self.m.r32(ecx);
                let tgt = self.m.r32(eax);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C78D0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C78D0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C78C3, 0x5C78D0);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C78C7; continue; }
                pc = 0x5C78D4;
                continue;
            }
            0x5C78D4 => {
                ecx = eax;
                pc = 0x5C789C;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c78db (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c78db(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C78DB, 0);
        let mut pc = 0x5C78DBu32;
        loop {
            match pc {
            0x5C78DB => {
                fl_a = self.m.r32(esp.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5C78F8; continue; }
                pc = 0x5C78E2;
                continue;
            }
            0x5C78E2 => {
                { let v = self.m.r32(esp.wrapping_add(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0xC));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C78EF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c78c3(&mut r) { self.gen_bt.push(0x5C78EF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C78DB, 0x5C78EF);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C78F8; continue; }
                pc = 0x5C78F3;
                continue;
            }
            0x5C78F3 => {
                eax = self.m.r32(esp.wrapping_add(8));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5C78F8 => {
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

    /// WA 0x5c7943 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c7943(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C7943, 0);
        let mut pc = 0x5C7943u32;
        loop {
            match pc {
            0x5C7943 => {
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x609626;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C794F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d957a(&mut r) { self.gen_bt.push(0x5C794F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C7943, 0x5C794F);
                esi = ecx;
                self.m.w32(ebp.wrapping_sub(0x10), (esi));
                self.m.w32(esi, (0x61CEFC));
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C7963);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c377e(&mut r) { self.gen_bt.push(0x5C7963); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C7943, 0x5C7963);
                { let v = (self.m.r32(ebp.wrapping_sub(4)) | 0xFFFFFFFF); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C796E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c3cd9(&mut r) { self.gen_bt.push(0x5C796E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C7943, 0x5C796E);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C7973);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9619(&mut r) { self.gen_bt.push(0x5C7973); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C7943, 0x5C7973);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c79b7 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c79b7(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C79B7, 0);
        let mut pc = 0x5C79B7u32;
        loop {
            match pc {
            0x5C79B7 => {
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x609626;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C79C3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d957a(&mut r) { self.gen_bt.push(0x5C79C3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C79B7, 0x5C79C3);
                esi = ecx;
                self.m.w32(ebp.wrapping_sub(0x10), (esi));
                self.m.w32(esi, (0x61D044));
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C79D7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c377e(&mut r) { self.gen_bt.push(0x5C79D7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C79B7, 0x5C79D7);
                { let v = (self.m.r32(ebp.wrapping_sub(4)) | 0xFFFFFFFF); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C79E2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c3cd9(&mut r) { self.gen_bt.push(0x5C79E2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C79B7, 0x5C79E2);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C79E7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9619(&mut r) { self.gen_bt.push(0x5C79E7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C79B7, 0x5C79E7);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c7a3a (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c7a3a(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C7A3A, 0);
        let mut pc = 0x5C7A3Au32;
        loop {
            match pc {
            0x5C7A3A => {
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

    /// WA 0x5c7bcf (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c7bcf(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C7BCF, 0);
        let mut pc = 0x5C7BCFu32;
        loop {
            match pc {
            0x5C7BCF => {
                eax = self.m.r32(0x6B1B6C);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C7BDA; continue; }
                pc = 0x5C7BD8;
                continue;
            }
            0x5C7BD8 => {
                pc = eax;
                continue;
            }
            0x5C7BDA => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c7bdf (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c7bdf(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C7BDF, 0);
        let mut pc = 0x5C7BDFu32;
        loop {
            match pc {
            0x5C7BDF => {
                eax = self.m.r32(0x6B1B70);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C7BEA; continue; }
                pc = 0x5C7BE8;
                continue;
            }
            0x5C7BE8 => {
                pc = eax;
                continue;
            }
            0x5C7BEA => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c7bef (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c7bef(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C7BEF, 0);
        let mut pc = 0x5C7BEFu32;
        loop {
            match pc {
            0x5C7BEF => {
                fl_a = self.m.r32(esp.wrapping_add(8)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5C7BFB; continue; }
                pc = 0x5C7BF6;
                continue;
            }
            0x5C7BF6 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C7BFB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0be1(&mut r) { self.gen_bt.push(0x5C7BFB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C7BEF, 0x5C7BFB);
                pc = 0x5C7BFB;
                continue;
            }
            0x5C7BFB => {
                fl_a = self.m.r32(0x6B1B6C); fl_b = 0;
                if fl_a == fl_b { pc = 0x5C7C19; continue; }
                pc = 0x5C7C04;
                continue;
            }
            0x5C7C04 => {
                { let v = self.m.r32(esp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C7C11);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c7bcf(&mut r) { self.gen_bt.push(0x5C7C11); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C7BEF, 0x5C7C11);
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                pc = 0x5C7C1C;
                continue;
            }
            0x5C7C19 => {
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5C7C1C;
                continue;
            }
            0x5C7C1C => {
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c7d41 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c7d41(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C7D41, 0);
        let mut pc = 0x5C7D41u32;
        loop {
            match pc {
            0x5C7D41 => {
                eax = ecx;
                edx = 0;
                fl_a = 0; fl_b = 0;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax, (0x61D478));
                self.m.w32(eax.wrapping_add(0x34), (edx));
                self.m.w32(eax.wrapping_add(0x54), (edx));
                self.m.w32(eax.wrapping_add(0x4C), (ecx));
                self.m.w32(eax.wrapping_add(0x50), (edx));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c7e9b (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c7e9b(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C7E9B, 0);
        let mut pc = 0x5C7E9Bu32;
        loop {
            match pc {
            0x5C7E56 => {
                eax = ecx;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax, (0x61D480));
                self.m.w32(eax.wrapping_add(8), (ecx));
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                { let v = (self.m.r32(eax.wrapping_add(0x44)) | 0xFFFFFFFF); self.m.w32(eax.wrapping_add(0x44), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x44)); fl_b = 0;
                { let v = (self.m.r32(eax.wrapping_add(0x4C)) | 0xFFFFFFFF); self.m.w32(eax.wrapping_add(0x4C), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x4C)); fl_b = 0;
                self.m.w32(eax.wrapping_add(0x48), (ecx));
                self.m.w32(eax.wrapping_add(0xC), (0x6C));
                self.m.w32(eax.wrapping_add(0x28), (0x5C0AA1));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5C7E9B => {
                { let v = 0x54; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C7EA2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ccfbd(&mut r) { self.gen_bt.push(0x5C7EA2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C7E9B, 0x5C7EA2);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C7EAD; continue; }
                pc = 0x5C7EA6;
                continue;
            }
            0x5C7EA6 => {
                ecx = eax;
                pc = 0x5C7E56;
                continue;
            }
            0x5C7EAD => {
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

    /// WA 0x5c7eb0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c7eb0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C7EB0, 0);
        let mut pc = 0x5C7EB0u32;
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
                self.m.ctx = (0x5C7EB0, 0x5C0BFA);
                return Err(Gap::Insn(0x5C0BFA));
            }
            0x5C7EB0 => {
                { let v = 0x5C0BFB; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x6B1B7C;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C7EBF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cd543(&mut r) { self.gen_bt.push(0x5C7EBF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C7EB0, 0x5C7EBF);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C7EC8; continue; }
                pc = 0x5C7EC3;
                continue;
            }
            0x5C7EC3 => {
                pc = 0x5C0BE1;
                continue;
            }
            0x5C7EC8 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c7f6c (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c7f6c(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C7F6C, 0);
        let mut pc = 0x5C7F6Cu32;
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
                self.m.ctx = (0x5C7F6C, 0x5C0BFA);
                return Err(Gap::Insn(0x5C0BFA));
            }
            0x5C7F6C => {
                { let v = 0x5C7E9B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C7F76);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cd543(&mut r) { self.gen_bt.push(0x5C7F76); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C7F6C, 0x5C7F76);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C7F7F; continue; }
                pc = 0x5C7F7A;
                continue;
            }
            0x5C7F7A => {
                pc = 0x5C0BE1;
                continue;
            }
            0x5C7F7F => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c7f80 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c7f80(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C7F80, 0);
        let mut pc = 0x5C7F80u32;
        loop {
            match pc {
            0x5C7F80 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                ecx = esi.wrapping_add(0xC);
                self.m.w32(esi, (0x61D490));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C7F95);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_40bae0(&mut r) { self.gen_bt.push(0x5C7F95); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C7F80, 0x5C7F95);
                { let v = (self.m.r32(esi.wrapping_add(4)) & 0); self.m.w32(esi.wrapping_add(4), v); }
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = 0;
                self.m.w8(esi.wrapping_add(8), (0) as u8);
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

    /// WA 0x5c7fc8 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c7fc8(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C7FC8, 0);
        let mut pc = 0x5C7FC8u32;
        loop {
            match pc {
            0x5C7FC8 => {
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x60967A;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C7FD4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d957a(&mut r) { self.gen_bt.push(0x5C7FD4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C7FC8, 0x5C7FD4);
                esi = ecx;
                { let v = 0x61D49C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(0x10);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C7FE3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4019f0(&mut r) { self.gen_bt.push(0x5C7FE3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C7FC8, 0x5C7FE3);
                eax = ebp.wrapping_sub(0x10);
                edi = 0;
                fl_a = 0; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                self.m.w32(ebp.wrapping_sub(4), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C7FF3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c7f80(&mut r) { self.gen_bt.push(0x5C7FF3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C7FC8, 0x5C7FF3);
                ecx = self.m.r32(ebp.wrapping_sub(0x10));
                let addo = 0xFFFFFFF0;
                ecx = ecx.wrapping_add(0xFFFFFFF0);
                fl_a = ecx; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C7FFE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401370(&mut r) { self.gen_bt.push(0x5C7FFE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C7FC8, 0x5C7FFE);
                self.m.w32(esi, (0x61D498));
                self.m.w32(esi.wrapping_add(0x10), (edi));
                self.m.w32(esi.wrapping_add(0x14), (edi));
                self.m.w32(esi.wrapping_add(0x18), (edi));
                self.m.w32(esi.wrapping_add(0x1C), (edi));
                self.m.w32(esi.wrapping_add(0x20), (edi));
                self.m.w32(esi.wrapping_add(0x24), (edi));
                self.m.w32(esi.wrapping_add(0x28), (edi));
                self.m.w32(esi.wrapping_add(0x2C), (edi));
                self.m.w32(esi.wrapping_add(0x30), (edi));
                self.m.w32(esi.wrapping_add(0x34), (edi));
                self.m.w32(esi.wrapping_add(0x38), (edi));
                self.m.w32(esi.wrapping_add(0x3C), (edi));
                self.m.w32(esi.wrapping_add(0x40), (edi));
                self.m.w32(esi.wrapping_add(0x44), (edi));
                self.m.w32(esi.wrapping_add(0x48), (edi));
                self.m.w32(esi.wrapping_add(0x4C), (edi));
                self.m.w32(esi.wrapping_add(0x50), (edi));
                self.m.w32(esi.wrapping_add(0x54), (edi));
                self.m.w32(esi.wrapping_add(0x58), (edi));
                self.m.w32(esi.wrapping_add(0x5C), (edi));
                self.m.w32(esi.wrapping_add(0x60), (edi));
                self.m.w32(esi.wrapping_add(0x64), (edi));
                self.m.w32(esi.wrapping_add(0x68), (edi));
                self.m.w32(esi.wrapping_add(0x6C), (edi));
                self.m.w32(esi.wrapping_add(0x70), (edi));
                self.m.w32(esi.wrapping_add(0x74), (edi));
                self.m.w32(esi.wrapping_add(0x78), (edi));
                self.m.w32(esi.wrapping_add(0x7C), (edi));
                self.m.w32(esi.wrapping_add(0x80), (edi));
                self.m.w32(esi.wrapping_add(0x84), (edi));
                self.m.w32(esi.wrapping_add(0x88), (edi));
                self.m.w32(esi.wrapping_add(0x8C), (edi));
                self.m.w32(esi.wrapping_add(0x90), (edi));
                self.m.w32(esi.wrapping_add(0x94), (edi));
                self.m.w32(esi.wrapping_add(0x98), (edi));
                self.m.w32(esi.wrapping_add(0x9C), (edi));
                self.m.w32(esi.wrapping_add(0xA0), (edi));
                self.m.w32(esi.wrapping_add(0xA4), (edi));
                self.m.w32(esi.wrapping_add(0xA8), (edi));
                self.m.w32(esi.wrapping_add(0xAC), (edi));
                self.m.w32(esi.wrapping_add(0xB0), (edi));
                self.m.w32(esi.wrapping_add(0xB4), (edi));
                self.m.w32(esi.wrapping_add(0xB8), (edi));
                self.m.w32(esi.wrapping_add(0xBC), (edi));
                self.m.w32(esi.wrapping_add(0xC0), (edi));
                self.m.w32(esi.wrapping_add(0xC4), (edi));
                self.m.w32(esi.wrapping_add(0xC8), (edi));
                self.m.w32(esi.wrapping_add(0xCC), (edi));
                self.m.w32(esi.wrapping_add(0xD0), (edi));
                self.m.w32(esi.wrapping_add(0xD4), (edi));
                self.m.w32(esi.wrapping_add(0xD8), (edi));
                self.m.w32(esi.wrapping_add(0xDC), (edi));
                self.m.w32(esi.wrapping_add(0xE0), (edi));
                self.m.w32(esi.wrapping_add(0xE4), (edi));
                self.m.w32(esi.wrapping_add(0xE8), (edi));
                self.m.w32(esi.wrapping_add(0xEC), (edi));
                self.m.w32(esi.wrapping_add(0xF0), (edi));
                self.m.w32(esi.wrapping_add(0xF4), (edi));
                self.m.w32(esi.wrapping_add(0xF8), (edi));
                self.m.w32(esi.wrapping_add(0xFC), (edi));
                self.m.w32(esi.wrapping_add(0x100), (edi));
                self.m.w32(esi.wrapping_add(0x104), (edi));
                self.m.w32(esi.wrapping_add(0x108), (edi));
                self.m.w32(esi.wrapping_add(0x10C), (edi));
                self.m.w32(esi.wrapping_add(0x110), (edi));
                self.m.w32(esi.wrapping_add(0x114), (edi));
                self.m.w32(esi.wrapping_add(0x118), (edi));
                self.m.w32(esi.wrapping_add(0x11C), (edi));
                self.m.w32(esi.wrapping_add(0x120), (edi));
                self.m.w32(esi.wrapping_add(0x124), (edi));
                self.m.w32(esi.wrapping_add(0x128), (edi));
                self.m.w32(esi.wrapping_add(0x12C), (edi));
                self.m.w32(esi.wrapping_add(0x130), (edi));
                self.m.w32(esi.wrapping_add(0x134), (edi));
                self.m.w32(esi.wrapping_add(0x138), (edi));
                self.m.w32(esi.wrapping_add(0x13C), (edi));
                self.m.w32(esi.wrapping_add(0x140), (edi));
                self.m.w32(esi.wrapping_add(0x144), (edi));
                self.m.w32(esi.wrapping_add(0x148), (edi));
                self.m.w32(esi.wrapping_add(0x14C), (edi));
                self.m.w32(esi.wrapping_add(0x150), (edi));
                self.m.w32(esi.wrapping_add(0x154), (edi));
                self.m.w32(esi.wrapping_add(0x158), (edi));
                self.m.w32(esi.wrapping_add(0x15C), (edi));
                self.m.w32(esi.wrapping_add(0x160), (edi));
                self.m.w32(esi.wrapping_add(0x164), (edi));
                self.m.w32(esi.wrapping_add(0x168), (edi));
                self.m.w32(esi.wrapping_add(0x16C), (edi));
                self.m.w32(esi.wrapping_add(0x170), (edi));
                self.m.w32(esi.wrapping_add(0x174), (edi));
                self.m.w32(esi.wrapping_add(0x178), (edi));
                self.m.w32(esi.wrapping_add(0x17C), (edi));
                self.m.w32(esi.wrapping_add(0x180), (edi));
                self.m.w32(esi.wrapping_add(0x184), (edi));
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C81EB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9619(&mut r) { self.gen_bt.push(0x5C81EB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C7FC8, 0x5C81EB);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

}
