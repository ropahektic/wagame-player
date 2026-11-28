//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x404660 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_404660(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x404660, 0);
        let mut pc = 0x404660u32;
        loop {
            match pc {
            0x404660 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ebp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebx.wrapping_add(4));
                ecx = self.m.r32(esi.wrapping_add(4));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40467B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_404750(&mut r) { self.gen_bt.push(0x40467B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x404660, 0x40467B);
                ecx = ebx;
                edi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x404684);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_404790(&mut r) { self.gen_bt.push(0x404684); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x404660, 0x404684);
                self.m.w32(esi.wrapping_add(4), (edi));
                edx = self.m.r32(edi.wrapping_add(4));
                self.m.w32(edx, (edi));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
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

    /// WA 0x404750 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_404750(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x404750, 0);
        let mut pc = 0x404750u32;
        loop {
            match pc {
            0x404750 => {
                ecx = 1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40475A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_404820(&mut r) { self.gen_bt.push(0x40475A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x404750, 0x40475A);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x404764; continue; }
                pc = 0x40475E;
                continue;
            }
            0x40475E => {
                ecx = self.m.r32(esp.wrapping_add(4));
                self.m.w32(eax, (ecx));
                pc = 0x404764;
                continue;
            }
            0x404764 => {
                ecx = eax.wrapping_add(4);
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x404771; continue; }
                pc = 0x40476B;
                continue;
            }
            0x40476B => {
                edx = self.m.r32(esp.wrapping_add(8));
                self.m.w32(ecx, (edx));
                pc = 0x404771;
                continue;
            }
            0x404771 => {
                ecx = eax.wrapping_add(8);
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x404780; continue; }
                pc = 0x404778;
                continue;
            }
            0x404778 => {
                edx = self.m.r32(esp.wrapping_add(0xC));
                edx = self.m.r32(edx);
                self.m.w32(ecx, (edx));
                pc = 0x404780;
                continue;
            }
            0x404780 => {
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x404790 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_404790(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x404790, 0);
        let mut pc = 0x404790u32;
        loop {
            match pc {
            0x404790 => {
                eax = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60AC18; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ecx.wrapping_add(8));
                edx = 0x3FFFFFFF;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                fl_a = esp; fl_b = 0x48;
                esp = esp.wrapping_sub(0x48);
                fl_a = edx; fl_b = 1;
                if fl_a >= fl_b { pc = 0x404809; continue; }
                pc = 0x4047B7;
                continue;
            }
            0x4047B7 => {
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x644860; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0xC);
                self.m.w32(esp.wrapping_add(0x24), (0xF));
                self.m.w32(esp.wrapping_add(0x20), (0));
                self.m.w8(esp.wrapping_add(0x10), (0) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4047DC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4035a0(&mut r) { self.gen_bt.push(0x4047DC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x404790, 0x4047DC);
                eax = esp.wrapping_add(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x24);
                self.m.w32(esp.wrapping_add(0x54), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4047F2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_402180(&mut r) { self.gen_bt.push(0x4047F2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x404790, 0x4047F2);
                { let v = 0x681D70; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x24);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x28), (0x622BDC));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x404809);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8c87(&mut r) { self.gen_bt.push(0x404809); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x404790, 0x404809);
                pc = 0x404809;
                continue;
            }
            0x404809 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(8), (eax));
                ecx = self.m.r32(esp.wrapping_add(0x48));
                let addo = 0x54;
                esp = esp.wrapping_add(0x54);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x404820 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_404820(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x404820, 0);
        let mut pc = 0x404820u32;
        loop {
            match pc {
            0x404820 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                edx = 0;
                fl_a = 0; fl_b = 0;
                { let n = ((edx as u64) << 32) | eax as u64; let d = ecx as u64; if d == 0 { return Err(Gap::Insn(0x404825)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                fl_a = eax; fl_b = 0xC;
                if fl_a >= fl_b { pc = 0x40485B; continue; }
                pc = 0x40482F;
                continue;
            }
            0x40482F => {
                eax = esp;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(8);
                self.m.w32(esp.wrapping_add(4), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x404844);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1321(&mut r) { self.gen_bt.push(0x404844); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x404820, 0x404844);
                { let v = 0x681DA8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(8);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0xC), (0x622BC4));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x40485B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8c87(&mut r) { self.gen_bt.push(0x40485B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x404820, 0x40485B);
                pc = 0x40485B;
                continue;
            }
            0x40485B => {
                edx = ecx.wrapping_add(ecx.wrapping_mul(2));
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x404868);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ab8(&mut r) { self.gen_bt.push(0x404868); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x404820, 0x404868);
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
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x404ae0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_404ae0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x404AE0, 0);
        let mut pc = 0x404AE0u32;
        loop {
            match pc {
            0x404AE0 => {
                eax = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x611721; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x18));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x404B03);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c2205(&mut r) { self.gen_bt.push(0x404B03); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x404AE0, 0x404B03);
                self.m.w32(esi, (0x61D044));
                edi = esi.wrapping_add(0x54);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x404B18);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_40bd30(&mut r) { self.gen_bt.push(0x404B18); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x404AE0, 0x404B18);
                self.m.w8(esp.wrapping_add(0x14), (1) as u8);
                self.m.w32(esi, (0x644D38));
                self.m.w32(edi, (0x644E84));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x404B2E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c73d1(&mut r) { self.gen_bt.push(0x404B2E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x404AE0, 0x404B2E);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = ebx;
                ecx = (ecx & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                fl_a = ecx; fl_b = ebx;
                if fl_a != fl_b { pc = 0x404B43; continue; }
                pc = 0x404B39;
                continue;
            }
            0x404B39 => {
                { let v = 0x80004005; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x404B43);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401090(&mut r) { self.gen_bt.push(0x404B43); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x404AE0, 0x404B43);
                pc = 0x404B43;
                continue;
            }
            0x404B43 => {
                edx = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(0xC));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x404B4C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x404B4C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x404AE0, 0x404B4C);
                let addo = 0x10;
                eax = eax.wrapping_add(0x10);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x12C), (eax));
                ecx = self.m.r32(esp.wrapping_add(0xC));
                self.m.w32(esi.wrapping_add(0x128), (ebx));
                self.m.w32(esi.wrapping_add(0x118), (ebx));
                self.m.w32(esi.wrapping_add(0x114), (ebx));
                self.m.w32(esi.wrapping_add(0x100), (ebx));
                self.m.w32(esi.wrapping_add(0xD0), (ebx));
                self.m.w32(esi.wrapping_add(0x11C), (2));
                self.m.w32(esi.wrapping_add(0x124), (0xD9));
                self.m.w32(edi.wrapping_add(0x88), (ebx));
                self.m.w32(edi.wrapping_add(0x8C), (ebx));
                self.m.w8(esi.wrapping_add(0x13C), ((ebx & 0xFF)) as u8);
                self.m.w8(esi.wrapping_add(0x135), ((ebx & 0xFF)) as u8);
                self.m.w8(esi.wrapping_add(0x136), ((ebx & 0xFF)) as u8);
                self.m.w8(esi.wrapping_add(0x137), ((ebx & 0xFF)) as u8);
                self.m.w32(esi.wrapping_add(0x138), (ebx));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(esi.wrapping_add(0x134), (1) as u8);
                self.m.w32(esi.wrapping_add(0x120), (0x7FFFFFFF));
                eax = esi;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x404c00 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_404c00(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x404C00, 0);
        let mut pc = 0x404C00u32;
        loop {
            match pc {
            0x404C00 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60A93D; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi.wrapping_add(0x54);
                self.m.w32(esp.wrapping_add(0xC), (esi));
                self.m.w32(esi, (0x644D38));
                self.m.w32(edi, (0x644E84));
                self.m.w32(esp.wrapping_add(0x18), (2));
                fl_a = (((self.m.r8(esi.wrapping_add(0x135)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x404C6A; continue; }
                pc = 0x404C40;
                continue;
            }
            0x404C40 => {
                let tgt = self.m.r32(0x61A640);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x404C46);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x404C46); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x404C00, 0x404C46);
                eax = self.m.r32(esi.wrapping_add(0x138));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x404C6A; continue; }
                pc = 0x404C50;
                continue;
            }
            0x404C50 => {
                eax = self.m.r32(eax.wrapping_add(0x20));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A63C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x404C5A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x404C5A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x404C00, 0x404C5A);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x404C60);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c353f(&mut r) { self.gen_bt.push(0x404C60); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x404C00, 0x404C60);
                self.m.w32(esi.wrapping_add(0x138), (0));
                pc = 0x404C6A;
                continue;
            }
            0x404C6A => {
                self.m.w8(esp.wrapping_add(0x18), (1) as u8);
                eax = self.m.r32(esi.wrapping_add(0x12C));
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
                if (fl_a as i32) > 0 { pc = 0x404C91; continue; }
                pc = 0x404C87;
                continue;
            }
            0x404C87 => {
                ecx = self.m.r32(eax);
                edx = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(4));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x404C91);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x404C91); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x404C00, 0x404C91);
                pc = 0x404C91;
                continue;
            }
            0x404C91 => {
                ecx = edi;
                self.m.w8(esp.wrapping_add(0x18), (0) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x404C9D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_40bde0(&mut r) { self.gen_bt.push(0x404C9D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x404C00, 0x404C9D);
                ecx = esi;
                self.m.w32(esp.wrapping_add(0x18), (0xFFFFFFFF));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x404CAC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c79b7(&mut r) { self.gen_bt.push(0x404CAC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x404C00, 0x404CAC);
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

}
