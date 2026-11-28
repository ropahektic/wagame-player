//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x598b50 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_598b50(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x598B50, 0);
        let mut pc = 0x598B50u32;
        loop {
            match pc {
            0x598B50 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0x640;
                esp = esp.wrapping_sub(0x640);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0xC);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x598B68);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d2902(&mut r) { self.gen_bt.push(0x598B68); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x598B50, 0x598B68);
                ecx = esp.wrapping_add(0x14);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x598B72);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d34c0(&mut r) { self.gen_bt.push(0x598B72); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x598B50, 0x598B72);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(ebp.wrapping_add(8));
                ebx = eax;
                if fl_a == fl_b { pc = 0x598C9A; continue; }
                pc = 0x598B80;
                continue;
            }
            0x598B80 => {
                { let v = 0x3F7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x145);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(esp.wrapping_add(0x14C), (0x22) as u8);
                let tgt = self.m.r32(0x61A558);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x598B9C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x598B9C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x598B50, 0x598B9C);
                ecx = (ecx & !0xFFFF) | (((self.m.r16(0x66BAF8) as u32)) & 0xFFFF);
                esi = eax;
                eax = self.m.r32(0x66BAF4);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                self.m.w32(esp.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x140), (eax));
                self.m.w16(esp.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x144), ((ecx & 0xFFFF)) as u16);
                let addo = 5;
                esi = esi.wrapping_add(5);
                fl_a = esi; fl_b = addo;
                edx = 0x3FD;
                fl_a = edx; fl_b = esi;
                edx = edx.wrapping_sub(esi);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x144);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A450);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x598BD6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x598BD6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x598B50, 0x598BD6);
                ecx = esp.wrapping_add(8);
                let addo = eax;
                esi = esi.wrapping_add(eax);
                fl_a = esi; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(esp.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x144), (0x22) as u8);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let tgt = self.m.r32(0x61A424);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x598BEF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x598BEF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x598B50, 0x598BEF);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x598BF8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5effb6(&mut r) { self.gen_bt.push(0x598BF8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x598B50, 0x598BF8);
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x14), (eax));
                self.m.w32(esp.wrapping_add(0x20), (0x128));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x598C0F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5effbc(&mut r) { self.gen_bt.push(0x598C0F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x598B50, 0x598C0F);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x598C4C; continue; }
                pc = 0x598C13;
                continue;
            }
            0x598C13 => {
                eax = self.m.r32(esp.wrapping_add(0x20));
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(8));
                if fl_a == fl_b { pc = 0x598C32; continue; }
                pc = 0x598C1D;
                continue;
            }
            0x598C1D => {
                edx = self.m.r32(esp.wrapping_add(0xC));
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x598C2C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5effc2(&mut r) { self.gen_bt.push(0x598C2C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x598B50, 0x598C2C);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x598C13; continue; }
                pc = 0x598C30;
                continue;
            }
            0x598C30 => {
                pc = 0x598C4C;
                continue;
            }
            0x598C32 => {
                eax = esp.wrapping_add(0x3C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x144);
                { let v = 0x650F28; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x598C49);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x598C49); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x598B50, 0x598C49);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x598C4C;
                continue;
            }
            0x598C4C => {
                { let v = 0x66BAFC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x66BB00; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x598C5B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3271(&mut r) { self.gen_bt.push(0x598C5B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x598B50, 0x598C5B);
                ecx = self.m.r32(ebx.wrapping_add(4));
                edx = esp.wrapping_add(0x148);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebx.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(ebx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebx.wrapping_add(0xC));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebx.wrapping_add(0x10));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebx.wrapping_add(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x76C;
                edx = edx.wrapping_add(0x76C);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x66BB0C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x598C91);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d692d(&mut r) { self.gen_bt.push(0x598C91); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x598B50, 0x598C91);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x598C97);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d399b(&mut r) { self.gen_bt.push(0x598C97); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x598B50, 0x598C97);
                let addo = 0x34;
                esp = esp.wrapping_add(0x34);
                fl_a = esp; fl_b = addo;
                pc = 0x598C9A;
                continue;
            }
            0x598C9A => {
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

    /// WA 0x598da0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_598da0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x598DA0, 0);
        let mut pc = 0x598DA0u32;
        loop {
            match pc {
            0x598DA0 => {
                eax = self.m.r32(esp.wrapping_add(4));
                { let p = (eax as u64) * (self.m.r32(esp.wrapping_add(8)) as u64); eax = p as u32; edx = (p >> 32) as u32; fl_a = (edx != 0) as u32; fl_b = 0; }
                fl_a = edx & edx; fl_b = 0;
                if fl_a != 0 { pc = 0x598DB1; continue; }
                pc = 0x598DAC;
                continue;
            }
            0x598DAC => {
                fl_a = eax; fl_b = 0xFFFFFFFF;
                if fl_a <= fl_b { pc = 0x598DBB; continue; }
                pc = 0x598DB1;
                continue;
            }
            0x598DB1 => {
                { let v = 0x80070057; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x598DBB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401090(&mut r) { self.gen_bt.push(0x598DBB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x598DA0, 0x598DBB);
                pc = 0x598DBB;
                continue;
            }
            0x598DBB => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x598e30 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_598e30(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x598E30, 0);
        let mut pc = 0x598E30u32;
        loop {
            match pc {
            0x598E30 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = (ebx & !0xFF) | (((self.m.r8(esp.wrapping_add(0x14)) as u32)) & 0xFF);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x18));
                eax = esi;
                edx = eax.wrapping_add(1);
                pc = 0x598E40;
                continue;
            }
            0x598E40 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x598E40; continue; }
                pc = 0x598E49;
                continue;
            }
            0x598E49 => {
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                ebp = eax;
                fl_a = ebp; fl_b = 1;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x598E99; continue; }
                pc = 0x598E52;
                continue;
            }
            0x598E52 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x598E5E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d51a0(&mut r) { self.gen_bt.push(0x598E5E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x598E30, 0x598E5E);
                edi = eax;
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x598E98; continue; }
                pc = 0x598E67;
                continue;
            }
            0x598E67 => {
                fl_a = ebp & ebp; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x598E88; continue; }
                pc = 0x598E6B;
                continue;
            }
            0x598E6B => {
                edx = self.m.r32(esp.wrapping_add(0x18));
                fl_a = edx; fl_b = self.m.r32(esp.wrapping_add(0x14));
                edx = edx.wrapping_sub(self.m.r32(esp.wrapping_add(0x14)));
                ecx = edi;
                esi = ebp;
                pc = 0x598E77;
                continue;
            }
            0x598E77 => {
                self.m.w8(ecx, ((ebx & 0xFF)) as u8);
                self.m.w8(edx.wrapping_add(ecx.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = esi; fl_b = 1;
                esi = esi.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x598E77; continue; }
                pc = 0x598E84;
                continue;
            }
            0x598E84 => {
                esi = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x598E88;
                continue;
            }
            0x598E88 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x598E8F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d51a0(&mut r) { self.gen_bt.push(0x598E8F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x598E30, 0x598E8F);
                edi = eax;
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x598E67; continue; }
                pc = 0x598E98;
                continue;
            }
            0x598E98 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x598E99;
                continue;
            }
            0x598E99 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x598ea0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_598ea0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x598EA0, 0);
        let mut pc = 0x598EA0u32;
        loop {
            match pc {
            0x598EA0 => {
                fl_a = esp; fl_b = 0x50;
                esp = esp.wrapping_sub(0x50);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x58));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x64));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebp.wrapping_add(8);
                ecx = edi.wrapping_add(1);
                pc = 0x598EB4;
                continue;
            }
            0x598EB4 => {
                eax = (eax & !0xFF) | (((self.m.r8(edi) as u32)) & 0xFF);
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x598EB4; continue; }
                pc = 0x598EBD;
                continue;
            }
            0x598EBD => {
                fl_a = edi; fl_b = ecx;
                edi = edi.wrapping_sub(ecx);
                fl_a = edi; fl_b = 1;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x598F70; continue; }
                pc = 0x598EC8;
                continue;
            }
            0x598EC8 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_add(8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x598ED3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d51a0(&mut r) { self.gen_bt.push(0x598ED3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x598EA0, 0x598ED3);
                esi = eax;
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x598F6F; continue; }
                pc = 0x598EE0;
                continue;
            }
            0x598EE0 => {
                fl_a = (((self.m.r8(esi.wrapping_sub(1)) as u32)) & 0xFF); fl_b = ((0x20) & 0xFF);
                if fl_a != fl_b { pc = 0x598F56; continue; }
                pc = 0x598EE6;
                continue;
            }
            0x598EE6 => {
                eax = (eax & !0xFF) | (((self.m.r8(edi.wrapping_add(esi.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x20) & 0xFF);
                if fl_a == fl_b { pc = 0x598EF1; continue; }
                pc = 0x598EED;
                continue;
            }
            0x598EED => {
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x598F56; continue; }
                pc = 0x598EF1;
                continue;
            }
            0x598EF1 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x14);
                { let v = 0x20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x598EFE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x598EFE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x598EA0, 0x598EFE);
                ecx = ebp.wrapping_add(0x26);
                eax = ecx;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                ebp = eax.wrapping_add(1);
                pc = 0x598F10;
                continue;
            }
            0x598F10 => {
                edx = (edx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x598F10; continue; }
                pc = 0x598F19;
                continue;
            }
            0x598F19 => {
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x598F27);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x598F27); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x598EA0, 0x598F27);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x20);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x598F33);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x598F33); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x598EA0, 0x598F33);
                ecx = esi;
                fl_a = ecx; fl_b = ebx;
                ecx = ecx.wrapping_sub(ebx);
                let addo = self.m.r32(esp.wrapping_add(0x80));
                ecx = ecx.wrapping_add(self.m.r32(esp.wrapping_add(0x80)));
                fl_a = ecx; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x2C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x598F4A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x598F4A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x598EA0, 0x598F4A);
                ebp = self.m.r32(esp.wrapping_add(0x90));
                let addo = 0x24;
                esp = esp.wrapping_add(0x24);
                fl_a = esp; fl_b = addo;
                pc = 0x598F58;
                continue;
            }
            0x598F56 => {
                let addo = edi;
                esi = esi.wrapping_add(edi);
                fl_a = esi; fl_b = addo;
                pc = 0x598F58;
                continue;
            }
            0x598F58 => {
                eax = ebp.wrapping_add(8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x598F62);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d51a0(&mut r) { self.gen_bt.push(0x598F62); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x598EA0, 0x598F62);
                esi = eax;
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x598EE0; continue; }
                pc = 0x598F6F;
                continue;
            }
            0x598F6F => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x598F70;
                continue;
            }
            0x598F70 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x50;
                esp = esp.wrapping_add(0x50);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x598f80 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_598f80(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x598F80, 0);
        let mut pc = 0x598F80u32;
        loop {
            match pc {
            0x598F80 => {
                fl_a = esp; fl_b = 0x128;
                esp = esp.wrapping_sub(0x128);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x130));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x662210; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x676238; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(esp.wrapping_add(0x13), (0x70) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x598FA3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3271(&mut r) { self.gen_bt.push(0x598FA3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x598F80, 0x598FA3);
                esi = eax;
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0xC), (esi));
                if fl_a == 0 { pc = 0x5990DE; continue; }
                pc = 0x598FB4;
                continue;
            }
            0x598FB4 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x598FBE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d38a4(&mut r) { self.gen_bt.push(0x598FBE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x598F80, 0x598FBE);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x598FC4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d50f7(&mut r) { self.gen_bt.push(0x598FC4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x598F80, 0x598FC4);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5990D5; continue; }
                pc = 0x598FCF;
                continue;
            }
            0x598FCF => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x598FD1;
                continue;
            }
            0x598FD1 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x20);
                { let v = 0x50; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x598FDE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d87a0(&mut r) { self.gen_bt.push(0x598FDE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x598F80, 0x598FDE);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5990C2; continue; }
                pc = 0x598FE9;
                continue;
            }
            0x598FE9 => {
                eax = esp.wrapping_add(0x1C);
                edx = 0;
                fl_a = 0; fl_b = 0;
                esi = eax.wrapping_add(1);
                pc = 0x598FF2;
                continue;
            }
            0x598FF2 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x598FF2; continue; }
                pc = 0x598FFB;
                continue;
            }
            0x598FFB => {
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                if fl_a == fl_b { pc = 0x599027; continue; }
                pc = 0x598FFF;
                continue;
            }
            0x598FFF => {
                pc = 0x599000;
                continue;
            }
            0x599000 => {
                eax = (eax & !0xFF) | (((self.m.r8(esp.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x1C)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x20) & 0xFF);
                if fl_a <= fl_b { pc = 0x59900E; continue; }
                pc = 0x599008;
                continue;
            }
            0x599008 => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x11) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF).wrapping_sub(0x11)) & 0xFF);
                self.m.w8(esp.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x1C), ((eax & 0xFF)) as u8);
                pc = 0x59900E;
                continue;
            }
            0x59900E => {
                eax = esp.wrapping_add(0x1C);
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                esi = eax.wrapping_add(1);
                pc = 0x599018;
                continue;
            }
            0x599018 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x599018; continue; }
                pc = 0x599021;
                continue;
            }
            0x599021 => {
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                fl_a = edx; fl_b = eax;
                if fl_a < fl_b { pc = 0x599000; continue; }
                pc = 0x599027;
                continue;
            }
            0x599027 => {
                { let v = 0x64; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0xD8);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x1F);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x64; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x84);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x34);
                { let v = 0x676248; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x599051);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d29f4(&mut r) { self.gen_bt.push(0x599051); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x598F80, 0x599051);
                ebx = (ebx & !0xFF) | (((self.m.r8(esp.wrapping_add(0x33)) as u32)) & 0xFF);
                { let v = 0x48; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59905C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ab8(&mut r) { self.gen_bt.push(0x59905C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x598F80, 0x59905C);
                esi = eax;
                { let v = 0x1D; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x98);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi.wrapping_add(8);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(4), (0));
                self.m.w32(esi, (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59907E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d34f0(&mut r) { self.gen_bt.push(0x59907E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x598F80, 0x59907E);
                { let v = 0x1D; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x108);
                self.m.w8(edi.wrapping_add(0x1D), (0) as u8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi.wrapping_add(0x26);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x599095);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d34f0(&mut r) { self.gen_bt.push(0x599095); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x598F80, 0x599095);
                self.m.w8(edi.wrapping_add(0x1D), (0) as u8);
                self.m.w8(esi.wrapping_add(0x44), ((ebx & 0xFF)) as u8);
                eax = self.m.r32(ebp.wrapping_add(4));
                let addo = 0x3C;
                esp = esp.wrapping_add(0x3C);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5990AE; continue; }
                pc = 0x5990A6;
                continue;
            }
            0x5990A6 => {
                self.m.w32(eax.wrapping_add(4), (esi));
                ecx = self.m.r32(ebp.wrapping_add(4));
                self.m.w32(esi, (ecx));
                pc = 0x5990AE;
                continue;
            }
            0x5990AE => {
                self.m.w32(ebp.wrapping_add(4), (esi));
                esi = self.m.r32(esp.wrapping_add(0x14));
                self.m.w8(esp.wrapping_add(0x70), (0) as u8);
                self.m.w8(esp.wrapping_add(0xD4), (0) as u8);
                pc = 0x5990C2;
                continue;
            }
            0x5990C2 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5990C8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d50f7(&mut r) { self.gen_bt.push(0x5990C8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x598F80, 0x5990C8);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x598FD1; continue; }
                pc = 0x5990D3;
                continue;
            }
            0x5990D3 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5990D5;
                continue;
            }
            0x5990D5 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5990DB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d399b(&mut r) { self.gen_bt.push(0x5990DB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x598F80, 0x5990DB);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x5990DE;
                continue;
            }
            0x5990DE => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x128;
                esp = esp.wrapping_add(0x128);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5990f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5990f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5990F0, 0);
        let mut pc = 0x5990F0u32;
        loop {
            match pc {
            0x5990F0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0xC));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(eax.wrapping_add(4));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x599105);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d5646(&mut r) { self.gen_bt.push(0x599105); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5990F0, 0x599105);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59910B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6e67(&mut r) { self.gen_bt.push(0x59910B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5990F0, 0x59910B);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                edi = eax;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x599116);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_599160(&mut r) { self.gen_bt.push(0x599116); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5990F0, 0x599116);
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x599142; continue; }
                pc = 0x59911A;
                continue;
            }
            0x59911A => {
                pc = 0x599120;
                continue;
            }
            0x599120 => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x44)) as u32)) & 0xFF); fl_b = ((0x66) & 0xFF);
                if fl_a != fl_b { pc = 0x599130; continue; }
                pc = 0x599126;
                continue;
            }
            0x599126 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59912E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_598ea0(&mut r) { self.gen_bt.push(0x59912E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5990F0, 0x59912E);
                pc = 0x59913C;
                continue;
            }
            0x599130 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi.wrapping_add(8);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59913C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_598e30(&mut r) { self.gen_bt.push(0x59913C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5990F0, 0x59913C);
                pc = 0x59913C;
                continue;
            }
            0x59913C => {
                esi = self.m.r32(esi);
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x599120; continue; }
                pc = 0x599142;
                continue;
            }
            0x599142 => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x59914F; continue; }
                pc = 0x599146;
                continue;
            }
            0x599146 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59914C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x59914C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5990F0, 0x59914C);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x59914F;
                continue;
            }
            0x59914F => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x599160 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_599160(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x599160, 0);
        let mut pc = 0x599160u32;
        loop {
            match pc {
            0x599160 => {
                fl_a = esp; fl_b = 0xC0;
                esp = esp.wrapping_sub(0xC0);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0xCC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x18;
                esi = 0x676258;
                edi = esp.wrapping_add(0x10);
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                ecx = 0x18;
                esi = 0x6762B8;
                edi = esp.wrapping_add(0x70);
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x599193;
                continue;
            }
            0x599193 => {
                esi = (((self.m.r8(esp.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x10)) as u32) as u8 as i8 as i32) as u32);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59919F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d47b0(&mut r) { self.gen_bt.push(0x59919F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x599160, 0x59919F);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5991C0; continue; }
                pc = 0x5991A6;
                continue;
            }
            0x5991A6 => {
                ebx = (ebx & !0xFF) | (((self.m.r8(esp.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x70)) as u32)) & 0xFF);
                pc = 0x5991B0;
                continue;
            }
            0x5991B0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(eax, ((ebx & 0xFF)) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5991B9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d47b0(&mut r) { self.gen_bt.push(0x5991B9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x599160, 0x5991B9);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5991B0; continue; }
                pc = 0x5991C0;
                continue;
            }
            0x5991C0 => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = 0x5F;
                if fl_a < fl_b { pc = 0x599193; continue; }
                pc = 0x5991C8;
                continue;
            }
            0x5991C8 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0xC0;
                esp = esp.wrapping_add(0xC0);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x599250 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_599250(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x599250, 0);
        let mut pc = 0x599250u32;
        loop {
            match pc {
            0x599250 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x599263; continue; }
                pc = 0x599256;
                continue;
            }
            0x599256 => {
                fl_a = (((self.m.r8(eax.wrapping_add(edx.wrapping_mul(1))) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x599266; continue; }
                pc = 0x59925C;
                continue;
            }
            0x59925C => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x599256; continue; }
                pc = 0x599263;
                continue;
            }
            0x599263 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x599266;
                continue;
            }
            0x599266 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x599270 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_599270(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x599270, 0);
        let mut pc = 0x599270u32;
        loop {
            match pc {
            0x599270 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax.wrapping_add(8), (ecx));
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                self.m.w32(eax.wrapping_add(0x10), (ecx));
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                self.m.w32(eax.wrapping_add(0x18), (ecx));
                self.m.w32(eax.wrapping_add(0x1C), (ecx));
                self.m.w32(eax.wrapping_add(0x20), (ecx));
                ecx = self.m.r32(esp.wrapping_add(4));
                self.m.w32(eax, (0x24));
                self.m.w32(eax.wrapping_add(4), (ecx));
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x599670 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_599670(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x599670, 0);
        let mut pc = 0x599670u32;
        loop {
            match pc {
            0x599670 => {
                eax = self.m.r32(esi.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x599681; continue; }
                pc = 0x599677;
                continue;
            }
            0x599677 => {
                eax = self.m.r32(0x8AC8A0);
                self.m.w32(edi, (eax));
                eax = edi;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x599681 => {
                eax = self.m.r32(eax.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x599691; continue; }
                pc = 0x599688;
                continue;
            }
            0x599688 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59968E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x59968E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x599670, 0x59968E);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x599691;
                continue;
            }
            0x599691 => {
                fl_a = self.m.r32(0x79D654); fl_b = 0;
                if fl_a == fl_b { pc = 0x5996B9; continue; }
                pc = 0x59969A;
                continue;
            }
            0x59969A => {
                eax = self.m.r32(esi.wrapping_add(4));
                fl_a = self.m.r32(eax); fl_b = 0;
                if fl_a == fl_b { pc = 0x5996B9; continue; }
                pc = 0x5996A2;
                continue;
            }
            0x5996A2 => {
                eax = self.m.r32(eax);
                ecx = self.m.r32(eax);
                edx = self.m.r32(ecx.wrapping_add(0x48));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5996AC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5996AC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x599670, 0x5996AC);
                eax = self.m.r32(esi.wrapping_add(4));
                eax = self.m.r32(eax);
                ecx = self.m.r32(eax);
                edx = self.m.r32(ecx.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5996B9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5996B9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x599670, 0x5996B9);
                pc = 0x5996B9;
                continue;
            }
            0x5996B9 => {
                eax = self.m.r32(esi.wrapping_add(4));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5996C2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x5996C2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x599670, 0x5996C2);
                self.m.w32(esi.wrapping_add(4), (0));
                ecx = self.m.r32(0x8AC8A0);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(edi, (ecx));
                eax = edi;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5996e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5996e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5996E0, 0);
        let mut pc = 0x5996E0u32;
        loop {
            match pc {
            0x5996E0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esp.wrapping_add(0xC);
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5996F1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_599930(&mut r) { self.gen_bt.push(0x5996F1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5996E0, 0x5996F1);
                eax = self.m.r32(esp.wrapping_add(0xC));
                ecx = self.m.r32(0x8AC8A0);
                fl_a = eax; fl_b = ecx;
                if fl_a == fl_b { pc = 0x599708; continue; }
                pc = 0x5996FF;
                continue;
            }
            0x5996FF => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(edi, (eax));
                eax = edi;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x599708 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(0x79D654); fl_b = esi;
                if fl_a == fl_b { pc = 0x5997B6; continue; }
                pc = 0x599716;
                continue;
            }
            0x599716 => {
                fl_a = self.m.r32(ebx.wrapping_add(4)); fl_b = esi;
                if fl_a != fl_b { pc = 0x599754; continue; }
                pc = 0x59971B;
                continue;
            }
            0x59971B => {
                ecx = self.m.r32(0x8ACE8C);
                eax = ecx;
                eax = eax & 0xF;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                edx = eax.wrapping_mul(4).wrapping_add(0x8ACE98);
                self.m.w32(edi, (edx));
                eax = edx;
                self.m.w32(eax, (0x82A));
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w32(0x8ACE8C, (ecx));
                ecx = self.m.r32(edi);
                self.m.w32(ecx.wrapping_add(4), (esi));
                edx = self.m.r32(edi);
                self.m.w32(edx.wrapping_add(8), (esi));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = edi;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x599754 => {
                eax = self.m.r32(ebx.wrapping_add(4));
                ecx = self.m.r32(eax);
                edx = self.m.r32(0x697704);
                fl_c = ((edx as u64) >> (32 - 6)) as u32 & 1;
                edx = edx.wrapping_shl(6 & 31);
                fl_a = edx; fl_b = 0;
                eax = 0x51EB851F;
                { let p = (eax as u64) * (edx as u64); eax = p as u32; edx = (p >> 32) as u32; fl_a = (edx != 0) as u32; fl_b = 0; }
                fl_c = (edx >> (5 - 1)) & 1;
                edx = (edx >> (5 & 31));
                fl_a = edx; fl_b = 0;
                eax = (((self.m.r16(edx.wrapping_mul(2).wrapping_add(0x697680)) as u32) as u16 as i16 as i32) as u32);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebp.wrapping_add(0x3C));
                let tgt = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59977E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x59977E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5996E0, 0x59977E);
                edx = self.m.r32(ebx.wrapping_add(4));
                eax = self.m.r32(edx);
                edx = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(eax);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ecx.wrapping_add(0x30));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x599792);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x599792); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5996E0, 0x599792);
                fl_a = eax; fl_b = esi;
                self.m.w32(0x79D648, (eax));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == fl_b { pc = 0x5997B0; continue; }
                pc = 0x59979C;
                continue;
            }
            0x59979C => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x676374; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5997A9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4e3190(&mut r) { self.gen_bt.push(0x5997A9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5996E0, 0x5997A9);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = edi;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5997B0 => {
                ecx = self.m.r32(0x8AC8A0);
                pc = 0x5997B6;
                continue;
            }
            0x5997B6 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(edi, (ecx));
                eax = edi;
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

    /// WA 0x599930 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_599930(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x599930, 0);
        let mut pc = 0x599930u32;
        loop {
            match pc {
            0x599930 => {
                fl_a = self.m.r32(0x79D654); fl_b = 0;
                if fl_a != fl_b { pc = 0x599943; continue; }
                pc = 0x599939;
                continue;
            }
            0x599939 => {
                eax = self.m.r32(0x8AC8A0);
                self.m.w32(esi, (eax));
                eax = esi;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x599943 => {
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x599986; continue; }
                pc = 0x599949;
                continue;
            }
            0x599949 => {
                ecx = self.m.r32(0x8ACE8C);
                eax = ecx;
                eax = eax & 0xF;
                fl_a = eax; fl_b = 0;
                edx = eax.wrapping_add(eax.wrapping_mul(2));
                eax = edx.wrapping_mul(4).wrapping_add(0x8ACE98);
                self.m.w32(esi, (eax));
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w32(0x8ACE8C, (ecx));
                ecx = eax;
                self.m.w32(ecx, (0x82A));
                edx = self.m.r32(esi);
                self.m.w32(edx.wrapping_add(4), (0));
                eax = self.m.r32(esi);
                self.m.w32(eax.wrapping_add(8), (0));
                eax = esi;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x599986 => {
                ecx = self.m.r32(eax.wrapping_add(4));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x34));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x599995);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x599995); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x599930, 0x599995);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(0x79D648, (eax));
                if fl_a == 0 { pc = 0x5999AE; continue; }
                pc = 0x59999E;
                continue;
            }
            0x59999E => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6763CC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5999AB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4e3190(&mut r) { self.gen_bt.push(0x5999AB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x599930, 0x5999AB);
                eax = esi;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5999AE => {
                ecx = self.m.r32(0x8AC8A0);
                self.m.w32(esi, (ecx));
                eax = esi;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x599b40 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_599b40(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x599B40, 0);
        let mut pc = 0x599B40u32;
        loop {
            match pc {
            0x599B40 => {
                fl_a = esp; fl_b = 0x468;
                esp = esp.wrapping_sub(0x468);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(0x79D654); fl_b = edi;
                if fl_a != fl_b { pc = 0x599B64; continue; }
                pc = 0x599B51;
                continue;
            }
            0x599B51 => {
                eax = self.m.r32(0x8AC8A0);
                self.m.w32(esi, (eax));
                eax = esi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x468;
                esp = esp.wrapping_add(0x468);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x599B64 => {
                ecx = self.m.r32(esp.wrapping_add(0x474));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A6A8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x599B79);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x599B79); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x599B40, 0x599B79);
                ebp = eax;
                fl_a = ebp; fl_b = edi;
                if fl_a != fl_b { pc = 0x599BC2; continue; }
                pc = 0x599B7F;
                continue;
            }
            0x599B7F => {
                ecx = self.m.r32(0x8ACE8C);
                eax = ecx;
                eax = eax & 0xF;
                fl_a = eax; fl_b = 0;
                edx = eax.wrapping_add(eax.wrapping_mul(2));
                eax = edx.wrapping_mul(4).wrapping_add(0x8ACE98);
                self.m.w32(esi, (eax));
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w32(0x8ACE8C, (ecx));
                ecx = eax;
                self.m.w32(ecx, (0x82B));
                edx = self.m.r32(esi);
                self.m.w32(edx.wrapping_add(4), (0x67644C));
                eax = self.m.r32(esi);
                self.m.w32(eax.wrapping_add(8), (edi));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x468;
                esp = esp.wrapping_add(0x468);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x599BC2 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(0x61A6A4);
                { let v = 0x20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x44);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x54), (0x45564157));
                let tgt = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x599BDC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x599BDC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x599B40, 0x599BDC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x599C2C; continue; }
                pc = 0x599BE0;
                continue;
            }
            0x599BE0 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A6B4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x599BE8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x599BE8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x599B40, 0x599BE8);
                ecx = self.m.r32(0x8ACE8C);
                eax = ecx;
                eax = eax & 0xF;
                fl_a = eax; fl_b = 0;
                edx = eax.wrapping_add(eax.wrapping_mul(2));
                eax = edx.wrapping_mul(4).wrapping_add(0x8ACE98);
                self.m.w32(esi, (eax));
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w32(0x8ACE8C, (ecx));
                ecx = eax;
                self.m.w32(ecx, (0x82C));
                edx = self.m.r32(esi);
                self.m.w32(edx.wrapping_add(4), (0x676458));
                eax = self.m.r32(esi);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax.wrapping_add(8), (edi));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x468;
                esp = esp.wrapping_add(0x468);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x599C2C => {
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x40);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x30);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x38), (0x20746D66));
                let tgt = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x599C43);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x599C43); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x599B40, 0x599C43);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x599C6F; continue; }
                pc = 0x599C47;
                continue;
            }
            0x599C47 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A6B4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x599C4F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x599C4F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x599B40, 0x599C4F);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x599C50;
                continue;
            }
            0x599C50 => {
                { let v = 0x676458; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x599C55;
                continue;
            }
            0x599C55 => {
                { let v = 0x82C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x599C61);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_427180(&mut r) { self.gen_bt.push(0x599C61); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x599B40, 0x599C61);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x468;
                esp = esp.wrapping_add(0x468);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x599C6F => {
                eax = self.m.r32(esp.wrapping_add(0x2C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                eax = esp.wrapping_add(0x78);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A6AC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x599C82);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x599C82); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x599B40, 0x599C82);
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x599CBD; continue; }
                pc = 0x599C86;
                continue;
            }
            0x599C86 => {
                ecx = esp.wrapping_add(0x74);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x599C90);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x599C90); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x599B40, 0x599C90);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A6B4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x599C9C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x599C9C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x599B40, 0x599C9C);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x676464; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x82C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x599CAF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_427180(&mut r) { self.gen_bt.push(0x599CAF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x599B40, 0x599CAF);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x468;
                esp = esp.wrapping_add(0x468);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x599CBD => {
                edx = self.m.r32(esp.wrapping_add(0x78));
                ecx = self.m.r32(esp.wrapping_add(0x7C));
                eax = self.m.r32(esp.wrapping_add(0x74));
                fl_a = (((eax & 0xFFFF)) & 0xFFFF); fl_b = ((1) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0x14), (edx));
                edx = self.m.r32(esp.wrapping_add(0x80));
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                ecx = (ecx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0x84)) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0x10), (eax));
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                self.m.w16(esp.wrapping_add(0x20), ((ecx & 0xFFFF)) as u16);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x599D1A; continue; }
                pc = 0x599CF5;
                continue;
            }
            0x599CF5 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A6B4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x599CFC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x599CFC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x599B40, 0x599CFC);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x82D; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x599D0C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_427180(&mut r) { self.gen_bt.push(0x599D0C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x599B40, 0x599D0C);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x468;
                esp = esp.wrapping_add(0x468);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x599D1A => {
                edx = esp.wrapping_add(0x2C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A6B0);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x599D26);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x599D26); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x599B40, 0x599D26);
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x40);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x30);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x38), (0x61746164));
                let tgt = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x599D3D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x599D3D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x599B40, 0x599D3D);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x599D51; continue; }
                pc = 0x599D41;
                continue;
            }
            0x599D41 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A6B4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x599D4A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x599D4A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x599B40, 0x599D4A);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x599C50;
                continue;
            }
            0x599D51 => {
                edi = self.m.r32(esp.wrapping_add(0x2C));
                fl_a = edi & edi; fl_b = 0;
                ebx = edi;
                if fl_a != 0 { pc = 0x599D6A; continue; }
                pc = 0x599D5B;
                continue;
            }
            0x599D5B => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A6B4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x599D63);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x599D63); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x599B40, 0x599D63);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x599C55;
                continue;
            }
            0x599D6A => {
                { let v = 0xE2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x54);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x599D78);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_599270(&mut r) { self.gen_bt.push(0x599D78); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x599B40, 0x599D78);
                fl_a = self.m.r32(0x7A0854); fl_b = 0;
                if fl_a == fl_b { pc = 0x599D93; continue; }
                pc = 0x599D81;
                continue;
            }
            0x599D81 => {
                fl_a = self.m.r32(esp.wrapping_add(0x480)); fl_b = 0;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x599D93; continue; }
                pc = 0x599D8B;
                continue;
            }
            0x599D8B => {
                { let v = (self.m.r32(esp.wrapping_add(0x54)) | 0x8000); self.m.w32(esp.wrapping_add(0x54), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x54)); fl_b = 0;
                pc = 0x599D93;
                continue;
            }
            0x599D93 => {
                self.m.w32(esp.wrapping_add(0x58), (edi));
                edi = self.m.r32(esp.wrapping_add(0x478));
                eax = self.m.r32(edi.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                edx = esp.wrapping_add(0x10);
                self.m.w32(esp.wrapping_add(0x60), (edx));
                if fl_a == 0 { pc = 0x599DD0; continue; }
                pc = 0x599DAD;
                continue;
            }
            0x599DAD => {
                eax = self.m.r32(eax.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x599DBD; continue; }
                pc = 0x599DB4;
                continue;
            }
            0x599DB4 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x599DBA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x599DBA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x599B40, 0x599DBA);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x599DBD;
                continue;
            }
            0x599DBD => {
                eax = self.m.r32(edi.wrapping_add(4));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x599DC6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x599DC6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x599B40, 0x599DC6);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(edi.wrapping_add(4), (0));
                pc = 0x599DD0;
                continue;
            }
            0x599DD0 => {
                { let v = 0x20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x599DD7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ab8(&mut r) { self.gen_bt.push(0x599DD7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x599B40, 0x599DD7);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                edi = eax;
                eax = self.m.r32(0x79D654);
                ecx = self.m.r32(eax);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x58);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ecx.wrapping_add(0xC));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x599DF1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x599DF1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x599B40, 0x599DF1);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(0x79D648, (eax));
                if fl_a == 0 { pc = 0x599E2D; continue; }
                pc = 0x599DFA;
                continue;
            }
            0x599DFA => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x599E00);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x599E00); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x599B40, 0x599E00);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A6B4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x599E0C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x599E0C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x599B40, 0x599E0C);
                ecx = self.m.r32(0x79D648);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x676354; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x599E1F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4e3190(&mut r) { self.gen_bt.push(0x599E1F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x599B40, 0x599E1F);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x468;
                esp = esp.wrapping_add(0x468);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x599E2D => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A69C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x599E38);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x599E38); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x599B40, 0x599E38);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x30);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x1C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x38), (ebx));
                eax = self.m.r32(edi);
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(0x2C));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x599E59);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x599E59); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x599B40, 0x599E59);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(0x79D648, (eax));
                if fl_a == 0 { pc = 0x599E8B; continue; }
                pc = 0x599E62;
                continue;
            }
            0x599E62 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x599E68);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x599E68); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x599B40, 0x599E68);
                eax = self.m.r32(0x79D648);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x676414; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x599E7D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4e3190(&mut r) { self.gen_bt.push(0x599E7D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x599B40, 0x599E7D);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x468;
                esp = esp.wrapping_add(0x468);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x599E8B => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A6AC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x599E98);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x599E98); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x599B40, 0x599E98);
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x599EBA; continue; }
                pc = 0x599E9C;
                continue;
            }
            0x599E9C => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x599EA2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x599EA2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x599B40, 0x599EA2);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A6B4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x599EAE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x599EAE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x599B40, 0x599EAE);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x676464; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x599C55;
                continue;
            }
            0x599EBA => {
                eax = self.m.r32(edi);
                ecx = self.m.r32(esp.wrapping_add(0xC));
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(0x4C));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x599ECE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x599ECE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x599B40, 0x599ECE);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(0x79D648, (eax));
                if fl_a == 0 { pc = 0x599EF2; continue; }
                pc = 0x599ED7;
                continue;
            }
            0x599ED7 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x676430; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x599EE4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4e3190(&mut r) { self.gen_bt.push(0x599EE4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x599B40, 0x599EE4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x468;
                esp = esp.wrapping_add(0x468);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x599EF2 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A6B4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x599EFB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x599EFB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x599B40, 0x599EFB);
                ebp = self.m.r32(esp.wrapping_add(0x47C));
                eax = ebp;
                edx = eax.wrapping_add(1);
                pc = 0x599F07;
                continue;
            }
            0x599F07 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x599F07; continue; }
                pc = 0x599F10;
                continue;
            }
            0x599F10 => {
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x599F1B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x599F1B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x599B40, 0x599F1B);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(edi.wrapping_add(4), (eax));
                ecx = ebp;
                edx = eax;
                pc = 0x599F25;
                continue;
            }
            0x599F25 => {
                eax = (eax & !0xFF) | (((self.m.r8(ecx) as u32)) & 0xFF);
                self.m.w8(edx, ((eax & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x599F25; continue; }
                pc = 0x599F33;
                continue;
            }
            0x599F33 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(edi.wrapping_add(8), (eax));
                ecx = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(edi.wrapping_add(0xC), (ecx));
                edx = self.m.r32(esp.wrapping_add(0x18));
                self.m.w32(edi.wrapping_add(0x10), (edx));
                eax = self.m.r32(esp.wrapping_add(0x1C));
                edx = self.m.r32(esp.wrapping_add(0x478));
                self.m.w32(edi.wrapping_add(0x14), (eax));
                ecx = (ecx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0x20)) as u32)) & 0xFFFF);
                self.m.w32(edi.wrapping_add(0x1C), (ebx));
                self.m.w16(edi.wrapping_add(0x18), ((ecx & 0xFFFF)) as u16);
                self.m.w32(edx.wrapping_add(4), (edi));
                eax = self.m.r32(0x8AC8A0);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi, (eax));
                eax = esi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x468;
                esp = esp.wrapping_add(0x468);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x59a290 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_59a290(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x59A290, 0);
        let mut pc = 0x59A290u32;
        loop {
            match pc {
            0x59A290 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x609E58; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                eax = self.m.r32(edi.wrapping_add(0x14));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59A2B5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x59A2B5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x59A290, 0x59A2B5);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(edi.wrapping_add(0x14), (ebx));
                self.m.w32(esp.wrapping_add(8), (ebx));
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                eax = (self.m.r16(esp.wrapping_add(0x24)) as u32);
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x28), (ebx));
                let tgt = self.m.r32(0x61A3B4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59A2D8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x59A2D8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x59A290, 0x59A2D8);
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x59A320; continue; }
                pc = 0x59A2DC;
                continue;
            }
            0x59A2DC => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esp.wrapping_add(0x10);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59A2E7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_59b180(&mut r) { self.gen_bt.push(0x59A2E7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x59A290, 0x59A2E7);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x59A320; continue; }
                pc = 0x59A2EB;
                continue;
            }
            0x59A2EB => {
                ecx = self.m.r32(esp.wrapping_add(0x28));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esi;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx.wrapping_add(2);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59A2FC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_59a400(&mut r) { self.gen_bt.push(0x59A2FC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x59A290, 0x59A2FC);
                ebx = (ebx & !0xFF) | (((eax & 0xFF)) & 0xFF);
                eax = self.m.r32(esp.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59A308);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x59A308); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x59A290, 0x59A308);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | (((ebx & 0xFF)) & 0xFF);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp.wrapping_add(0xC));
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x59A320 => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59A32A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x59A32A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x59A290, 0x59A32A);
                ecx = self.m.r32(esp.wrapping_add(0x18));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x59a350 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_59a350(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x59A350, 0);
        let mut pc = 0x59A350u32;
        loop {
            match pc {
            0x59A350 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x609E58; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                eax = self.m.r32(esi.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59A372);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x59A372); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x59A350, 0x59A372);
                eax = 0;
                fl_a = 0; fl_b = 0;
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x14), (eax));
                self.m.w32(esp.wrapping_add(4), (eax));
                self.m.w32(esp.wrapping_add(8), (eax));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                eax = self.m.r32(esp.wrapping_add(0x20));
                edi = esp.wrapping_add(4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59A393);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_59b100(&mut r) { self.gen_bt.push(0x59A393); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x59A350, 0x59A393);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x59A3D1; continue; }
                pc = 0x59A398;
                continue;
            }
            0x59A398 => {
                eax = self.m.r32(esp.wrapping_add(0x20));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(8);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0xA;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59A3AE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_59a400(&mut r) { self.gen_bt.push(0x59A3AE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x59A350, 0x59A3AE);
                edx = self.m.r32(esp.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = (ebx & !0xFF) | (((eax & 0xFF)) & 0xFF);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59A3BA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x59A3BA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x59A350, 0x59A3BA);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                eax = (eax & !0xFF) | (((ebx & 0xFF)) & 0xFF);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp.wrapping_add(0xC));
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x59A3D1 => {
                eax = self.m.r32(esp.wrapping_add(4));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59A3DB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x59A3DB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x59A350, 0x59A3DB);
                ecx = self.m.r32(esp.wrapping_add(0x10));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                eax = (eax & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x59a400 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_59a400(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x59A400, 0);
        let mut pc = 0x59A400u32;
        loop {
            match pc {
            0x59A400 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x18));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = edi.wrapping_add(0x14);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59A417);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_59a5d0(&mut r) { self.gen_bt.push(0x59A417); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x59A400, 0x59A417);
                ebx = eax;
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x59A583; continue; }
                pc = 0x59A421;
                continue;
            }
            0x59A421 => {
                eax = self.m.r32(esp.wrapping_add(0x20));
                fl_a = self.m.r32(eax); fl_b = 0;
                if fl_a != fl_b { pc = 0x59A43C; continue; }
                pc = 0x59A42A;
                continue;
            }
            0x59A42A => {
                ecx = (ecx & !0xFFFF) | ((8) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = (((self.m.r16(ebx.wrapping_add(0xE)) as u32)) & 0xFFFF);
                edx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                edx = edx & 0x18;
                fl_a = edx; fl_b = 0;
                let addo = 8;
                edx = edx.wrapping_add(8);
                fl_a = edx; fl_b = addo;
                self.m.w32(eax, (edx));
                pc = 0x59A43C;
                continue;
            }
            0x59A43C => {
                ecx = self.m.r32(ebx.wrapping_add(8));
                edx = self.m.r32(ebx.wrapping_add(4));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = edi.wrapping_add(4);
                edi = self.m.r32(eax);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59A44E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_59b1e0(&mut r) { self.gen_bt.push(0x59A44E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x59A400, 0x59A44E);
                eax = (self.m.r16(ebx.wrapping_add(0xE)) as u32);
                edi = self.m.r32(ebx.wrapping_add(0x10));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x14), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59A45F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x59A45F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x59A400, 0x59A45F);
                ebx = self.m.r32(esp.wrapping_add(0x24));
                eax = self.m.r32(ebx);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = 8;
                if fl_a == fl_b { pc = 0x59A476; continue; }
                pc = 0x59A46D;
                continue;
            }
            0x59A46D => {
                fl_a = eax; fl_b = 0x20;
                if fl_a != fl_b { pc = 0x59A583; continue; }
                pc = 0x59A476;
                continue;
            }
            0x59A476 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                let addo = 0xFFFFFFFF;
                ecx = ecx.wrapping_add(0xFFFFFFFF);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 0x1F;
                if fl_a > fl_b { pc = 0x59A583; continue; }
                pc = 0x59A486;
                continue;
            }
            0x59A486 => {
                ecx = (self.m.r8(ecx.wrapping_add(0x59A5A8)) as u32);
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x59A590));
                continue;
            }
            0x59A494 => {
                edx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59A4A0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_59a8b0(&mut r) { self.gen_bt.push(0x59A4A0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x59A400, 0x59A4A0);
                edx = self.m.r32(ebx);
                eax = self.m.r32(esp.wrapping_add(0x18));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax.wrapping_add(0x18), (edx));
                eax = (eax & !0xFF) | ((1) & 0xFF);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x59A4B3 => {
                fl_a = edi & edi; fl_b = 0;
                edi = self.m.r32(esp.wrapping_add(0x1C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != 0 { pc = 0x59A4D9; continue; }
                pc = 0x59A4BC;
                continue;
            }
            0x59A4BC => {
                eax = self.m.r32(ebp);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59A4C6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_59aaa0(&mut r) { self.gen_bt.push(0x59A4C6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x59A400, 0x59A4C6);
                edx = self.m.r32(ebx);
                eax = self.m.r32(esp.wrapping_add(0x18));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax.wrapping_add(0x18), (edx));
                eax = (eax & !0xFF) | ((1) & 0xFF);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x59A4D9 => {
                ecx = self.m.r32(ebp);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59A4E3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_59abb0(&mut r) { self.gen_bt.push(0x59A4E3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x59A400, 0x59A4E3);
                edx = self.m.r32(ebx);
                eax = self.m.r32(esp.wrapping_add(0x18));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax.wrapping_add(0x18), (edx));
                eax = (eax & !0xFF) | ((1) & 0xFF);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x59A4F6 => {
                fl_a = edi & edi; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != 0 { pc = 0x59A51C; continue; }
                pc = 0x59A4FB;
                continue;
            }
            0x59A4FB => {
                edx = self.m.r32(ebp);
                edi = self.m.r32(esp.wrapping_add(0x20));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59A509);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_59ae00(&mut r) { self.gen_bt.push(0x59A509); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x59A400, 0x59A509);
                edx = self.m.r32(ebx);
                eax = self.m.r32(esp.wrapping_add(0x18));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax.wrapping_add(0x18), (edx));
                eax = (eax & !0xFF) | ((1) & 0xFF);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x59A51C => {
                eax = self.m.r32(ebp);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x28));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59A52A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_59aea0(&mut r) { self.gen_bt.push(0x59A52A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x59A400, 0x59A52A);
                edx = self.m.r32(ebx);
                eax = self.m.r32(esp.wrapping_add(0x18));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax.wrapping_add(0x18), (edx));
                eax = (eax & !0xFF) | ((1) & 0xFF);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x59A53D => {
                fl_a = eax; fl_b = 0x20;
                if fl_a != fl_b { pc = 0x59A583; continue; }
                pc = 0x59A542;
                continue;
            }
            0x59A542 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x20));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59A54C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_59aff0(&mut r) { self.gen_bt.push(0x59A54C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x59A400, 0x59A54C);
                edx = self.m.r32(ebx);
                eax = self.m.r32(esp.wrapping_add(0x18));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax.wrapping_add(0x18), (edx));
                eax = (eax & !0xFF) | ((1) & 0xFF);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x59A55F => {
                fl_a = eax; fl_b = 0x20;
                if fl_a != fl_b { pc = 0x59A583; continue; }
                pc = 0x59A564;
                continue;
            }
            0x59A564 => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59A570);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_59b090(&mut r) { self.gen_bt.push(0x59A570); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x59A400, 0x59A570);
                edx = self.m.r32(ebx);
                eax = self.m.r32(esp.wrapping_add(0x18));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax.wrapping_add(0x18), (edx));
                eax = (eax & !0xFF) | ((1) & 0xFF);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x59A583 => {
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

    /// WA 0x59a5d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_59a5d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x59A5D0, 0);
        let mut pc = 0x59A5D0u32;
        loop {
            match pc {
            0x59A5D0 => {
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x20));
                fl_a = ebp; fl_b = 2;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x59A630; continue; }
                pc = 0x59A5DF;
                continue;
            }
            0x59A5DF => {
                eax = self.m.r32(esi);
                ecx = (ecx & !0xFFFF) | (((self.m.r8(eax.wrapping_add(1)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((self.m.r8(eax) as u32)) & 0xFFFF);
                fl_c = (((((ecx & 0xFFFF)) & 0xFFFF) as u64) >> (16 - 8)) as u32 & 1;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF).wrapping_shl(8 & 31)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = (((edx & 0xFFFF)) & 0xFFFF);
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF).wrapping_add((edx & 0xFFFF))) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = addo;
                edx = (ecx & 0xFFFF);
                ecx = eax.wrapping_add(0xA);
                self.m.w32(esi, (ecx));
                eax = (self.m.r8(ecx.wrapping_add(3)) as u32);
                edi = (self.m.r8(ecx.wrapping_add(2)) as u32);
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                edi = (self.m.r8(ecx.wrapping_add(1)) as u32);
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                edi = (self.m.r8(ecx) as u32);
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = ((0x4D42) & 0xFFFF);
                self.m.w32(esi, (ecx));
                ebx = eax;
                if fl_a == fl_b { pc = 0x59A634; continue; }
                pc = 0x59A625;
                continue;
            }
            0x59A625 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x59A630 => {
                ebx = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x59A634;
                continue;
            }
            0x59A634 => {
                { let v = 0x28; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59A63B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ab8(&mut r) { self.gen_bt.push(0x59A63B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x59A5D0, 0x59A63B);
                ecx = self.m.r32(esi);
                edx = (self.m.r8(ecx.wrapping_add(2)) as u32);
                edi = eax;
                eax = (self.m.r8(ecx.wrapping_add(3)) as u32);
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = (self.m.r8(ecx.wrapping_add(1)) as u32);
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = (self.m.r8(ecx) as u32);
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esi, (ecx));
                self.m.w32(edi, (eax));
                ecx = self.m.r32(esi);
                eax = (self.m.r8(ecx.wrapping_add(3)) as u32);
                edx = (self.m.r8(ecx.wrapping_add(2)) as u32);
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = (self.m.r8(ecx.wrapping_add(1)) as u32);
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = (self.m.r8(ecx) as u32);
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esi, (ecx));
                self.m.w32(edi.wrapping_add(4), (eax));
                ecx = self.m.r32(esi);
                eax = (self.m.r8(ecx.wrapping_add(3)) as u32);
                edx = (self.m.r8(ecx.wrapping_add(2)) as u32);
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = (self.m.r8(ecx.wrapping_add(1)) as u32);
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = (self.m.r8(ecx) as u32);
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esi, (ecx));
                self.m.w32(edi.wrapping_add(8), (eax));
                eax = self.m.r32(esi);
                ecx = (self.m.r8(eax.wrapping_add(1)) as u32);
                edx = (self.m.r8(eax) as u32);
                fl_c = (((((ecx & 0xFFFF)) & 0xFFFF) as u64) >> (16 - 8)) as u32 & 1;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF).wrapping_shl(8 & 31)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = (((edx & 0xFFFF)) & 0xFFFF);
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF).wrapping_add((edx & 0xFFFF))) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = addo;
                let addo = 2;
                eax = eax.wrapping_add(2);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi, (eax));
                ecx = (ecx & 0xFFFF);
                self.m.w16(edi.wrapping_add(0xC), ((ecx & 0xFFFF)) as u16);
                eax = self.m.r32(esi);
                ecx = (self.m.r8(eax.wrapping_add(1)) as u32);
                edx = (self.m.r8(eax) as u32);
                fl_c = (((((ecx & 0xFFFF)) & 0xFFFF) as u64) >> (16 - 8)) as u32 & 1;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF).wrapping_shl(8 & 31)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = (((edx & 0xFFFF)) & 0xFFFF);
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF).wrapping_add((edx & 0xFFFF))) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = addo;
                let addo = 2;
                eax = eax.wrapping_add(2);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi, (eax));
                ecx = (ecx & 0xFFFF);
                self.m.w16(edi.wrapping_add(0xE), ((ecx & 0xFFFF)) as u16);
                ecx = self.m.r32(esi);
                eax = (self.m.r8(ecx.wrapping_add(3)) as u32);
                edx = (self.m.r8(ecx.wrapping_add(2)) as u32);
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = (self.m.r8(ecx.wrapping_add(1)) as u32);
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = (self.m.r8(ecx) as u32);
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi, (ecx));
                self.m.w32(edi.wrapping_add(0x10), (eax));
                ecx = self.m.r32(esi);
                eax = (self.m.r8(ecx.wrapping_add(3)) as u32);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                edx = (self.m.r8(ecx.wrapping_add(2)) as u32);
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = (self.m.r8(ecx.wrapping_add(1)) as u32);
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = (self.m.r8(ecx) as u32);
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esi, (ecx));
                self.m.w32(edi.wrapping_add(0x14), (eax));
                ecx = self.m.r32(esi);
                eax = (self.m.r8(ecx.wrapping_add(3)) as u32);
                edx = (self.m.r8(ecx.wrapping_add(2)) as u32);
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = (self.m.r8(ecx.wrapping_add(1)) as u32);
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = (self.m.r8(ecx) as u32);
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esi, (ecx));
                self.m.w32(edi.wrapping_add(0x18), (eax));
                ecx = self.m.r32(esi);
                eax = (self.m.r8(ecx.wrapping_add(3)) as u32);
                edx = (self.m.r8(ecx.wrapping_add(2)) as u32);
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = (self.m.r8(ecx.wrapping_add(1)) as u32);
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = (self.m.r8(ecx) as u32);
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esi, (ecx));
                self.m.w32(edi.wrapping_add(0x1C), (eax));
                ecx = self.m.r32(esi);
                eax = (self.m.r8(ecx.wrapping_add(3)) as u32);
                edx = (self.m.r8(ecx.wrapping_add(2)) as u32);
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = (self.m.r8(ecx.wrapping_add(1)) as u32);
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = (self.m.r8(ecx) as u32);
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esi, (ecx));
                self.m.w32(edi.wrapping_add(0x20), (eax));
                ecx = self.m.r32(esi);
                eax = (self.m.r8(ecx.wrapping_add(3)) as u32);
                edx = (self.m.r8(ecx.wrapping_add(2)) as u32);
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = (self.m.r8(ecx.wrapping_add(1)) as u32);
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = (self.m.r8(ecx) as u32);
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esi, (ecx));
                self.m.w32(edi.wrapping_add(0x24), (eax));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edi); fl_b = 0x28;
                if fl_a < fl_b { pc = 0x59A809; continue; }
                pc = 0x59A7E6;
                continue;
            }
            0x59A7E6 => {
                fl_a = (((self.m.r16(edi.wrapping_add(0xE)) as u32)) & 0xFFFF); fl_b = ((8) & 0xFFFF);
                if fl_a > fl_b { pc = 0x59A7FB; continue; }
                pc = 0x59A7ED;
                continue;
            }
            0x59A7ED => {
                eax = self.m.r32(esp.wrapping_add(0x20));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59A7FB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_59a820(&mut r) { self.gen_bt.push(0x59A7FB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x59A5D0, 0x59A7FB);
                pc = 0x59A7FB;
                continue;
            }
            0x59A7FB => {
                fl_a = ebp; fl_b = 2;
                if fl_a == fl_b { pc = 0x59A807; continue; }
                pc = 0x59A800;
                continue;
            }
            0x59A800 => {
                fl_a = ebx; fl_b = eax;
                ebx = ebx.wrapping_sub(eax);
                fl_a = ebx; fl_b = 0x36;
                ebx = ebx.wrapping_sub(0x36);
                let addo = ebx;
                { let v = (self.m.r32(esi).wrapping_add(ebx)); self.m.w32(esi, v); }
                fl_a = self.m.r32(esi); fl_b = addo;
                pc = 0x59A807;
                continue;
            }
            0x59A807 => {
                eax = edi;
                pc = 0x59A809;
                continue;
            }
            0x59A809 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x59a820 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_59a820(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x59A820, 0);
        let mut pc = 0x59A820u32;
        loop {
            match pc {
            0x59A820 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ecx.wrapping_add(0x20));
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x59A835; continue; }
                pc = 0x59A82B;
                continue;
            }
            0x59A82B => {
                ecx = (ecx & !0xFF) | (((self.m.r8(ecx.wrapping_add(0xE)) as u32)) & 0xFF);
                edi = 1;
                edi = edi.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = edi; fl_b = 0;
                pc = 0x59A835;
                continue;
            }
            0x59A835 => {
                esi = self.m.r32(eax);
                ebx = edi.wrapping_mul(4);
                ecx = ebx.wrapping_add(esi.wrapping_mul(1));
                { let v = 0x400; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x10), (ebx));
                self.m.w32(eax, (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59A851);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x59A851); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x59A820, 0x59A851);
                edx = self.m.r32(esp.wrapping_add(0x18));
                self.m.w32(edx, (eax));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x59A89E; continue; }
                pc = 0x59A860;
                continue;
            }
            0x59A860 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esi;
                ecx = eax.wrapping_add(1);
                fl_a = ebp; fl_b = eax;
                ebp = ebp.wrapping_sub(eax);
                eax = (eax & !0xFF) | ((0xFF) & 0xFF);
                pc = 0x59A870;
                continue;
            }
            0x59A870 => {
                ebx = (self.m.r8(esi.wrapping_add(edx.wrapping_mul(4))) as u32);
                self.m.w8(ecx.wrapping_sub(1), ((ebx & 0xFF)) as u8);
                ebx = (self.m.r8(ecx.wrapping_add(ebp.wrapping_mul(1))) as u32);
                self.m.w8(ecx, ((ebx & 0xFF)) as u8);
                ebx = (self.m.r8(esi.wrapping_add(edx.wrapping_mul(4)).wrapping_add(2)) as u32);
                self.m.w8(ecx.wrapping_add(1), ((ebx & 0xFF)) as u8);
                self.m.w8(ecx.wrapping_add(2), ((eax & 0xFF)) as u8);
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                fl_a = edx; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x59A870; continue; }
                pc = 0x59A892;
                continue;
            }
            0x59A892 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x59A89E => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebx;
                ebx = self.m.r32(esp);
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

    /// WA 0x59a8b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_59a8b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x59A8B0, 0);
        let mut pc = 0x59A8B0u32;
        loop {
            match pc {
            0x59A8B0 => {
                fl_a = esp; fl_b = 0x20;
                esp = esp.wrapping_sub(0x20);
                ecx = self.m.r32(esp.wrapping_add(0x28));
                eax = self.m.r32(ecx.wrapping_add(0xC));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ecx.wrapping_add(4));
                eax = eax.wrapping_mul(esi);
                ebp = self.m.r32(esp.wrapping_add(0x30));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                eax = esi.wrapping_add(7);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                edx = eax.wrapping_add(3);
                edx = edx & 0xFFFFFFFC;
                fl_a = edx; fl_b = 0;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                eax = self.m.r32(ecx);
                ecx = self.m.r32(ecx.wrapping_add(8));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_c = (((edi as i32) >> (3 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (3 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                fl_a = ecx; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x34), (ebx));
                self.m.w32(esp.wrapping_add(0x1C), (edi));
                self.m.w32(esp.wrapping_add(0x24), (edx));
                self.m.w32(esp.wrapping_add(0x20), (eax));
                self.m.w8(esp.wrapping_add(0x37), (0xFF) as u8);
                self.m.w8(esp.wrapping_add(0x28), (1) as u8);
                self.m.w8(esp.wrapping_add(0x29), (2) as u8);
                self.m.w8(esp.wrapping_add(0x2A), (4) as u8);
                self.m.w8(esp.wrapping_add(0x2B), (8) as u8);
                self.m.w8(esp.wrapping_add(0x2C), (0x10) as u8);
                self.m.w8(esp.wrapping_add(0x2D), (0x20) as u8);
                self.m.w8(esp.wrapping_add(0x2E), (0x40) as u8);
                self.m.w8(esp.wrapping_add(0x2F), (0x80) as u8);
                self.m.w32(esp.wrapping_add(0x14), (ebx));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x59AA94; continue; }
                pc = 0x59A937;
                continue;
            }
            0x59A937 => {
                eax = esi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                esi = esi & 7;
                fl_a = esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (esi));
                esi = self.m.r32(esp.wrapping_add(0x34));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                pc = 0x59A95B;
                continue;
            }
            0x59A953 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                edi = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x59A95B;
                continue;
            }
            0x59A95B => {
                fl_a = ecx; fl_b = ebx;
                ecx = ecx.wrapping_sub(ebx);
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                ecx = ecx.wrapping_mul(edi);
                let addo = self.m.r32(esp.wrapping_add(0x20));
                ecx = ecx.wrapping_add(self.m.r32(esp.wrapping_add(0x20)));
                fl_a = ecx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x59A9EA; continue; }
                pc = 0x59A96B;
                continue;
            }
            0x59A96B => {
                self.m.w32(esp.wrapping_add(0x34), (eax));
                pc = 0x59A970;
                continue;
            }
            0x59A970 => {
                eax = self.m.r32(ebp);
                edx = eax.wrapping_add(1);
                self.m.w32(ebp, (edx));
                eax = (eax & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                edx = esp.wrapping_add(0x2E);
                edi = 2;
                pc = 0x59A984;
                continue;
            }
            0x59A984 => {
                fl_a = self.m.r32(esp.wrapping_add(0x3C)); fl_b = 0x20;
                if fl_a != fl_b { pc = 0x59A9B0; continue; }
                pc = 0x59A98B;
                continue;
            }
            0x59A98B => {
                fl_a = (((self.m.r8(edx.wrapping_add(1)) as u32) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x59A998; continue; }
                pc = 0x59A990;
                continue;
            }
            0x59A990 => {
                self.m.w32(ecx, (0xFFFFFFFF));
                pc = 0x59A99A;
                continue;
            }
            0x59A998 => {
                self.m.w32(ecx, (esi));
                pc = 0x59A99A;
                continue;
            }
            0x59A99A => {
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                fl_a = (((self.m.r8(edx) as u32) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x59AA28; continue; }
                pc = 0x59A9A5;
                continue;
            }
            0x59A9A5 => {
                self.m.w32(ecx, (0xFFFFFFFF));
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                pc = 0x59AA2D;
                continue;
            }
            0x59A9B0 => {
                fl_a = (((self.m.r8(edx.wrapping_add(1)) as u32) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                ebx = (ebx & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                self.m.w8(ecx, ((ebx & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((self.m.r8(edx) as u32) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                ebx = (ebx & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                self.m.w8(ecx, ((ebx & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((self.m.r8(edx.wrapping_sub(1)) as u32) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                ebx = (ebx & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                self.m.w8(ecx, ((ebx & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((self.m.r8(edx.wrapping_sub(2)) as u32) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                ebx = (ebx & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                self.m.w8(ecx, ((ebx & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                pc = 0x59A9DB;
                continue;
            }
            0x59A9DB => {
                fl_a = edx; fl_b = 4;
                edx = edx.wrapping_sub(4);
                fl_a = edi; fl_b = 1;
                edi = edi.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x59A984; continue; }
                pc = 0x59A9E3;
                continue;
            }
            0x59A9E3 => {
                fl_a = self.m.r32(esp.wrapping_add(0x34)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x34)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x34), v); }
                if fl_a != fl_b { pc = 0x59A970; continue; }
                pc = 0x59A9EA;
                continue;
            }
            0x59A9EA => {
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 0;
                if fl_a == fl_b { pc = 0x59AA73; continue; }
                pc = 0x59A9F5;
                continue;
            }
            0x59A9F5 => {
                eax = self.m.r32(ebp);
                edx = eax.wrapping_add(1);
                self.m.w32(ebp, (edx));
                edx = (edx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                eax = 7;
                edi = eax;
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x10));
                edi = edi.wrapping_sub(self.m.r32(esp.wrapping_add(0x10)));
                fl_a = edi; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x59AA73; continue; }
                pc = 0x59AA0F;
                continue;
            }
            0x59AA0F => {
                pc = 0x59AA10;
                continue;
            }
            0x59AA10 => {
                fl_a = self.m.r32(esp.wrapping_add(0x3C)); fl_b = 0x20;
                if fl_a != fl_b { pc = 0x59AA60; continue; }
                pc = 0x59AA17;
                continue;
            }
            0x59AA17 => {
                fl_a = (((self.m.r8(esp.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x28)) as u32) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x59AA59; continue; }
                pc = 0x59AA1D;
                continue;
            }
            0x59AA1D => {
                self.m.w32(ecx, (0xFFFFFFFF));
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                pc = 0x59AA6C;
                continue;
            }
            0x59AA28 => {
                self.m.w32(ecx, (esi));
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                pc = 0x59AA2D;
                continue;
            }
            0x59AA2D => {
                fl_a = (((self.m.r8(edx.wrapping_sub(1)) as u32) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x59AA3D; continue; }
                pc = 0x59AA32;
                continue;
            }
            0x59AA32 => {
                self.m.w32(ecx, (0xFFFFFFFF));
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                pc = 0x59AA42;
                continue;
            }
            0x59AA3D => {
                self.m.w32(ecx, (esi));
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                pc = 0x59AA42;
                continue;
            }
            0x59AA42 => {
                fl_a = (((self.m.r8(edx.wrapping_sub(2)) as u32) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x59AA52; continue; }
                pc = 0x59AA47;
                continue;
            }
            0x59AA47 => {
                self.m.w32(ecx, (0xFFFFFFFF));
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                pc = 0x59A9DB;
                continue;
            }
            0x59AA52 => {
                self.m.w32(ecx, (esi));
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                pc = 0x59A9DB;
                continue;
            }
            0x59AA59 => {
                self.m.w32(ecx, (esi));
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                pc = 0x59AA6C;
                continue;
            }
            0x59AA60 => {
                fl_a = (((self.m.r8(esp.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x28)) as u32) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                ebx = (ebx & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                self.m.w8(ecx, ((ebx & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                pc = 0x59AA6C;
                continue;
            }
            0x59AA6C => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x59AA10; continue; }
                pc = 0x59AA73;
                continue;
            }
            0x59AA73 => {
                eax = self.m.r32(esp.wrapping_add(0x24));
                ebx = self.m.r32(esp.wrapping_add(0x14));
                let addo = eax;
                { let v = (self.m.r32(ebp).wrapping_add(eax)); self.m.w32(ebp, v); }
                fl_a = self.m.r32(ebp); fl_b = addo;
                ecx = self.m.r32(esp.wrapping_add(0x38));
                ecx = self.m.r32(ecx.wrapping_add(8));
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = ecx;
                self.m.w32(esp.wrapping_add(0x14), (ebx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x59A953; continue; }
                pc = 0x59AA94;
                continue;
            }
            0x59AA94 => {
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
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x59aaa0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_59aaa0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x59AAA0, 0);
        let mut pc = 0x59AAA0u32;
        loop {
            match pc {
            0x59AAA0 => {
                fl_a = esp; fl_b = 0x14;
                esp = esp.wrapping_sub(0x14);
                ecx = self.m.r32(esp.wrapping_add(0x18));
                eax = self.m.r32(ecx.wrapping_add(0xC));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ecx.wrapping_add(4));
                eax = eax.wrapping_mul(esi);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebp = self.m.r32(esp.wrapping_add(0x28));
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0xC), (eax));
                eax = esi.wrapping_add(1);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                edx = eax.wrapping_add(3);
                edx = edx & 0xFFFFFFFC;
                fl_a = edx; fl_b = 0;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                eax = self.m.r32(ecx);
                ecx = self.m.r32(ecx.wrapping_add(8));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                if (fl_a as i32) <= 0 { pc = 0x59ABA4; continue; }
                pc = 0x59AAEB;
                continue;
            }
            0x59AAEB => {
                eax = esi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                esi = esi & 1;
                fl_a = esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                self.m.w32(esp.wrapping_add(0x18), (esi));
                pc = 0x59AB00;
                continue;
            }
            0x59AB00 => {
                fl_a = ecx; fl_b = ebx;
                ecx = ecx.wrapping_sub(ebx);
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                ecx = ecx.wrapping_mul(self.m.r32(esp.wrapping_add(0xC)));
                let addo = self.m.r32(esp.wrapping_add(0x10));
                ecx = ecx.wrapping_add(self.m.r32(esp.wrapping_add(0x10)));
                fl_a = ecx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x59AB62; continue; }
                pc = 0x59AB12;
                continue;
            }
            0x59AB12 => {
                self.m.w32(esp.wrapping_add(0x28), (eax));
                pc = 0x59AB16;
                continue;
            }
            0x59AB16 => {
                fl_a = self.m.r32(esp.wrapping_add(0x2C)); fl_b = 0x20;
                edx = self.m.r32(edi);
                esi = edx.wrapping_add(1);
                self.m.w32(edi, (esi));
                edx = (edx & !0xFF) | (((self.m.r8(edx) as u32)) & 0xFF);
                if fl_a != fl_b { pc = 0x59AB45; continue; }
                pc = 0x59AB26;
                continue;
            }
            0x59AB26 => {
                edx = (edx & 0xFF);
                esi = edx;
                fl_c = (esi >> (4 - 1)) & 1;
                esi = (esi >> (4 & 31));
                fl_a = esi; fl_b = 0;
                esi = self.m.r32(ebp.wrapping_add(esi.wrapping_mul(4)));
                self.m.w32(ecx, (esi));
                edx = edx & 0xF;
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(ebp.wrapping_add(edx.wrapping_mul(4)));
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                self.m.w32(ecx, (edx));
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                pc = 0x59AB5B;
                continue;
            }
            0x59AB45 => {
                eax = (eax & !0xFF) | (((edx & 0xFF)) & 0xFF);
                fl_c = ((((eax & 0xFF)) & 0xFF) >> (4 - 1)) & 1;
                eax = (eax & !0xFF) | ((((((eax & 0xFF)) & 0xFF) >> (4 & 31))) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(ecx, ((eax & 0xFF)) as u8);
                eax = self.m.r32(esp.wrapping_add(0x14));
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                edx = (edx & !0xFF) | (((edx & 0xFF) & 0xF) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(ecx, ((edx & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                pc = 0x59AB5B;
                continue;
            }
            0x59AB5B => {
                fl_a = self.m.r32(esp.wrapping_add(0x28)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x28)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x28), v); }
                if fl_a != fl_b { pc = 0x59AB16; continue; }
                pc = 0x59AB62;
                continue;
            }
            0x59AB62 => {
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = 0;
                if fl_a == fl_b { pc = 0x59AB8C; continue; }
                pc = 0x59AB69;
                continue;
            }
            0x59AB69 => {
                fl_a = self.m.r32(esp.wrapping_add(0x2C)); fl_b = 0x20;
                edx = self.m.r32(edi);
                esi = edx.wrapping_add(1);
                self.m.w32(edi, (esi));
                if fl_a != fl_b { pc = 0x59AB85; continue; }
                pc = 0x59AB77;
                continue;
            }
            0x59AB77 => {
                edx = (self.m.r8(edx) as u32);
                fl_c = (edx >> (4 - 1)) & 1;
                edx = (edx >> (4 & 31));
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(ebp.wrapping_add(edx.wrapping_mul(4)));
                self.m.w32(ecx, (edx));
                pc = 0x59AB8C;
                continue;
            }
            0x59AB85 => {
                edx = (edx & !0xFF) | (((self.m.r8(edx) as u32)) & 0xFF);
                fl_c = ((((edx & 0xFF)) & 0xFF) >> (4 - 1)) & 1;
                edx = (edx & !0xFF) | ((((((edx & 0xFF)) & 0xFF) >> (4 & 31))) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(ecx, ((edx & 0xFF)) as u8);
                pc = 0x59AB8C;
                continue;
            }
            0x59AB8C => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                let addo = ecx;
                { let v = (self.m.r32(edi).wrapping_add(ecx)); self.m.w32(edi, v); }
                fl_a = self.m.r32(edi); fl_b = addo;
                edx = self.m.r32(esp.wrapping_add(0x24));
                ecx = self.m.r32(edx.wrapping_add(8));
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x59AB00; continue; }
                pc = 0x59ABA4;
                continue;
            }
            0x59ABA4 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x59abb0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_59abb0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x59ABB0, 0);
        let mut pc = 0x59ABB0u32;
        loop {
            match pc {
            0x59ABB0 => {
                fl_a = esp; fl_b = 0x1C;
                esp = esp.wrapping_sub(0x1C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x2C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x2C));
                ecx = self.m.r32(esi.wrapping_add(4));
                eax = self.m.r32(esi.wrapping_add(0xC));
                eax = eax.wrapping_mul(ecx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                self.m.w32(esp.wrapping_add(0x20), (eax));
                eax = self.m.r32(esi);
                ecx = ecx.wrapping_mul(4).wrapping_add(0x1C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x18), (0));
                self.m.w32(esp.wrapping_add(0x28), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59ABF3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x59ABF3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x59ABB0, 0x59ABF3);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(8)); fl_b = 0;
                ebx = eax;
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                self.m.w32(esp.wrapping_add(0x1C), (0));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x59ADD3; continue; }
                pc = 0x59AC0E;
                continue;
            }
            0x59AC0E => {
                pc = 0x59AC10;
                continue;
            }
            0x59AC10 => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 0;
                if fl_a != fl_b { pc = 0x59ADD3; continue; }
                pc = 0x59AC1B;
                continue;
            }
            0x59AC1B => {
                eax = ebx;
                pc = 0x59AC20;
                continue;
            }
            0x59AC20 => {
                esi = self.m.r32(edi);
                edx = esi.wrapping_add(1);
                self.m.w32(edi, (edx));
                ecx = (ecx & !0xFF) | (((self.m.r8(esi) as u32)) & 0xFF);
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esp.wrapping_add(0x30), ((ecx & 0xFF)) as u8);
                if fl_a != 0 { pc = 0x59ACF4; continue; }
                pc = 0x59AC35;
                continue;
            }
            0x59AC35 => {
                ecx = edx.wrapping_add(1);
                self.m.w32(edi, (ecx));
                edx = (edx & !0xFF) | (((self.m.r8(edx) as u32)) & 0xFF);
                ecx = (edx & 0xFF);
                esi = ecx;
                fl_a = esi; fl_b = 0;
                esi = esi.wrapping_sub(0);
                if fl_a == fl_b { pc = 0x59AD82; continue; }
                pc = 0x59AC4A;
                continue;
            }
            0x59AC4A => {
                fl_a = esi; fl_b = 1;
                esi = esi.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x59AD7A; continue; }
                pc = 0x59AC53;
                continue;
            }
            0x59AC53 => {
                fl_a = esi; fl_b = 1;
                esi = esi.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x59ADE5; continue; }
                pc = 0x59AC5C;
                continue;
            }
            0x59AC5C => {
                fl_c = ((((edx & 0xFF)) & 0xFF) >> (1 - 1)) & 1;
                edx = (edx & !0xFF) | ((((((edx & 0xFF)) & 0xFF) >> (1 & 31))) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = 0;
                esi = (edx & 0xFF);
                ecx = ecx & 1;
                fl_a = ecx; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                ebx = ecx;
                if (fl_a as i32) <= 0 { pc = 0x59ACB4; continue; }
                pc = 0x59AC6A;
                continue;
            }
            0x59AC6A => {
                self.m.w32(esp.wrapping_add(0x30), (esi));
                pc = 0x59AC70;
                continue;
            }
            0x59AC70 => {
                fl_a = self.m.r32(esp.wrapping_add(0x34)); fl_b = 0x20;
                ecx = self.m.r32(edi);
                edx = ecx.wrapping_add(1);
                self.m.w32(edi, (edx));
                ecx = (ecx & !0xFF) | (((self.m.r8(ecx) as u32)) & 0xFF);
                if fl_a != fl_b { pc = 0x59AC9D; continue; }
                pc = 0x59AC80;
                continue;
            }
            0x59AC80 => {
                ecx = (ecx & 0xFF);
                edx = ecx;
                fl_c = (edx >> (4 - 1)) & 1;
                edx = (edx >> (4 & 31));
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(ebp.wrapping_add(edx.wrapping_mul(4)));
                ecx = ecx & 0xF;
                fl_a = ecx; fl_b = 0;
                self.m.w32(eax, (edx));
                ecx = self.m.r32(ebp.wrapping_add(ecx.wrapping_mul(4)));
                self.m.w32(eax.wrapping_add(4), (ecx));
                let addo = 8;
                eax = eax.wrapping_add(8);
                fl_a = eax; fl_b = addo;
                pc = 0x59ACAD;
                continue;
            }
            0x59AC9D => {
                edx = (edx & !0xFF) | (((ecx & 0xFF)) & 0xFF);
                fl_c = ((((edx & 0xFF)) & 0xFF) >> (4 - 1)) & 1;
                edx = (edx & !0xFF) | ((((((edx & 0xFF)) & 0xFF) >> (4 & 31))) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = 0;
                ecx = (ecx & !0xFF) | (((ecx & 0xFF) & 0xF) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(eax, ((edx & 0xFF)) as u8);
                self.m.w8(eax.wrapping_add(1), ((ecx & 0xFF)) as u8);
                let addo = 2;
                eax = eax.wrapping_add(2);
                fl_a = eax; fl_b = addo;
                pc = 0x59ACAD;
                continue;
            }
            0x59ACAD => {
                fl_a = self.m.r32(esp.wrapping_add(0x30)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x30)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x30), v); }
                if fl_a != fl_b { pc = 0x59AC70; continue; }
                pc = 0x59ACB4;
                continue;
            }
            0x59ACB4 => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x59ACE1; continue; }
                pc = 0x59ACB8;
                continue;
            }
            0x59ACB8 => {
                fl_a = self.m.r32(esp.wrapping_add(0x34)); fl_b = 0x20;
                ecx = self.m.r32(edi);
                edx = ecx.wrapping_add(1);
                self.m.w32(edi, (edx));
                if fl_a != fl_b { pc = 0x59ACD7; continue; }
                pc = 0x59ACC6;
                continue;
            }
            0x59ACC6 => {
                ecx = (self.m.r8(ecx) as u32);
                fl_c = (ecx >> (4 - 1)) & 1;
                ecx = (ecx >> (4 & 31));
                fl_a = ecx; fl_b = 0;
                edx = self.m.r32(ebp.wrapping_add(ecx.wrapping_mul(4)));
                self.m.w32(eax, (edx));
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                pc = 0x59ACE1;
                continue;
            }
            0x59ACD7 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(ecx) as u32)) & 0xFF);
                fl_c = ((((ecx & 0xFF)) & 0xFF) >> (4 - 1)) & 1;
                ecx = (ecx & !0xFF) | ((((((ecx & 0xFF)) & 0xFF) >> (4 & 31))) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(eax, ((ecx & 0xFF)) as u8);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                pc = 0x59ACE1;
                continue;
            }
            0x59ACE1 => {
                let addo = esi;
                ebx = ebx.wrapping_add(esi);
                fl_a = ebx; fl_b = addo;
                fl_a = (((ebx & 0xFF) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x59AC20; continue; }
                pc = 0x59ACEC;
                continue;
            }
            0x59ACEC => {
                let addo = 1;
                { let v = (self.m.r32(edi).wrapping_add(1)); self.m.w32(edi, v); }
                fl_a = self.m.r32(edi); fl_b = addo;
                pc = 0x59AC20;
                continue;
            }
            0x59ACF4 => {
                ecx = (ecx & 0xFF);
                esi = edx.wrapping_add(1);
                fl_c = (ecx >> (1 - 1)) & 1;
                ecx = (ecx >> (1 & 31));
                fl_a = ecx; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                self.m.w32(edi, (esi));
                ebx = (ebx & !0xFF) | (((self.m.r8(edx) as u32)) & 0xFF);
                if (fl_a as i32) <= 0 { pc = 0x59AD45; continue; }
                pc = 0x59AD04;
                continue;
            }
            0x59AD04 => {
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                pc = 0x59AD08;
                continue;
            }
            0x59AD08 => {
                fl_a = self.m.r32(esp.wrapping_add(0x34)); fl_b = 0x20;
                if fl_a != fl_b { pc = 0x59AD2C; continue; }
                pc = 0x59AD0F;
                continue;
            }
            0x59AD0F => {
                ecx = (ebx & 0xFF);
                esi = ecx;
                fl_c = (esi >> (4 - 1)) & 1;
                esi = (esi >> (4 & 31));
                fl_a = esi; fl_b = 0;
                esi = self.m.r32(ebp.wrapping_add(esi.wrapping_mul(4)));
                ecx = ecx & 0xF;
                fl_a = ecx; fl_b = 0;
                self.m.w32(eax, (esi));
                ecx = self.m.r32(ebp.wrapping_add(ecx.wrapping_mul(4)));
                self.m.w32(eax.wrapping_add(4), (ecx));
                let addo = 8;
                eax = eax.wrapping_add(8);
                fl_a = eax; fl_b = addo;
                pc = 0x59AD3E;
                continue;
            }
            0x59AD2C => {
                ecx = (ecx & !0xFF) | (((ebx & 0xFF)) & 0xFF);
                fl_c = ((((ecx & 0xFF)) & 0xFF) >> (4 - 1)) & 1;
                ecx = (ecx & !0xFF) | ((((((ecx & 0xFF)) & 0xFF) >> (4 & 31))) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(eax, ((ecx & 0xFF)) as u8);
                ecx = (ecx & !0xFF) | (((ebx & 0xFF)) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF) & 0xF) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(eax.wrapping_add(1), ((ecx & 0xFF)) as u8);
                let addo = 2;
                eax = eax.wrapping_add(2);
                fl_a = eax; fl_b = addo;
                pc = 0x59AD3E;
                continue;
            }
            0x59AD3E => {
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x10), v); }
                if fl_a != fl_b { pc = 0x59AD08; continue; }
                pc = 0x59AD45;
                continue;
            }
            0x59AD45 => {
                fl_a = (((self.m.r8(esp.wrapping_add(0x30)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x59AC20; continue; }
                pc = 0x59AD50;
                continue;
            }
            0x59AD50 => {
                fl_a = self.m.r32(esp.wrapping_add(0x34)); fl_b = 0x20;
                if fl_a != fl_b { pc = 0x59AD6B; continue; }
                pc = 0x59AD57;
                continue;
            }
            0x59AD57 => {
                edx = (self.m.r8(edx) as u32);
                fl_c = (edx >> (4 - 1)) & 1;
                edx = (edx >> (4 & 31));
                fl_a = edx; fl_b = 0;
                ecx = self.m.r32(ebp.wrapping_add(edx.wrapping_mul(4)));
                self.m.w32(eax, (ecx));
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                pc = 0x59AC20;
                continue;
            }
            0x59AD6B => {
                edx = (edx & !0xFF) | (((self.m.r8(edx) as u32)) & 0xFF);
                fl_c = ((((edx & 0xFF)) & 0xFF) >> (4 - 1)) & 1;
                edx = (edx & !0xFF) | ((((((edx & 0xFF)) & 0xFF) >> (4 & 31))) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(eax, ((edx & 0xFF)) as u8);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                pc = 0x59AC20;
                continue;
            }
            0x59AD7A => {
                self.m.w32(esp.wrapping_add(0x14), (1));
                pc = 0x59AD82;
                continue;
            }
            0x59AD82 => {
                eax = self.m.r32(esp.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(8));
                esi = self.m.r32(esp.wrapping_add(0x1C));
                ecx = self.m.r32(esp.wrapping_add(0x18));
                ebx = self.m.r32(esp.wrapping_add(0xC));
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                eax = eax.wrapping_mul(self.m.r32(esp.wrapping_add(0x20)));
                let addo = self.m.r32(esp.wrapping_add(0x24));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x24)));
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x34)); fl_b = 0x20;
                if fl_a != fl_b { pc = 0x59ADB4; continue; }
                pc = 0x59ADAA;
                continue;
            }
            0x59ADAA => {
                edx = ecx.wrapping_mul(4);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x59ADB5;
                continue;
            }
            0x59ADB4 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x59ADB5;
                continue;
            }
            0x59ADB5 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59ADBC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x59ADBC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x59ABB0, 0x59ADBC);
                edx = self.m.r32(esp.wrapping_add(0x38));
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = esi; fl_b = self.m.r32(edx.wrapping_add(8));
                self.m.w32(esp.wrapping_add(0x1C), (esi));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x59AC10; continue; }
                pc = 0x59ADD3;
                continue;
            }
            0x59ADD3 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59ADD9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x59ADD9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x59ABB0, 0x59ADD9);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x1C;
                esp = esp.wrapping_add(0x1C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x59ADE5 => {
                eax = self.m.r32(esp.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59ADEF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x59ADEF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x59ABB0, 0x59ADEF);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x1C;
                esp = esp.wrapping_add(0x1C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x59ae00 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_59ae00(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x59AE00, 0);
        let mut pc = 0x59AE00u32;
        loop {
            match pc {
            0x59AE00 => {
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x18));
                eax = self.m.r32(ebp.wrapping_add(0xC));
                ecx = self.m.r32(ebp);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(4));
                eax = eax.wrapping_mul(esi);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = esi.wrapping_add(3);
                edx = edx & 0xFFFFFFFC;
                fl_a = edx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0xC), (ecx));
                ecx = self.m.r32(ebp.wrapping_add(8));
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = edx; fl_b = esi;
                edx = edx.wrapping_sub(esi);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                self.m.w32(esp.wrapping_add(0x10), (edx));
                if (fl_a as i32) <= 0 { pc = 0x59AE95; continue; }
                pc = 0x59AE3C;
                continue;
            }
            0x59AE3C => {
                pc = 0x59AE40;
                continue;
            }
            0x59AE40 => {
                fl_a = ecx; fl_b = ebx;
                ecx = ecx.wrapping_sub(ebx);
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                ecx = ecx.wrapping_mul(eax);
                let addo = self.m.r32(esp.wrapping_add(0xC));
                ecx = ecx.wrapping_add(self.m.r32(esp.wrapping_add(0xC)));
                fl_a = ecx; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x59AE89; continue; }
                pc = 0x59AE50;
                continue;
            }
            0x59AE50 => {
                self.m.w32(esp.wrapping_add(0x1C), (esi));
                pc = 0x59AE54;
                continue;
            }
            0x59AE54 => {
                fl_a = self.m.r32(esp.wrapping_add(0x24)); fl_b = 0x20;
                edx = self.m.r32(edi);
                eax = edx.wrapping_add(1);
                self.m.w32(edi, (eax));
                if fl_a != fl_b { pc = 0x59AE73; continue; }
                pc = 0x59AE62;
                continue;
            }
            0x59AE62 => {
                edx = (self.m.r8(edx) as u32);
                eax = self.m.r32(esp.wrapping_add(0x20));
                edx = self.m.r32(eax.wrapping_add(edx.wrapping_mul(4)));
                self.m.w32(ecx, (edx));
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                pc = 0x59AE7A;
                continue;
            }
            0x59AE73 => {
                eax = (eax & !0xFF) | (((self.m.r8(edx) as u32)) & 0xFF);
                self.m.w8(ecx, ((eax & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                pc = 0x59AE7A;
                continue;
            }
            0x59AE7A => {
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x1C)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x1C), v); }
                if fl_a != fl_b { pc = 0x59AE54; continue; }
                pc = 0x59AE81;
                continue;
            }
            0x59AE81 => {
                edx = self.m.r32(esp.wrapping_add(0x10));
                eax = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x59AE89;
                continue;
            }
            0x59AE89 => {
                let addo = edx;
                { let v = (self.m.r32(edi).wrapping_add(edx)); self.m.w32(edi, v); }
                fl_a = self.m.r32(edi); fl_b = addo;
                ecx = self.m.r32(ebp.wrapping_add(8));
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x59AE40; continue; }
                pc = 0x59AE95;
                continue;
            }
            0x59AE95 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x59aea0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_59aea0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x59AEA0, 0);
        let mut pc = 0x59AEA0u32;
        loop {
            match pc {
            0x59AEA0 => {
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                ecx = self.m.r32(esp.wrapping_add(0x14));
                eax = self.m.r32(ecx.wrapping_add(0xC));
                eax = eax.wrapping_mul(self.m.r32(ecx.wrapping_add(4)));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = self.m.r32(ecx);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(ecx.wrapping_add(8));
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (edx));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebp & ebp; fl_b = 0;
                self.m.w32(esp.wrapping_add(4), (0));
                self.m.w32(esp.wrapping_add(0xC), (eax));
                self.m.w32(esp.wrapping_add(8), (edx));
                if (fl_a as i32) <= 0 { pc = 0x59AFE3; continue; }
                pc = 0x59AEDB;
                continue;
            }
            0x59AEDB => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x59AEE4;
                continue;
            }
            0x59AEE0 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x59AEE4;
                continue;
            }
            0x59AEE4 => {
                fl_a = self.m.r32(esp.wrapping_add(0xC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x59AFE1; continue; }
                pc = 0x59AEEF;
                continue;
            }
            0x59AEEF => {
                fl_a = ebp; fl_b = edx;
                ebp = ebp.wrapping_sub(edx);
                fl_a = ebp; fl_b = 1;
                ebp = ebp.wrapping_sub(1);
                ebp = ebp.wrapping_mul(eax);
                let addo = self.m.r32(esp.wrapping_add(0x18));
                ebp = ebp.wrapping_add(self.m.r32(esp.wrapping_add(0x18)));
                fl_a = ebp; fl_b = addo;
                pc = 0x59AF00;
                continue;
            }
            0x59AF00 => {
                ecx = self.m.r32(esi);
                eax = ecx.wrapping_add(1);
                self.m.w32(esi, (eax));
                ecx = (ecx & !0xFF) | (((self.m.r8(ecx) as u32)) & 0xFF);
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x59AF7A; continue; }
                pc = 0x59AF0D;
                continue;
            }
            0x59AF0D => {
                ecx = eax.wrapping_add(1);
                self.m.w32(esi, (ecx));
                ebx = (ebx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                edi = (ebx & 0xFF);
                eax = edi;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_sub(0);
                if fl_a == fl_b { pc = 0x59AFC7; continue; }
                pc = 0x59AF22;
                continue;
            }
            0x59AF22 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x59AFBF; continue; }
                pc = 0x59AF2B;
                continue;
            }
            0x59AF2B => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x59AFBF; continue; }
                pc = 0x59AF34;
                continue;
            }
            0x59AF34 => {
                fl_a = self.m.r32(esp.wrapping_add(0x28)); fl_b = 0x20;
                if fl_a != fl_b { pc = 0x59AF5E; continue; }
                pc = 0x59AF3B;
                continue;
            }
            0x59AF3B => {
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x59AF70; continue; }
                pc = 0x59AF3F;
                continue;
            }
            0x59AF3F => {
                pc = 0x59AF40;
                continue;
            }
            0x59AF40 => {
                eax = self.m.r32(esi);
                ecx = eax.wrapping_add(1);
                self.m.w32(esi, (ecx));
                edx = (self.m.r8(eax) as u32);
                eax = self.m.r32(esp.wrapping_add(0x24));
                ecx = self.m.r32(eax.wrapping_add(edx.wrapping_mul(4)));
                self.m.w32(ebp, (ecx));
                let addo = 4;
                ebp = ebp.wrapping_add(4);
                fl_a = ebp; fl_b = addo;
                fl_a = edi; fl_b = 1;
                edi = edi.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x59AF40; continue; }
                pc = 0x59AF5C;
                continue;
            }
            0x59AF5C => {
                pc = 0x59AF70;
                continue;
            }
            0x59AF5E => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(edi.wrapping_mul(1));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi, (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59AF6B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x59AF6B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x59AEA0, 0x59AF6B);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                let addo = edi;
                ebp = ebp.wrapping_add(edi);
                fl_a = ebp; fl_b = addo;
                pc = 0x59AF70;
                continue;
            }
            0x59AF70 => {
                fl_a = (((ebx & 0xFF) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x59AF00; continue; }
                pc = 0x59AF75;
                continue;
            }
            0x59AF75 => {
                let addo = 1;
                { let v = (self.m.r32(esi).wrapping_add(1)); self.m.w32(esi, v); }
                fl_a = self.m.r32(esi); fl_b = addo;
                pc = 0x59AF00;
                continue;
            }
            0x59AF7A => {
                fl_a = self.m.r32(esp.wrapping_add(0x28)); fl_b = 0x20;
                edx = eax.wrapping_add(1);
                self.m.w32(esi, (edx));
                eax = (self.m.r8(eax) as u32);
                if fl_a != fl_b { pc = 0x59AFAA; continue; }
                pc = 0x59AF89;
                continue;
            }
            0x59AF89 => {
                edx = self.m.r32(esp.wrapping_add(0x24));
                eax = self.m.r32(edx.wrapping_add(eax.wrapping_mul(4)));
                edx = (ecx & 0xFF);
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x59AF00; continue; }
                pc = 0x59AF9B;
                continue;
            }
            0x59AF9B => {
                edi = ebp;
                ecx = edx;
                while ecx != 0 { self.m.w32(edi, eax); edi = edi.wrapping_add(4); ecx -= 1; }
                ebp = ebp.wrapping_add(edx.wrapping_mul(4));
                pc = 0x59AF00;
                continue;
            }
            0x59AFAA => {
                edi = (ecx & 0xFF);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59AFB5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x59AFB5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x59AEA0, 0x59AFB5);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                let addo = edi;
                ebp = ebp.wrapping_add(edi);
                fl_a = ebp; fl_b = addo;
                pc = 0x59AF00;
                continue;
            }
            0x59AFBF => {
                self.m.w32(esp.wrapping_add(0xC), (1));
                pc = 0x59AFC7;
                continue;
            }
            0x59AFC7 => {
                edx = self.m.r32(esp.wrapping_add(0x10));
                ecx = self.m.r32(esp.wrapping_add(0x20));
                ebp = self.m.r32(ecx.wrapping_add(8));
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x10), (edx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x59AEE0; continue; }
                pc = 0x59AFE1;
                continue;
            }
            0x59AFE1 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x59AFE3;
                continue;
            }
            0x59AFE3 => {
                ebp = self.m.r32(esp);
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

    /// WA 0x59aff0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_59aff0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x59AFF0, 0);
        let mut pc = 0x59AFF0u32;
        loop {
            match pc {
            0x59AFF0 => {
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x14));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebx.wrapping_add(4));
                eax = edi.wrapping_add(edi.wrapping_mul(2));
                ecx = eax.wrapping_add(3);
                ecx = ecx & 0xFFFFFFFC;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = self.m.r32(ebx.wrapping_add(0xC));
                eax = eax.wrapping_mul(edi);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                ecx = self.m.r32(ebx);
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0xC), (ecx));
                ecx = self.m.r32(ebx.wrapping_add(8));
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                if (fl_a as i32) <= 0 { pc = 0x59B07B; continue; }
                pc = 0x59B02E;
                continue;
            }
            0x59B02E => {
                pc = 0x59B030;
                continue;
            }
            0x59B030 => {
                fl_a = ecx; fl_b = ebp;
                ecx = ecx.wrapping_sub(ebp);
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                ecx = ecx.wrapping_mul(eax);
                let addo = self.m.r32(esp.wrapping_add(0xC));
                ecx = ecx.wrapping_add(self.m.r32(esp.wrapping_add(0xC)));
                fl_a = ecx; fl_b = addo;
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x59B06B; continue; }
                pc = 0x59B040;
                continue;
            }
            0x59B040 => {
                self.m.w32(esp.wrapping_add(0x1C), (edi));
                pc = 0x59B044;
                continue;
            }
            0x59B044 => {
                edx = self.m.r32(esi);
                eax = edx.wrapping_add(3);
                self.m.w32(esi, (eax));
                eax = (self.m.r8(edx) as u32);
                self.m.w8(ecx, ((eax & 0xFF)) as u8);
                eax = (self.m.r8(edx.wrapping_add(1)) as u32);
                self.m.w8(ecx.wrapping_add(1), ((eax & 0xFF)) as u8);
                edx = (edx & !0xFF) | (((self.m.r8(edx.wrapping_add(2)) as u32)) & 0xFF);
                self.m.w8(ecx.wrapping_add(2), ((edx & 0xFF)) as u8);
                let addo = 3;
                ecx = ecx.wrapping_add(3);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x1C)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x1C), v); }
                if fl_a != fl_b { pc = 0x59B044; continue; }
                pc = 0x59B067;
                continue;
            }
            0x59B067 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x59B06B;
                continue;
            }
            0x59B06B => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                let addo = ecx;
                { let v = (self.m.r32(esi).wrapping_add(ecx)); self.m.w32(esi, v); }
                fl_a = self.m.r32(esi); fl_b = addo;
                ecx = self.m.r32(ebx.wrapping_add(8));
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = ebp; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x59B030; continue; }
                pc = 0x59B07B;
                continue;
            }
            0x59B07B => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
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

    /// WA 0x59b090 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_59b090(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x59B090, 0);
        let mut pc = 0x59B090u32;
        loop {
            match pc {
            0x59B090 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(edi.wrapping_add(4));
                eax = self.m.r32(edi.wrapping_add(0xC));
                eax = eax.wrapping_mul(ecx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                eax = self.m.r32(edi);
                self.m.w32(esp.wrapping_add(8), (eax));
                eax = self.m.r32(edi.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                ebx = ecx.wrapping_mul(4);
                if (fl_a as i32) <= 0 { pc = 0x59B0F0; continue; }
                pc = 0x59B0C4;
                continue;
            }
            0x59B0C4 => {
                ecx = self.m.r32(ebp);
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                eax = eax.wrapping_mul(self.m.r32(esp.wrapping_add(0x14)));
                let addo = self.m.r32(esp.wrapping_add(0xC));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0xC)));
                fl_a = eax; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(ebx.wrapping_mul(1));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp, (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59B0E3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x59B0E3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x59B090, 0x59B0E3);
                eax = self.m.r32(edi.wrapping_add(8));
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = esi; fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x59B0C4; continue; }
                pc = 0x59B0F0;
                continue;
            }
            0x59B0F0 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x59b100 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_59b100(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x59B100, 0);
        let mut pc = 0x59B100u32;
        loop {
            match pc {
            0x59B100 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x64EE58; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59B10C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3271(&mut r) { self.gen_bt.push(0x59B10C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x59B100, 0x59B10C);
                esi = eax;
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x59B138; continue; }
                pc = 0x59B115;
                continue;
            }
            0x59B115 => {
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59B11F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d38a4(&mut r) { self.gen_bt.push(0x59B11F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x59B100, 0x59B11F);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59B125);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3eb5(&mut r) { self.gen_bt.push(0x59B125); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x59B100, 0x59B125);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(edi.wrapping_add(8), (eax));
                if fl_a != 0 { pc = 0x59B13C; continue; }
                pc = 0x59B12F;
                continue;
            }
            0x59B12F => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x59B130;
                continue;
            }
            0x59B130 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59B135);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d399b(&mut r) { self.gen_bt.push(0x59B135); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x59B100, 0x59B135);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x59B138;
                continue;
            }
            0x59B138 => {
                eax = (eax & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x59B13C => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59B146);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d38a4(&mut r) { self.gen_bt.push(0x59B146); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x59B100, 0x59B146);
                ecx = self.m.r32(edi.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59B14F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x59B14F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x59B100, 0x59B14F);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(edi, (eax));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x59B130; continue; }
                pc = 0x59B159;
                continue;
            }
            0x59B159 => {
                edx = self.m.r32(edi.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(4), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59B168);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d4531(&mut r) { self.gen_bt.push(0x59B168); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x59B100, 0x59B168);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(8), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59B171);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d399b(&mut r) { self.gen_bt.push(0x59B171); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x59B100, 0x59B171);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                eax = (eax & !0xFF) | ((1) & 0xFF);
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

    /// WA 0x59b180 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_59b180(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x59B180, 0);
        let mut pc = 0x59B180u32;
        loop {
            match pc {
            0x59B180 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0xC));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0xC));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A3B8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59B192);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x59B192); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x59B180, 0x59B192);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x59B19D; continue; }
                pc = 0x59B196;
                continue;
            }
            0x59B196 => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x59B19D => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A3C0);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59B1A5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x59B1A5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x59B180, 0x59B1A5);
                edi = eax;
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x59B1B3; continue; }
                pc = 0x59B1AB;
                continue;
            }
            0x59B1AB => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x59B1B3 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A3BC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59B1BB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x59B1BB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x59B180, 0x59B1BB);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(8), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59B1C4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x59B1C4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x59B180, 0x59B1C4);
                ecx = self.m.r32(esi.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi, (eax));
                self.m.w32(esi.wrapping_add(4), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59B1D4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x59B1D4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x59B180, 0x59B1D4);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | ((1) & 0xFF);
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

    /// WA 0x59b1e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_59b1e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x59B1E0, 0);
        let mut pc = 0x59B1E0u32;
        loop {
            match pc {
            0x59B1E0 => {
                eax = self.m.r32(esi);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0xC));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59B1F2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x59B1F2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x59B1E0, 0x59B1F2);
                eax = ebp;
                eax = eax.wrapping_mul(ebx);
                eax = eax.wrapping_mul(edi);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59B209);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x59B209); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x59B1E0, 0x59B209);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esi, (eax));
                if fl_a != 0 { pc = 0x59B219; continue; }
                pc = 0x59B212;
                continue;
            }
            0x59B212 => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x59B219 => {
                self.m.w32(esi.wrapping_add(4), (ebp));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(8), (ebx));
                self.m.w32(esi.wrapping_add(0xC), (edi));
                eax = (eax & !0xFF) | ((1) & 0xFF);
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

}
