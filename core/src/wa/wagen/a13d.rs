//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x4f51d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f51d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F51D0, 0);
        let mut pc = 0x4F51D0u32;
        loop {
            match pc {
            0x4F51D0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ecx.wrapping_add(0x88), (esi));
                self.m.w32(ecx.wrapping_add(0x8C), (esi));
                fl_a = self.m.r32(ecx.wrapping_add(0xD8)); fl_b = esi;
                if fl_a == fl_b { pc = 0x4F5236; continue; }
                pc = 0x4F51E8;
                continue;
            }
            0x4F51E8 => {
                fl_a = self.m.r32(ecx.wrapping_add(0xF0)); fl_b = esi;
                if fl_a != fl_b { pc = 0x4F5236; continue; }
                pc = 0x4F51F0;
                continue;
            }
            0x4F51F0 => {
                fl_a = self.m.r32(ecx.wrapping_add(0xEC)); fl_b = esi;
                eax = self.m.r32(ecx.wrapping_add(0xC));
                edx = self.m.r32(ecx.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esp.wrapping_add(0xC);
                if fl_a == fl_b { pc = 0x4F5214; continue; }
                pc = 0x4F5205;
                continue;
            }
            0x4F5205 => {
                let addo = 0x3D;
                edx = edx.wrapping_add(0x3D);
                fl_a = edx; fl_b = addo;
                { let v = 0x118; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x1E9;
                eax = eax.wrapping_add(0x1E9);
                fl_a = eax; fl_b = addo;
                pc = 0x4F5221;
                continue;
            }
            0x4F5214 => {
                let addo = 0x4A;
                edx = edx.wrapping_add(0x4A);
                fl_a = edx; fl_b = addo;
                { let v = 0x136; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x1EA;
                eax = eax.wrapping_add(0x1EA);
                fl_a = eax; fl_b = addo;
                pc = 0x4F5221;
                continue;
            }
            0x4F5221 => {
                { let v = 0x91; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx.wrapping_add(0xCC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F5235);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_403c60(&mut r) { self.gen_bt.push(0x4F5235); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F51D0, 0x4F5235);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x4F5236;
                continue;
            }
            0x4F5236 => {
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

    /// WA 0x4f52e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f52e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F52E0, 0);
        let mut pc = 0x4F52E0u32;
        loop {
            match pc {
            0x4F52E0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x88), (eax));
                self.m.w32(esi.wrapping_add(0x8C), (eax));
                eax = self.m.r32(esi.wrapping_sub(0x54));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A658);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F52FC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F52FC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F52E0, 0x4F52FC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4F5316; continue; }
                pc = 0x4F5300;
                continue;
            }
            0x4F5300 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(8);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x7BE560;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F5310);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a1110(&mut r) { self.gen_bt.push(0x4F5310); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F52E0, 0x4F5310);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F5315);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_414c20(&mut r) { self.gen_bt.push(0x4F5315); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F52E0, 0x4F5315);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x4F5316;
                continue;
            }
            0x4F5316 => {
                let addo = 0xFFFFFF8C;
                esi = esi.wrapping_add(0xFFFFFF8C);
                fl_a = esi; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F531F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f5330(&mut r) { self.gen_bt.push(0x4F531F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F52E0, 0x4F531F);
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

    /// WA 0x4f5330 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f5330(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F5330, 0);
        let mut pc = 0x4F5330u32;
        loop {
            match pc {
            0x4F5330 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                fl_a = self.m.r32(ebx.wrapping_add(0x144)); fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x4F534B; continue; }
                pc = 0x4F5340;
                continue;
            }
            0x4F5340 => {
                eax = self.m.r32(0x7A0F1C);
                self.m.w32(esp.wrapping_add(0x10), (eax));
                pc = 0x4F535C;
                continue;
            }
            0x4F534B => {
                ecx = self.m.r32(ebx.wrapping_add(0x144));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x18));
                edx = esp.wrapping_add(0x10);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F535C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F535C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5330, 0x4F535C);
                pc = 0x4F535C;
                continue;
            }
            0x4F535C => {
                fl_a = self.m.r32(ebx.wrapping_add(0x160)); fl_b = 0;
                esi = 0x663EB4;
                if fl_a != fl_b { pc = 0x4F536F; continue; }
                pc = 0x4F536A;
                continue;
            }
            0x4F536A => {
                esi = 0x663ED4;
                pc = 0x4F536F;
                continue;
            }
            0x4F536F => {
                fl_a = self.m.r32(ebx.wrapping_add(0x144)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4F538B; continue; }
                pc = 0x4F5378;
                continue;
            }
            0x4F5378 => {
                ecx = self.m.r32(0x79D6D4);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x58));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F5385);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F5385); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5330, 0x4F5385);
                self.m.w32(ebx.wrapping_add(0x144), (eax));
                pc = 0x4F538B;
                continue;
            }
            0x4F538B => {
                ecx = self.m.r32(ebx.wrapping_add(0x144));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esp.wrapping_add(0x20);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F53A0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a1ad0(&mut r) { self.gen_bt.push(0x4F53A0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5330, 0x4F53A0);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x663EF4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebx.wrapping_add(0x150);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esp.wrapping_add(0x1C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F53B7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_599b40(&mut r) { self.gen_bt.push(0x4F53B7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5330, 0x4F53B7);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x663F0C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x158;
                ebx = ebx.wrapping_add(0x158);
                fl_a = ebx; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esp.wrapping_add(0x1C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F53CE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_599b40(&mut r) { self.gen_bt.push(0x4F53CE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5330, 0x4F53CE);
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

    /// WA 0x4f53e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f53e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F53E0, 0);
        let mut pc = 0x4F53E0u32;
        loop {
            match pc {
            0x4EFDA0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4EFDA9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4efdc0(&mut r) { self.gen_bt.push(0x4EFDA9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F53E0, 0x4EFDA9);
                fl_a = (((self.m.r8(esp.wrapping_add(8)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x4EFDB9; continue; }
                pc = 0x4EFDB0;
                continue;
            }
            0x4EFDB0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4EFDB6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x4EFDB6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F53E0, 0x4EFDB6);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x4EFDB9;
                continue;
            }
            0x4EFDB9 => {
                eax = esi;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F53E0 => {
                fl_a = ecx; fl_b = 0x74;
                ecx = ecx.wrapping_sub(0x74);
                pc = 0x4EFDA0;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4f53f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f53f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F53F0, 0);
        let mut pc = 0x4F53F0u32;
        loop {
            match pc {
            0x4F53F0 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x10)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4F53FD; continue; }
                pc = 0x4F53F6;
                continue;
            }
            0x4F53F6 => {
                eax = self.m.r32(esp.wrapping_add(4));
                self.m.w32(ecx.wrapping_add(0xC), (eax));
                pc = 0x4F53FD;
                continue;
            }
            0x4F53FD => {
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4f5400 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f5400(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F5400, 0);
        let mut pc = 0x4F5400u32;
        loop {
            match pc {
            0x4F5400 => {
                eax = self.m.r32(ecx.wrapping_add(8));
                edx = self.m.r32(esp.wrapping_add(4));
                self.m.w32(edx, (eax));
                eax = self.m.r32(ecx.wrapping_add(0xC));
                ecx = self.m.r32(esp.wrapping_add(8));
                self.m.w32(ecx, (eax));
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4f5420 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f5420(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F5420, 0);
        let mut pc = 0x4F5420u32;
        loop {
            match pc {
            0x4F5420 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ecx.wrapping_add(0xC), (eax));
                self.m.w32(ecx.wrapping_add(0x10), (eax));
                self.m.w32(ecx.wrapping_add(0x14), (eax));
                self.m.w32(ecx.wrapping_add(0x18), (eax));
                self.m.w32(ecx.wrapping_add(8), (eax));
                self.m.w32(ecx.wrapping_add(0x1C), (eax));
                self.m.w32(ecx.wrapping_add(0x20), (eax));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4f5440 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f5440(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F5440, 0);
        let mut pc = 0x4F5440u32;
        loop {
            match pc {
            0x4F5440 => {
                fl_a = (((self.m.r8(esp.wrapping_add(4)) as u32) & 1) & 0xFF); fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                self.m.w32(esi, (0x6640CC));
                if fl_a == 0 { pc = 0x4F5459; continue; }
                pc = 0x4F5450;
                continue;
            }
            0x4F5450 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F5456);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x4F5456); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5440, 0x4F5456);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x4F5459;
                continue;
            }
            0x4F5459 => {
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

    /// WA 0x4f5460 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f5460(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F5460, 0);
        let mut pc = 0x4F5460u32;
        loop {
            match pc {
            0x4F5460 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                self.m.w32(ebx, (0x6640CC));
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x10));
                self.m.w32(ebx.wrapping_add(4), (eax));
                eax = self.m.r32(eax.wrapping_add(0x24));
                eax = self.m.r32(eax.wrapping_add(0xD778));
                fl_a = eax; fl_b = 0xFFFFFFFF;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F55A0; continue; }
                pc = 0x4F5488;
                continue;
            }
            0x4F5488 => {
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
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F54A4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5238e0(&mut r) { self.gen_bt.push(0x4F54A4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5460, 0x4F54A4);
                self.m.w32(ebx.wrapping_add(8), (eax));
                ecx = self.m.r32(esi.wrapping_add(0xC));
                eax = self.m.r32(esi);
                let addo = 3;
                ecx = ecx.wrapping_add(3);
                fl_a = ecx; fl_b = addo;
                ecx = ecx & 0xFFFFFFFC;
                fl_a = ecx; fl_b = 0;
                self.m.w32(esi.wrapping_add(0xC), (ecx));
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                ecx = self.m.r32(eax);
                self.m.w32(ebx.wrapping_add(0xC), (ecx));
                edx = self.m.r32(eax.wrapping_add(4));
                self.m.w32(ebx.wrapping_add(0x10), (edx));
                ecx = self.m.r32(eax.wrapping_add(8));
                self.m.w32(ebx.wrapping_add(0x14), (ecx));
                edx = self.m.r32(eax.wrapping_add(0xC));
                self.m.w32(ebx.wrapping_add(0x18), (edx));
                ecx = self.m.r32(eax.wrapping_add(0x10));
                self.m.w32(ebx.wrapping_add(0x1C), (ecx));
                edx = self.m.r32(eax.wrapping_add(0x14));
                self.m.w32(ebx.wrapping_add(0x20), (edx));
                let addo = 0x18;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(0x18)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                edx = ebx.wrapping_add(0x28);
                edi = 0x10;
                pc = 0x4F54E6;
                continue;
            }
            0x4F54E6 => {
                eax = self.m.r32(esi.wrapping_add(0xC));
                ecx = self.m.r32(esi);
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0xC), (eax));
                ecx = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)));
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_add(0xC), (eax));
                self.m.w32(edx.wrapping_sub(4), (ecx));
                eax = self.m.r32(esi.wrapping_add(0xC));
                ecx = self.m.r32(esi);
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0xC), (eax));
                ecx = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)));
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_add(0xC), (eax));
                eax = ecx;
                eax = eax & 0xD0000;
                fl_a = eax; fl_b = 0;
                fl_a = ecx & 0x800000; fl_b = 0;
                if fl_a == 0 { pc = 0x4F552B; continue; }
                pc = 0x4F5526;
                continue;
            }
            0x4F5526 => {
                eax = eax | 0x100000;
                fl_a = eax; fl_b = 0;
                pc = 0x4F552B;
                continue;
            }
            0x4F552B => {
                fl_a = ecx & 0x1000000; fl_b = 0;
                if fl_a == 0 { pc = 0x4F5538; continue; }
                pc = 0x4F5533;
                continue;
            }
            0x4F5533 => {
                eax = eax | 0x200000;
                fl_a = eax; fl_b = 0;
                pc = 0x4F5538;
                continue;
            }
            0x4F5538 => {
                fl_a = ecx & 0x4000000; fl_b = 0;
                if fl_a == 0 { pc = 0x4F5545; continue; }
                pc = 0x4F5540;
                continue;
            }
            0x4F5540 => {
                eax = eax | 0x400000;
                fl_a = eax; fl_b = 0;
                pc = 0x4F5545;
                continue;
            }
            0x4F5545 => {
                ecx = ecx & 0xFFFF;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = 0x351;
                if fl_a >= fl_b { pc = 0x4F5564; continue; }
                pc = 0x4F5553;
                continue;
            }
            0x4F5553 => {
                ecx = ecx & 0xFFFF;
                fl_a = ecx; fl_b = 0;
                ecx = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A82C8));
                ecx = ecx | eax;
                fl_a = ecx; fl_b = 0;
                pc = 0x4F5566;
                continue;
            }
            0x4F5564 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4F5566;
                continue;
            }
            0x4F5566 => {
                self.m.w32(edx, (ecx));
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
                self.m.w32(edx.wrapping_add(4), (eax));
                eax = self.m.r32(ecx.wrapping_add(4));
                self.m.w32(edx.wrapping_add(8), (eax));
                ecx = self.m.r32(ecx.wrapping_add(8));
                self.m.w32(edx.wrapping_add(0xC), (ecx));
                let addo = 0xC;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(0xC)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                let addo = 0x14;
                edx = edx.wrapping_add(0x14);
                fl_a = edx; fl_b = addo;
                fl_a = edi; fl_b = 1;
                edi = edi.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x4F54E6; continue; }
                pc = 0x4F5599;
                continue;
            }
            0x4F5599 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebx;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F55A0 => {
                let addo = 0xFFFFFFDF;
                eax = eax.wrapping_add(0xFFFFFFDF);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0xA;
                eax = self.m.r32(esi.wrapping_add(0xC));
                if fl_a >= fl_b { pc = 0x4F56C4; continue; }
                pc = 0x4F55AF;
                continue;
            }
            0x4F55AF => {
                edx = self.m.r32(esi);
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0xC), (eax));
                ecx = self.m.r32(eax.wrapping_add(edx.wrapping_mul(1)));
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_add(0xC), (eax));
                eax = ecx;
                ecx = ecx & 0xFFFF;
                fl_a = ecx; fl_b = 0;
                eax = eax & 0xFFFF0000;
                fl_a = eax; fl_b = 0;
                fl_a = ecx; fl_b = 0x279;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F55DD; continue; }
                pc = 0x4F55D8;
                continue;
            }
            0x4F55D8 => {
                fl_a = ecx; fl_b = 0xD;
                ecx = ecx.wrapping_sub(0xD);
                pc = 0x4F55E8;
                continue;
            }
            0x4F55DD => {
                fl_a = ecx; fl_b = 0x26C;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F55E8; continue; }
                pc = 0x4F55E5;
                continue;
            }
            0x4F55E5 => {
                let addo = 0x41;
                ecx = ecx.wrapping_add(0x41);
                fl_a = ecx; fl_b = addo;
                pc = 0x4F55E8;
                continue;
            }
            0x4F55E8 => {
                ecx = ecx | eax;
                fl_a = ecx; fl_b = 0;
                self.m.w32(ebx.wrapping_add(8), (ecx));
                ecx = self.m.r32(esi.wrapping_add(0xC));
                eax = self.m.r32(esi);
                let addo = 3;
                ecx = ecx.wrapping_add(3);
                fl_a = ecx; fl_b = addo;
                ecx = ecx & 0xFFFFFFFC;
                fl_a = ecx; fl_b = 0;
                self.m.w32(esi.wrapping_add(0xC), (ecx));
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                ecx = self.m.r32(eax);
                self.m.w32(ebx.wrapping_add(0xC), (ecx));
                edx = self.m.r32(eax.wrapping_add(4));
                self.m.w32(ebx.wrapping_add(0x10), (edx));
                ecx = self.m.r32(eax.wrapping_add(8));
                self.m.w32(ebx.wrapping_add(0x14), (ecx));
                edx = self.m.r32(eax.wrapping_add(0xC));
                self.m.w32(ebx.wrapping_add(0x18), (edx));
                ecx = self.m.r32(eax.wrapping_add(0x10));
                self.m.w32(ebx.wrapping_add(0x1C), (ecx));
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebx.wrapping_add(0x20), (edx));
                let addo = 0x18;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(0x18)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                ecx = ebx.wrapping_add(0x28);
                ebp = 0x10;
                pc = 0x4F5630;
                continue;
            }
            0x4F5630 => {
                eax = self.m.r32(esi.wrapping_add(0xC));
                edx = self.m.r32(esi);
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0xC), (eax));
                edx = self.m.r32(eax.wrapping_add(edx.wrapping_mul(1)));
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_add(0xC), (eax));
                self.m.w32(ecx.wrapping_sub(4), (edx));
                eax = self.m.r32(esi.wrapping_add(0xC));
                edx = self.m.r32(esi);
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0xC), (eax));
                edx = self.m.r32(eax.wrapping_add(edx.wrapping_mul(1)));
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                edi = edx;
                edx = edx & 0xFFFF;
                fl_a = edx; fl_b = 0;
                self.m.w32(esi.wrapping_add(0xC), (eax));
                eax = edx;
                edi = edi & 0xFFFF0000;
                fl_a = edi; fl_b = 0;
                fl_a = eax; fl_b = 0x279;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F567D; continue; }
                pc = 0x4F5678;
                continue;
            }
            0x4F5678 => {
                fl_a = eax; fl_b = 0xD;
                eax = eax.wrapping_sub(0xD);
                pc = 0x4F5687;
                continue;
            }
            0x4F567D => {
                fl_a = eax; fl_b = 0x26C;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F5687; continue; }
                pc = 0x4F5684;
                continue;
            }
            0x4F5684 => {
                let addo = 0x41;
                eax = eax.wrapping_add(0x41);
                fl_a = eax; fl_b = addo;
                pc = 0x4F5687;
                continue;
            }
            0x4F5687 => {
                eax = eax | edi;
                fl_a = eax; fl_b = 0;
                self.m.w32(ecx, (eax));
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
                self.m.w32(ecx.wrapping_add(4), (eax));
                eax = self.m.r32(edx.wrapping_add(4));
                self.m.w32(ecx.wrapping_add(8), (eax));
                edx = self.m.r32(edx.wrapping_add(8));
                self.m.w32(ecx.wrapping_add(0xC), (edx));
                let addo = 0xC;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(0xC)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                let addo = 0x14;
                ecx = ecx.wrapping_add(0x14);
                fl_a = ecx; fl_b = addo;
                fl_a = ebp; fl_b = 1;
                ebp = ebp.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x4F5630; continue; }
                pc = 0x4F56BC;
                continue;
            }
            0x4F56BC => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebx;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F56C4 => {
                ecx = self.m.r32(esi);
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                { let v = 0x15C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebx.wrapping_add(8);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0xC), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F56E0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x4F56E0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5460, 0x4F56E0);
                let addo = 0x15C;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(0x15C)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebx;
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

    /// WA 0x4f5700 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f5700(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F5700, 0);
        let mut pc = 0x4F5700u32;
        loop {
            match pc {
            0x4F5700 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x10));
                eax = self.m.r32(esi);
                ebx = ecx;
                ecx = self.m.r32(esi.wrapping_add(0xC));
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)), (0x20) as u8);
                ebp = 1;
                let addo = ebp;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(ebp)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esi.wrapping_add(0xC));
                self.m.w32(esi.wrapping_add(8), (edi));
                eax = self.m.r32(ebx.wrapping_add(4));
                edx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0xFFFFFFFF;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F581D; continue; }
                pc = 0x4F5734;
                continue;
            }
            0x4F5734 => {
                eax = self.m.r32(ebx.wrapping_add(8));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F573C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523850(&mut r) { self.gen_bt.push(0x4F573C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5700, 0x4F573C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F5744);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460b0(&mut r) { self.gen_bt.push(0x4F5744); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5700, 0x4F5744);
                eax = ebx.wrapping_add(0xC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebp.wrapping_add(0x17);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F5750);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x4F5750); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5700, 0x4F5750);
                edi = ebx.wrapping_add(0x28);
                self.m.w32(esp.wrapping_add(0x14), (0x10));
                pc = 0x4F5765;
                continue;
            }
            0x4F5760 => {
                ebp = 1;
                pc = 0x4F5765;
                continue;
            }
            0x4F5765 => {
                fl_a = (((self.m.r8(esi.wrapping_add(0xC)) as u32) & 3) & 0xFF); fl_b = 0;
                eax = self.m.r32(edi.wrapping_sub(4));
                if fl_a == 0 { pc = 0x4F5782; continue; }
                pc = 0x4F576E;
                continue;
            }
            0x4F576E => {
                pc = 0x4F5770;
                continue;
            }
            0x4F5770 => {
                edx = self.m.r32(esi.wrapping_add(0xC));
                ecx = self.m.r32(esi);
                self.m.w8(ecx.wrapping_add(edx.wrapping_mul(1)), (0xFF) as u8);
                let addo = ebp;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(ebp)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                fl_a = (((self.m.r8(esi.wrapping_add(0xC)) as u32) & 3) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x4F5770; continue; }
                pc = 0x4F5782;
                continue;
            }
            0x4F5782 => {
                edx = self.m.r32(esi.wrapping_add(0xC));
                ecx = self.m.r32(esi);
                self.m.w32(ecx.wrapping_add(edx.wrapping_mul(1)), (eax));
                ebp = 4;
                let addo = ebp;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(ebp)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                ebx = self.m.r32(esi.wrapping_add(0xC));
                self.m.w32(esi.wrapping_add(8), (ebx));
                eax = self.m.r32(edi);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F579F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523850(&mut r) { self.gen_bt.push(0x4F579F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5700, 0x4F579F);
                fl_a = (((ebx & 0xFF) & 3) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x4F57B7; continue; }
                pc = 0x4F57A4;
                continue;
            }
            0x4F57A4 => {
                edx = self.m.r32(esi.wrapping_add(0xC));
                ecx = self.m.r32(esi);
                self.m.w8(ecx.wrapping_add(edx.wrapping_mul(1)), (0xFF) as u8);
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                fl_a = (((self.m.r8(esi.wrapping_add(0xC)) as u32) & 3) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x4F57A4; continue; }
                pc = 0x4F57B7;
                continue;
            }
            0x4F57B7 => {
                edx = self.m.r32(esi.wrapping_add(0xC));
                ecx = self.m.r32(esi);
                self.m.w32(ecx.wrapping_add(edx.wrapping_mul(1)), (eax));
                let addo = ebp;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(ebp)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0xC));
                fl_a = (((eax & 0xFF) & 3) & 0xFF); fl_b = 0;
                self.m.w32(esi.wrapping_add(8), (eax));
                if fl_a == 0 { pc = 0x4F57E3; continue; }
                pc = 0x4F57CC;
                continue;
            }
            0x4F57CC => {
                pc = 0x4F57D0;
                continue;
            }
            0x4F57D0 => {
                ecx = self.m.r32(esi.wrapping_add(0xC));
                eax = self.m.r32(esi);
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)), (0xFF) as u8);
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                fl_a = (((self.m.r8(esi.wrapping_add(0xC)) as u32) & 3) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x4F57D0; continue; }
                pc = 0x4F57E3;
                continue;
            }
            0x4F57E3 => {
                eax = self.m.r32(esi);
                let addo = self.m.r32(esi.wrapping_add(0xC));
                eax = eax.wrapping_add(self.m.r32(esi.wrapping_add(0xC)));
                fl_a = eax; fl_b = addo;
                edx = self.m.r32(edi.wrapping_add(4));
                self.m.w32(eax, (edx));
                ecx = self.m.r32(edi.wrapping_add(8));
                self.m.w32(eax.wrapping_add(4), (ecx));
                edx = self.m.r32(edi.wrapping_add(0xC));
                self.m.w32(eax.wrapping_add(8), (edx));
                let addo = 0xC;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(0xC)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0xC));
                let addo = 0x14;
                edi = edi.wrapping_add(0x14);
                fl_a = edi; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x14)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x14), v); }
                self.m.w32(esi.wrapping_add(8), (eax));
                if fl_a != fl_b { pc = 0x4F5760; continue; }
                pc = 0x4F5811;
                continue;
            }
            0x4F5811 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F581D => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax.wrapping_add(0x7E20)) as u32)) & 0xFF);
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if (fl_a as u8 as i8) <= 0 { pc = 0x4F58CA; continue; }
                pc = 0x4F582B;
                continue;
            }
            0x4F582B => {
                eax = self.m.r32(ebx.wrapping_add(8));
                ecx = eax;
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                ecx = ecx & 0xFFFF0000;
                fl_a = ecx; fl_b = 0;
                fl_a = eax; fl_b = 0x2AD;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F5847; continue; }
                pc = 0x4F5842;
                continue;
            }
            0x4F5842 => {
                fl_a = eax; fl_b = 0x41;
                eax = eax.wrapping_sub(0x41);
                pc = 0x4F5851;
                continue;
            }
            0x4F5847 => {
                fl_a = eax; fl_b = 0x26C;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F5851; continue; }
                pc = 0x4F584E;
                continue;
            }
            0x4F584E => {
                let addo = 0xD;
                eax = eax.wrapping_add(0xD);
                fl_a = eax; fl_b = addo;
                pc = 0x4F5851;
                continue;
            }
            0x4F5851 => {
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F585B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460b0(&mut r) { self.gen_bt.push(0x4F585B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5700, 0x4F585B);
                eax = ebx.wrapping_add(0xC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x18;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F5869);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x4F5869); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5700, 0x4F5869);
                let addo = 0x28;
                ebx = ebx.wrapping_add(0x28);
                fl_a = ebx; fl_b = addo;
                ebp = edi.wrapping_sub(8);
                pc = 0x4F5870;
                continue;
            }
            0x4F5870 => {
                ecx = self.m.r32(ebx.wrapping_sub(4));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F587B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460b0(&mut r) { self.gen_bt.push(0x4F587B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5700, 0x4F587B);
                eax = self.m.r32(ebx);
                ecx = eax;
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                ecx = ecx & 0xFFFF0000;
                fl_a = ecx; fl_b = 0;
                fl_a = eax; fl_b = 0x2AD;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F5896; continue; }
                pc = 0x4F5891;
                continue;
            }
            0x4F5891 => {
                fl_a = eax; fl_b = 0x41;
                eax = eax.wrapping_sub(0x41);
                pc = 0x4F58A0;
                continue;
            }
            0x4F5896 => {
                fl_a = eax; fl_b = 0x26C;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F58A0; continue; }
                pc = 0x4F589D;
                continue;
            }
            0x4F589D => {
                let addo = 0xD;
                eax = eax.wrapping_add(0xD);
                fl_a = eax; fl_b = addo;
                pc = 0x4F58A0;
                continue;
            }
            0x4F58A0 => {
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F58AA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460b0(&mut r) { self.gen_bt.push(0x4F58AA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5700, 0x4F58AA);
                edx = ebx.wrapping_add(4);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0xC;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F58B8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x4F58B8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5700, 0x4F58B8);
                let addo = 0x14;
                ebx = ebx.wrapping_add(0x14);
                fl_a = ebx; fl_b = addo;
                fl_a = ebp; fl_b = 1;
                ebp = ebp.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x4F5870; continue; }
                pc = 0x4F58C0;
                continue;
            }
            0x4F58C0 => {
                eax = edi.wrapping_sub(0xB);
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
            0x4F58CA => {
                if fl_a != 0 { pc = 0x4F5AC6; continue; }
                pc = 0x4F58D0;
                continue;
            }
            0x4F58D0 => {
                fl_a = self.m.r32(eax.wrapping_add(0x7E44)); fl_b = 0;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F5AC6; continue; }
                pc = 0x4F58DD;
                continue;
            }
            0x4F58DD => {
                edx = edi.wrapping_add(3);
                edi = self.m.r32(ebx.wrapping_add(8));
                eax = edi;
                edx = edx & 0xFFFFFFFC;
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F58ED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523930(&mut r) { self.gen_bt.push(0x4F58ED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5700, 0x4F58ED);
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x4F591F; continue; }
                pc = 0x4F58F1;
                continue;
            }
            0x4F58F1 => {
                ecx = self.m.r32(ebx.wrapping_add(4));
                edi = self.m.r32(ecx.wrapping_add(0x7E44));
                ecx = self.m.r32(ecx.wrapping_add(0x520));
                self.m.w32(ecx.wrapping_add(edi.wrapping_mul(8)), (edx));
                ecx = self.m.r32(ebx.wrapping_add(4));
                edi = self.m.r32(ecx.wrapping_add(0x7E44));
                ecx = self.m.r32(ecx.wrapping_add(0x520));
                self.m.w32(ecx.wrapping_add(edi.wrapping_mul(8)).wrapping_add(4), (eax));
                eax = self.m.r32(ebx.wrapping_add(4));
                let addo = ebp;
                { let v = (self.m.r32(eax.wrapping_add(0x7E44)).wrapping_add(ebp)); self.m.w32(eax.wrapping_add(0x7E44), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x7E44)); fl_b = addo;
                pc = 0x4F591F;
                continue;
            }
            0x4F591F => {
                let addo = 0x1C;
                edx = edx.wrapping_add(0x1C);
                fl_a = edx; fl_b = addo;
                ebp = ebx.wrapping_add(0x3C);
                self.m.w32(esp.wrapping_add(0x14), (4));
                pc = 0x4F5930;
                continue;
            }
            0x4F5930 => {
                ecx = self.m.r32(ebp.wrapping_sub(0x14));
                eax = ecx;
                edi = ecx;
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                edi = edi & 0xFFFF0000;
                fl_a = edi; fl_b = 0;
                fl_a = eax; fl_b = 0x2AD;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F5951; continue; }
                pc = 0x4F594C;
                continue;
            }
            0x4F594C => {
                fl_a = eax; fl_b = 0x41;
                eax = eax.wrapping_sub(0x41);
                pc = 0x4F595B;
                continue;
            }
            0x4F5951 => {
                fl_a = eax; fl_b = 0x26C;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F595B; continue; }
                pc = 0x4F5958;
                continue;
            }
            0x4F5958 => {
                let addo = 0xD;
                eax = eax.wrapping_add(0xD);
                fl_a = eax; fl_b = addo;
                pc = 0x4F595B;
                continue;
            }
            0x4F595B => {
                eax = eax | edi;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = ecx;
                if fl_a == fl_b { pc = 0x4F5990; continue; }
                pc = 0x4F5961;
                continue;
            }
            0x4F5961 => {
                ecx = self.m.r32(ebx.wrapping_add(4));
                edi = self.m.r32(ecx.wrapping_add(0x7E44));
                ecx = self.m.r32(ecx.wrapping_add(0x520));
                self.m.w32(ecx.wrapping_add(edi.wrapping_mul(8)), (edx));
                ecx = self.m.r32(ebx.wrapping_add(4));
                edi = self.m.r32(ecx.wrapping_add(0x7E44));
                ecx = self.m.r32(ecx.wrapping_add(0x520));
                self.m.w32(ecx.wrapping_add(edi.wrapping_mul(8)).wrapping_add(4), (eax));
                eax = self.m.r32(ebx.wrapping_add(4));
                let addo = 1;
                { let v = (self.m.r32(eax.wrapping_add(0x7E44)).wrapping_add(1)); self.m.w32(eax.wrapping_add(0x7E44), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x7E44)); fl_b = addo;
                pc = 0x4F5990;
                continue;
            }
            0x4F5990 => {
                ecx = self.m.r32(ebp);
                eax = ecx;
                edi = ecx;
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                let addo = 0x14;
                edx = edx.wrapping_add(0x14);
                fl_a = edx; fl_b = addo;
                edi = edi & 0xFFFF0000;
                fl_a = edi; fl_b = 0;
                fl_a = eax; fl_b = 0x2AD;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F59B1; continue; }
                pc = 0x4F59AC;
                continue;
            }
            0x4F59AC => {
                fl_a = eax; fl_b = 0x41;
                eax = eax.wrapping_sub(0x41);
                pc = 0x4F59BB;
                continue;
            }
            0x4F59B1 => {
                fl_a = eax; fl_b = 0x26C;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F59BB; continue; }
                pc = 0x4F59B8;
                continue;
            }
            0x4F59B8 => {
                let addo = 0xD;
                eax = eax.wrapping_add(0xD);
                fl_a = eax; fl_b = addo;
                pc = 0x4F59BB;
                continue;
            }
            0x4F59BB => {
                eax = eax | edi;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = ecx;
                if fl_a == fl_b { pc = 0x4F59F0; continue; }
                pc = 0x4F59C1;
                continue;
            }
            0x4F59C1 => {
                ecx = self.m.r32(ebx.wrapping_add(4));
                edi = self.m.r32(ecx.wrapping_add(0x7E44));
                ecx = self.m.r32(ecx.wrapping_add(0x520));
                self.m.w32(ecx.wrapping_add(edi.wrapping_mul(8)), (edx));
                ecx = self.m.r32(ebx.wrapping_add(4));
                edi = self.m.r32(ecx.wrapping_add(0x7E44));
                ecx = self.m.r32(ecx.wrapping_add(0x520));
                self.m.w32(ecx.wrapping_add(edi.wrapping_mul(8)).wrapping_add(4), (eax));
                eax = self.m.r32(ebx.wrapping_add(4));
                let addo = 1;
                { let v = (self.m.r32(eax.wrapping_add(0x7E44)).wrapping_add(1)); self.m.w32(eax.wrapping_add(0x7E44), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x7E44)); fl_b = addo;
                pc = 0x4F59F0;
                continue;
            }
            0x4F59F0 => {
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                eax = ecx;
                edi = ecx;
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                let addo = 0x14;
                edx = edx.wrapping_add(0x14);
                fl_a = edx; fl_b = addo;
                edi = edi & 0xFFFF0000;
                fl_a = edi; fl_b = 0;
                fl_a = eax; fl_b = 0x2AD;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F5A11; continue; }
                pc = 0x4F5A0C;
                continue;
            }
            0x4F5A0C => {
                fl_a = eax; fl_b = 0x41;
                eax = eax.wrapping_sub(0x41);
                pc = 0x4F5A1B;
                continue;
            }
            0x4F5A11 => {
                fl_a = eax; fl_b = 0x26C;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F5A1B; continue; }
                pc = 0x4F5A18;
                continue;
            }
            0x4F5A18 => {
                let addo = 0xD;
                eax = eax.wrapping_add(0xD);
                fl_a = eax; fl_b = addo;
                pc = 0x4F5A1B;
                continue;
            }
            0x4F5A1B => {
                eax = eax | edi;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = ecx;
                if fl_a == fl_b { pc = 0x4F5A50; continue; }
                pc = 0x4F5A21;
                continue;
            }
            0x4F5A21 => {
                ecx = self.m.r32(ebx.wrapping_add(4));
                edi = self.m.r32(ecx.wrapping_add(0x7E44));
                ecx = self.m.r32(ecx.wrapping_add(0x520));
                self.m.w32(ecx.wrapping_add(edi.wrapping_mul(8)), (edx));
                ecx = self.m.r32(ebx.wrapping_add(4));
                edi = self.m.r32(ecx.wrapping_add(0x7E44));
                ecx = self.m.r32(ecx.wrapping_add(0x520));
                self.m.w32(ecx.wrapping_add(edi.wrapping_mul(8)).wrapping_add(4), (eax));
                eax = self.m.r32(ebx.wrapping_add(4));
                let addo = 1;
                { let v = (self.m.r32(eax.wrapping_add(0x7E44)).wrapping_add(1)); self.m.w32(eax.wrapping_add(0x7E44), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x7E44)); fl_b = addo;
                pc = 0x4F5A50;
                continue;
            }
            0x4F5A50 => {
                ecx = self.m.r32(ebp.wrapping_add(0x28));
                eax = ecx;
                edi = ecx;
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                let addo = 0x14;
                edx = edx.wrapping_add(0x14);
                fl_a = edx; fl_b = addo;
                edi = edi & 0xFFFF0000;
                fl_a = edi; fl_b = 0;
                fl_a = eax; fl_b = 0x2AD;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F5A71; continue; }
                pc = 0x4F5A6C;
                continue;
            }
            0x4F5A6C => {
                fl_a = eax; fl_b = 0x41;
                eax = eax.wrapping_sub(0x41);
                pc = 0x4F5A7B;
                continue;
            }
            0x4F5A71 => {
                fl_a = eax; fl_b = 0x26C;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F5A7B; continue; }
                pc = 0x4F5A78;
                continue;
            }
            0x4F5A78 => {
                let addo = 0xD;
                eax = eax.wrapping_add(0xD);
                fl_a = eax; fl_b = addo;
                pc = 0x4F5A7B;
                continue;
            }
            0x4F5A7B => {
                eax = eax | edi;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = ecx;
                if fl_a == fl_b { pc = 0x4F5AB0; continue; }
                pc = 0x4F5A81;
                continue;
            }
            0x4F5A81 => {
                ecx = self.m.r32(ebx.wrapping_add(4));
                edi = self.m.r32(ecx.wrapping_add(0x7E44));
                ecx = self.m.r32(ecx.wrapping_add(0x520));
                self.m.w32(ecx.wrapping_add(edi.wrapping_mul(8)), (edx));
                ecx = self.m.r32(ebx.wrapping_add(4));
                edi = self.m.r32(ecx.wrapping_add(0x7E44));
                ecx = self.m.r32(ecx.wrapping_add(0x520));
                self.m.w32(ecx.wrapping_add(edi.wrapping_mul(8)).wrapping_add(4), (eax));
                eax = self.m.r32(ebx.wrapping_add(4));
                let addo = 1;
                { let v = (self.m.r32(eax.wrapping_add(0x7E44)).wrapping_add(1)); self.m.w32(eax.wrapping_add(0x7E44), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x7E44)); fl_b = addo;
                pc = 0x4F5AB0;
                continue;
            }
            0x4F5AB0 => {
                let addo = 0x10;
                edx = edx.wrapping_add(0x10);
                fl_a = edx; fl_b = addo;
                let addo = 0x50;
                ebp = ebp.wrapping_add(0x50);
                fl_a = ebp; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x14)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x14), v); }
                if fl_a != fl_b { pc = 0x4F5930; continue; }
                pc = 0x4F5AC1;
                continue;
            }
            0x4F5AC1 => {
                ebp = 1;
                pc = 0x4F5AC6;
                continue;
            }
            0x4F5AC6 => {
                let addo = 8;
                ebx = ebx.wrapping_add(8);
                fl_a = ebx; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x15C;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F5AD4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x4F5AD4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5700, 0x4F5AD4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebp;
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

    /// WA 0x4f5ae0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f5ae0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F5AE0, 0);
        let mut pc = 0x4F5AE0u32;
        loop {
            match pc {
            0x4F5AE0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(8));
                fl_a = eax & eax; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                if fl_a == 0 { pc = 0x4F5B9B; continue; }
                pc = 0x4F5AF7;
                continue;
            }
            0x4F5AF7 => {
                fl_a = self.m.r32(esi.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x4F5B9B; continue; }
                pc = 0x4F5B01;
                continue;
            }
            0x4F5B01 => {
                ecx = self.m.r32(esi.wrapping_add(0x10));
                ebx = self.m.r32(esi.wrapping_add(0x18));
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ebx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x4F5B11)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                edi = self.m.r32(esi.wrapping_add(0xC));
                edx = self.m.r32(esi.wrapping_add(0x1C));
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                fl_a = edx; fl_b = self.m.r32(esi.wrapping_add(0x20));
                self.m.w32(esi.wrapping_add(0xC), (eax));
                if fl_a == fl_b { pc = 0x4F5B9B; continue; }
                pc = 0x4F5B23;
                continue;
            }
            0x4F5B23 => {
                edx = eax;
                edx = edx ^ edi;
                fl_a = edx; fl_b = 0;
                fl_a = edx & 0xFFFF0000; fl_b = 0;
                if fl_a != 0 { pc = 0x4F5B40; continue; }
                pc = 0x4F5B2F;
                continue;
            }
            0x4F5B2F => {
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4F5B3C; continue; }
                pc = 0x4F5B35;
                continue;
            }
            0x4F5B35 => {
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F5B40; continue; }
                pc = 0x4F5B3C;
                continue;
            }
            0x4F5B3C => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x4F5B9B; continue; }
                pc = 0x4F5B40;
                continue;
            }
            0x4F5B40 => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x4F5B52; continue; }
                pc = 0x4F5B44;
                continue;
            }
            0x4F5B44 => {
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                eax = eax.wrapping_mul(ebx);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F5B50);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x4F5B50); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5AE0, 0x4F5B50);
                pc = 0x4F5B54;
                continue;
            }
            0x4F5B52 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4F5B54;
                continue;
            }
            0x4F5B54 => {
                ecx = self.m.r32(esi.wrapping_add(0x20));
                edx = ecx.wrapping_add(ecx.wrapping_mul(4));
                edi = self.m.r32(esi.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x24));
                edx = esi.wrapping_add(edx.wrapping_mul(4));
                self.m.w32(esi.wrapping_add(0xC), (edi));
                edi = ecx.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0xA);
                edi = self.m.r32(esi.wrapping_add(edi.wrapping_mul(4)));
                self.m.w32(esi.wrapping_add(8), (edi));
                edi = self.m.r32(edx.wrapping_add(0x2C));
                self.m.w32(esi.wrapping_add(0x10), (edi));
                edi = self.m.r32(edx.wrapping_add(0x30));
                self.m.w32(esi.wrapping_add(0x14), (edi));
                edx = self.m.r32(edx.wrapping_add(0x34));
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                ecx = ecx & 0x8000000F;
                fl_a = ecx; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x18), (edx));
                if (fl_a as i32) >= 0 { pc = 0x4F5B90; continue; }
                pc = 0x4F5B8B;
                continue;
            }
            0x4F5B8B => {
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                ecx = ecx | 0xFFFFFFF0;
                fl_a = ecx; fl_b = 0;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = 0;
                pc = 0x4F5B90;
                continue;
            }
            0x4F5B90 => {
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x20), (ecx));
                if fl_a != 0 { pc = 0x4F5AF7; continue; }
                pc = 0x4F5B9B;
                continue;
            }
            0x4F5B9B => {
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

    /// WA 0x4f5bb0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f5bb0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F5BB0, 0);
        let mut pc = 0x4F5BB0u32;
        loop {
            match pc {
            0x4F5BB0 => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(esp.wrapping_add(4));
                eax = self.m.r32(eax.wrapping_add(0x18));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F5BBE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F5BBE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5BB0, 0x4F5BBE);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4f5bd0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f5bd0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F5BD0, 0);
        let mut pc = 0x4F5BD0u32;
        loop {
            match pc {
            0x4F5BD0 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                ebx = self.m.r32(esi.wrapping_add(0x1C));
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                ebx = ebx & 0x8000000F;
                fl_a = ebx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x4F5BEA; continue; }
                pc = 0x4F5BE5;
                continue;
            }
            0x4F5BE5 => {
                ebx = ebx.wrapping_sub(1);
                fl_a = ebx; fl_b = 0;
                ebx = ebx | 0xFFFFFFF0;
                fl_a = ebx; fl_b = 0;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = 0;
                pc = 0x4F5BEA;
                continue;
            }
            0x4F5BEA => {
                fl_a = ebx; fl_b = self.m.r32(esi.wrapping_add(0x20));
                if fl_a == fl_b { pc = 0x4F5CD3; continue; }
                pc = 0x4F5BF3;
                continue;
            }
            0x4F5BF3 => {
                eax = self.m.r32(esi.wrapping_add(4));
                ecx = self.m.r32(eax.wrapping_add(4));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x18));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x18));
                eax = esp.wrapping_add(0xC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x14);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F5C1C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F5C1C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5BD0, 0x4F5C1C);
                fl_a = edi; fl_b = 0x8001D5;
                if fl_a != fl_b { pc = 0x4F5C2E; continue; }
                pc = 0x4F5C24;
                continue;
            }
            0x4F5C24 => {
                self.m.w32(esp.wrapping_add(0xC), (8));
                pc = 0x4F5C45;
                continue;
            }
            0x4F5C2E => {
                fl_a = edi; fl_b = 0x80012D;
                if fl_a != fl_b { pc = 0x4F5C45; continue; }
                pc = 0x4F5C36;
                continue;
            }
            0x4F5C36 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                ecx = eax.wrapping_mul(4);
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                pc = 0x4F5C45;
                continue;
            }
            0x4F5C45 => {
                eax = self.m.r32(esi.wrapping_add(0x1C));
                edx = eax.wrapping_add(eax.wrapping_mul(4));
                eax = self.m.r32(esp.wrapping_add(0x1C));
                self.m.w32(esi.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x24), (eax));
                eax = self.m.r32(esi.wrapping_add(0x1C));
                let addo = 2;
                eax = eax.wrapping_add(2);
                fl_a = eax; fl_b = addo;
                ecx = eax.wrapping_add(eax.wrapping_mul(4));
                self.m.w32(esi.wrapping_add(ecx.wrapping_mul(4)), (edi));
                eax = self.m.r32(esi.wrapping_add(0x1C));
                edx = eax.wrapping_add(eax.wrapping_mul(4));
                eax = self.m.r32(esp.wrapping_add(0x18));
                self.m.w32(esi.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x2C), (eax));
                eax = self.m.r32(esi.wrapping_add(0x1C));
                edx = self.m.r32(esp.wrapping_add(0x10));
                ecx = eax.wrapping_add(eax.wrapping_mul(4));
                self.m.w32(esi.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x30), (edx));
                eax = self.m.r32(esi.wrapping_add(0x1C));
                ecx = self.m.r32(esp.wrapping_add(0xC));
                eax = eax.wrapping_add(eax.wrapping_mul(4));
                self.m.w32(esi.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x34), (ecx));
                fl_a = self.m.r32(esi.wrapping_add(8)) & 0xFFFF; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x1C), (ebx));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a != 0 { pc = 0x4F5CD3; continue; }
                pc = 0x4F5C96;
                continue;
            }
            0x4F5C96 => {
                eax = self.m.r32(esi.wrapping_add(0x20));
                edx = eax.wrapping_add(eax.wrapping_mul(4));
                ecx = esi.wrapping_add(edx.wrapping_mul(4));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                self.m.w32(esi.wrapping_add(0xC), (edx));
                edx = eax.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0xA);
                edx = self.m.r32(esi.wrapping_add(edx.wrapping_mul(4)));
                self.m.w32(esi.wrapping_add(8), (edx));
                edx = self.m.r32(ecx.wrapping_add(0x2C));
                self.m.w32(esi.wrapping_add(0x10), (edx));
                edx = self.m.r32(ecx.wrapping_add(0x30));
                self.m.w32(esi.wrapping_add(0x14), (edx));
                ecx = self.m.r32(ecx.wrapping_add(0x34));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                eax = eax & 0x8000000F;
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x18), (ecx));
                if (fl_a as i32) >= 0 { pc = 0x4F5CD0; continue; }
                pc = 0x4F5CCB;
                continue;
            }
            0x4F5CCB => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                eax = eax | 0xFFFFFFF0;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x4F5CD0;
                continue;
            }
            0x4F5CD0 => {
                self.m.w32(esi.wrapping_add(0x20), (eax));
                pc = 0x4F5CD3;
                continue;
            }
            0x4F5CD3 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4f5ce0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f5ce0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F5CE0, 0);
        let mut pc = 0x4F5CE0u32;
        loop {
            match pc {
            0x4F5CE0 => {
                edx = self.m.r32(esp.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x18));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x1C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F5D07);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6910(&mut r) { self.gen_bt.push(0x4F5D07); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5CE0, 0x4F5D07);
                esp = esp.wrapping_add(0x1C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4f5d10 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f5d10(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F5D10, 0);
        let mut pc = 0x4F5D10u32;
        loop {
            match pc {
            0x4F5D10 => {
                eax = self.m.r32(esp.wrapping_add(0x20));
                edx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x20));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x24));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x24));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x24));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x24));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x24));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F5D42);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6910(&mut r) { self.gen_bt.push(0x4F5D42); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5D10, 0x4F5D42);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x24);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4f5d50 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f5d50(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F5D50, 0);
        let mut pc = 0x4F5D50u32;
        loop {
            match pc {
            0x4F5D50 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(esp.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0xC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x18));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F5D6D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f66e0(&mut r) { self.gen_bt.push(0x4F5D6D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5D50, 0x4F5D6D);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4f5d70 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f5d70(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F5D70, 0);
        let mut pc = 0x4F5D70u32;
        loop {
            match pc {
            0x4F5D70 => {
                eax = ecx;
                edx = self.m.r32(eax.wrapping_add(0x10));
                edx = edx.wrapping_mul(self.m.r32(esp.wrapping_add(8)));
                ecx = self.m.r32(esp.wrapping_add(4));
                eax = self.m.r32(eax.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                fl_c = (((esi as i32) >> (3 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (3 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                let addo = esi;
                edx = edx.wrapping_add(esi);
                fl_a = edx; fl_b = addo;
                eax = (self.m.r8(edx.wrapping_add(eax.wrapping_mul(1))) as u32);
                ecx = ecx & 7;
                fl_a = ecx; fl_b = 0;
                eax = (eax >> ((ecx & 0xFF) & 31));
                fl_a = eax; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = eax & 1;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4f5da0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f5da0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F5DA0, 0);
        let mut pc = 0x4F5DA0u32;
        loop {
            match pc {
            0x4F5DA0 => {
                eax = self.m.r32(esp.wrapping_add(4));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ecx.wrapping_add(0x10));
                esi = esi.wrapping_mul(self.m.r32(esp.wrapping_add(0xC)));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = eax;
                esi = esi.wrapping_add(eax);
                fl_a = esi; fl_b = addo;
                let addo = self.m.r32(ecx.wrapping_add(8));
                esi = esi.wrapping_add(self.m.r32(ecx.wrapping_add(8)));
                fl_a = esi; fl_b = addo;
                edi = edi & 7;
                fl_a = edi; fl_b = 0;
                ecx = edi;
                eax = (eax & !0xFF) | ((1) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF).wrapping_shl((ecx & 0xFF) & 31)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | ((!(eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(esi) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 0;
                edx = (edx & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                edx = (edx & !0xFF) | (((edx & 0xFF).wrapping_shl((ecx & 0xFF) & 31)) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = 0;
                eax = (eax & !0xFF) | (((eax & 0xFF) | (edx & 0xFF)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi, ((eax & 0xFF)) as u8);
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

    /// WA 0x4f5de0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f5de0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F5DE0, 0);
        let mut pc = 0x4F5DE0u32;
        loop {
            match pc {
            0x4F5DE0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = 0;
                self.m.w32(esi, (0x6640EC));
                if fl_a != fl_b { pc = 0x4F5DFB; continue; }
                pc = 0x4F5DEF;
                continue;
            }
            0x4F5DEF => {
                eax = self.m.r32(esi.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F5DF8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x4F5DF8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5DE0, 0x4F5DF8);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x4F5DFB;
                continue;
            }
            0x4F5DFB => {
                fl_a = (((self.m.r8(esp.wrapping_add(8)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x4F5E0B; continue; }
                pc = 0x4F5E02;
                continue;
            }
            0x4F5E02 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F5E08);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x4F5E08); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5DE0, 0x4F5E08);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x4F5E0B;
                continue;
            }
            0x4F5E0B => {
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

    /// WA 0x4f5e20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f5e20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F5E20, 0);
        let mut pc = 0x4F5E20u32;
        loop {
            match pc {
            0x4F5E20 => {
                eax = self.m.r32(ecx.wrapping_add(0x10));
                eax = eax.wrapping_mul(self.m.r32(esp.wrapping_add(8)));
                let addo = self.m.r32(ecx.wrapping_add(8));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(8)));
                fl_a = eax; fl_b = addo;
                ecx = self.m.r32(esp.wrapping_add(4));
                eax = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4f5e40 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f5e40(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F5E40, 0);
        let mut pc = 0x4F5E40u32;
        loop {
            match pc {
            0x4F5E40 => {
                eax = self.m.r32(ecx.wrapping_add(0x10));
                eax = eax.wrapping_mul(self.m.r32(esp.wrapping_add(8)));
                let addo = self.m.r32(ecx.wrapping_add(8));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(8)));
                fl_a = eax; fl_b = addo;
                ecx = (ecx & !0xFF) | (((self.m.r8(esp.wrapping_add(0xC)) as u32)) & 0xFF);
                edx = self.m.r32(esp.wrapping_add(4));
                self.m.w8(eax.wrapping_add(edx.wrapping_mul(1)), ((ecx & 0xFF)) as u8);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4f5e80 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f5e80(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F5E80, 0);
        let mut pc = 0x4F5E80u32;
        loop {
            match pc {
            0x4F5E80 => {
                fl_a = esp; fl_b = 0x100;
                esp = esp.wrapping_sub(0x100);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x114));
                ebx = (self.m.r16(edi.wrapping_add(0xA)) as u32);
                let addo = 0xA;
                edi = edi.wrapping_add(0xA);
                fl_a = edi; fl_b = addo;
                let addo = 2;
                edi = edi.wrapping_add(2);
                fl_a = edi; fl_b = addo;
                fl_a = (((ebx & 0xFFFF)) & 0xFFFF); fl_b = ((1) & 0xFFFF);
                self.m.w8(esp.wrapping_add(0x10), (0) as u8);
                if fl_a < fl_b { pc = 0x4F5EC5; continue; }
                pc = 0x4F5EA6;
                continue;
            }
            0x4F5EA6 => {
                esi = esp.wrapping_add(0x11);
                ebp = (ebx & 0xFFFF);
                pc = 0x4F5EB0;
                continue;
            }
            0x4F5EB0 => {
                eax = self.m.r32(edi);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F5EB8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5412b0(&mut r) { self.gen_bt.push(0x4F5EB8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5E80, 0x4F5EB8);
                self.m.w8(esi, ((eax & 0xFF)) as u8);
                let addo = 3;
                edi = edi.wrapping_add(3);
                fl_a = edi; fl_b = addo;
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = ebp; fl_b = 1;
                ebp = ebp.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x4F5EB0; continue; }
                pc = 0x4F5EC5;
                continue;
            }
            0x4F5EC5 => {
                ecx = self.m.r32(0x7A0870);
                ebp = (self.m.r16(edi) as u32);
                eax = (ebx & 0xFFFF);
                ebx = (self.m.r16(edi.wrapping_add(2)) as u32);
                edx = eax.wrapping_add(ecx.wrapping_mul(1));
                eax = edx.wrapping_add(eax.wrapping_mul(2));
                let addo = 2;
                edi = edi.wrapping_add(2);
                fl_a = edi; fl_b = addo;
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(0x7A0870, (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F5EEA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x4F5EEA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5E80, 0x4F5EEA);
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F5EF6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x4F5EF6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5E80, 0x4F5EF6);
                edx = 0;
                fl_a = 0; fl_b = 0;
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = esi; fl_b = edx;
                if fl_a == fl_b { pc = 0x4F5F44; continue; }
                pc = 0x4F5EFF;
                continue;
            }
            0x4F5EFF => {
                ecx = (ebx & 0xFFFF);
                ebx = self.m.r32(esp.wrapping_add(0x114));
                fl_a = edi; fl_b = ebx;
                edi = edi.wrapping_sub(ebx);
                let addo = 5;
                edi = edi.wrapping_add(5);
                fl_a = edi; fl_b = addo;
                eax = (ebp & 0xFFFF);
                edi = edi & 0xFFFFFFFC;
                fl_a = edi; fl_b = 0;
                let addo = ebx;
                edi = edi.wrapping_add(ebx);
                fl_a = edi; fl_b = addo;
                self.m.w32(esi.wrapping_add(0xC), (8));
                self.m.w32(esi.wrapping_add(0x14), (eax));
                self.m.w32(esi.wrapping_add(0x18), (ecx));
                self.m.w32(esi.wrapping_add(0x10), (eax));
                self.m.w32(esi.wrapping_add(8), (edi));
                self.m.w32(esi.wrapping_add(0x1C), (edx));
                self.m.w32(esi.wrapping_add(0x20), (edx));
                self.m.w32(esi.wrapping_add(0x24), (eax));
                self.m.w32(esi.wrapping_add(0x28), (ecx));
                self.m.w32(esi.wrapping_add(4), (1));
                self.m.w32(esi, (0x664144));
                pc = 0x4F5F46;
                continue;
            }
            0x4F5F44 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4F5F46;
                continue;
            }
            0x4F5F46 => {
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = 8;
                if fl_a != fl_b { pc = 0x4F5F68; continue; }
                pc = 0x4F5F4C;
                continue;
            }
            0x4F5F4C => {
                eax = self.m.r32(esi.wrapping_add(0x10));
                ecx = self.m.r32(esi.wrapping_add(0x18));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = eax;
                fl_c = (((edx as i32) >> (2 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (2 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(8));
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F5F68);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b2beb(&mut r) { self.gen_bt.push(0x4F5F68); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5E80, 0x4F5F68);
                pc = 0x4F5F68;
                continue;
            }
            0x4F5F68 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x100;
                esp = esp.wrapping_add(0x100);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4f5f80 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f5f80(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F5F80, 0);
        let mut pc = 0x4F5F80u32;
        loop {
            match pc {
            0x4F5F80 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60A2B6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x430;
                esp = esp.wrapping_sub(0x430);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x444));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x44C));
                eax = self.m.r32(ebp);
                edx = self.m.r32(eax.wrapping_add(8));
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F5FB5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F5FB5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5F80, 0x4F5FB5);
                self.m.w32(esp.wrapping_add(0x28), (eax));
                eax = self.m.r32(ebp);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x34);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F5FCA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F5FCA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5F80, 0x4F5FCA);
                fl_a = self.m.r32(esp.wrapping_add(0x30)); fl_b = 0x1A474D49;
                if fl_a == fl_b { pc = 0x4F5FDB; continue; }
                pc = 0x4F5FD4;
                continue;
            }
            0x4F5FD4 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4F62DC;
                continue;
            }
            0x4F5FDB => {
                eax = self.m.r32(ebp);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x34);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F5FED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F5FED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5F80, 0x4F5FED);
                eax = self.m.r32(ebp);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x24);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F5FFE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F5FFE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5F80, 0x4F5FFE);
                eax = (self.m.r16(esp.wrapping_add(0x20)) as u32);
                fl_a = eax & 0xFFFF3FF6; fl_b = 0;
                if fl_a == 0 { pc = 0x4F6049; continue; }
                pc = 0x4F600A;
                continue;
            }
            0x4F600A => {
                esi = self.m.r32(ebp);
                edx = self.m.r32(esi.wrapping_add(8));
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F6014);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F6014); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5F80, 0x4F6014);
                fl_a = eax; fl_b = 2;
                eax = eax.wrapping_sub(2);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0xC));
                ecx = ebp;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F601F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F601F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5F80, 0x4F601F);
                pc = 0x4F6020;
                continue;
            }
            0x4F6020 => {
                edx = self.m.r32(ebp);
                edx = self.m.r32(edx.wrapping_add(0x14));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x1B);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F6031);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F6031); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5F80, 0x4F6031);
                fl_a = (((self.m.r8(esp.wrapping_add(0x17)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x4F6020; continue; }
                pc = 0x4F6038;
                continue;
            }
            0x4F6038 => {
                eax = self.m.r32(ebp);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x24);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F6049);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F6049); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5F80, 0x4F6049);
                pc = 0x4F6049;
                continue;
            }
            0x4F6049 => {
                fl_a = self.m.r32(esp.wrapping_add(0x20)) & 0x8000; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x4F60FE; continue; }
                pc = 0x4F6058;
                continue;
            }
            0x4F6058 => {
                eax = self.m.r32(ebp);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F6069);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F6069); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5F80, 0x4F6069);
                eax = (self.m.r16(esp.wrapping_add(0x14)) as u32);
                edx = self.m.r32(ebp);
                edx = self.m.r32(edx.wrapping_add(0x14));
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x144);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                self.m.w8(esp.wrapping_add(0x44), (0) as u8);
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F6089);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F6089); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5F80, 0x4F6089);
                edi = (edi & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0x14)) as u32)) & 0xFFFF);
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((edi & 0xFFFF) & (edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a == 0 { pc = 0x4F60CD; continue; }
                pc = 0x4F6095;
                continue;
            }
            0x4F6095 => {
                pc = 0x4F60A0;
                continue;
            }
            0x4F60A0 => {
                edi = (esi & 0xFFFF);
                eax = esp.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x140);
                eax = self.m.r32(eax.wrapping_add(edi.wrapping_mul(2)));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F60B5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5412b0(&mut r) { self.gen_bt.push(0x4F60B5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5F80, 0x4F60B5);
                self.m.w8(esp.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x3D), ((eax & 0xFF)) as u8);
                edi = (edi & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0x14)) as u32)) & 0xFFFF);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = (((edi & 0xFFFF)) & 0xFFFF);
                if fl_a < fl_b { pc = 0x4F60A0; continue; }
                pc = 0x4F60C6;
                continue;
            }
            0x4F60C6 => {
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = ((0xFF) & 0xFFFF);
                if fl_a >= fl_b { pc = 0x4F60EA; continue; }
                pc = 0x4F60CD;
                continue;
            }
            0x4F60CD => {
                ecx = 0xFF;
                fl_a = ecx; fl_b = esi;
                ecx = ecx.wrapping_sub(esi);
                edx = (ecx & 0xFFFF);
                eax = (esi & 0xFFFF);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x41);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F60E7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x4F60E7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5F80, 0x4F60E7);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x4F60EA;
                continue;
            }
            0x4F60EA => {
                ecx = self.m.r32(0x7A0870);
                eax = (edi & 0xFFFF);
                edx = eax.wrapping_add(ecx.wrapping_mul(1));
                eax = edx.wrapping_add(eax.wrapping_mul(2));
                self.m.w32(0x7A0870, (eax));
                pc = 0x4F60FE;
                continue;
            }
            0x4F60FE => {
                edx = self.m.r32(ebp);
                edx = self.m.r32(edx.wrapping_add(0x14));
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F610F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F610F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5F80, 0x4F610F);
                eax = self.m.r32(ebp);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x14);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F6120);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F6120); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5F80, 0x4F6120);
                eax = (self.m.r8(esp.wrapping_add(0x24)) as u32);
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x4F6188; continue; }
                pc = 0x4F612A;
                continue;
            }
            0x4F612A => {
                fl_a = eax; fl_b = 7;
                eax = eax.wrapping_sub(7);
                if fl_a == fl_b { pc = 0x4F6136; continue; }
                pc = 0x4F612F;
                continue;
            }
            0x4F612F => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4F62DA;
                continue;
            }
            0x4F6136 => {
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F613D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x4F613D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5F80, 0x4F613D);
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F6149);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x4F6149); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5F80, 0x4F6149);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x2C), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x448), (1));
                if fl_a == 0 { pc = 0x4F6180; continue; }
                pc = 0x4F615F;
                continue;
            }
            0x4F615F => {
                eax = (self.m.r16(esp.wrapping_add(0x1C)) as u32);
                edi = (self.m.r16(esp.wrapping_add(0x10)) as u32);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 8;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F6174);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x4F6174); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5F80, 0x4F6174);
                self.m.w32(esi, (0x664144));
                self.m.w32(esp.wrapping_add(0x20), (esi));
                pc = 0x4F61D4;
                continue;
            }
            0x4F6180 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x20), (esi));
                pc = 0x4F61D4;
                continue;
            }
            0x4F6188 => {
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F618F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x4F618F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5F80, 0x4F618F);
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F619B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x4F619B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5F80, 0x4F619B);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x2C), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x448), (0));
                if fl_a == 0 { pc = 0x4F61CE; continue; }
                pc = 0x4F61B1;
                continue;
            }
            0x4F61B1 => {
                eax = (self.m.r16(esp.wrapping_add(0x1C)) as u32);
                edi = (self.m.r16(esp.wrapping_add(0x10)) as u32);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F61C6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x4F61C6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5F80, 0x4F61C6);
                self.m.w32(esi, (0x664118));
                pc = 0x4F61D0;
                continue;
            }
            0x4F61CE => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4F61D0;
                continue;
            }
            0x4F61D0 => {
                self.m.w32(esp.wrapping_add(0x20), (esi));
                pc = 0x4F61D4;
                continue;
            }
            0x4F61D4 => {
                fl_a = (((self.m.r8(esp.wrapping_add(0x458)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                self.m.w32(esp.wrapping_add(0x448), (0xFFFFFFFF));
                eax = self.m.r32(esi.wrapping_add(0x10));
                ebx = self.m.r32(esi.wrapping_add(0xC));
                edi = self.m.r32(esi.wrapping_add(8));
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                if fl_a == fl_b { pc = 0x4F6223; continue; }
                pc = 0x4F61F6;
                continue;
            }
            0x4F61F6 => {
                edx = self.m.r32(ebp);
                eax = self.m.r32(edx.wrapping_add(8));
                ecx = ebp;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F6200);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F6200); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5F80, 0x4F6200);
                fl_a = (((eax & 0xFF) & 3) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x4F6223; continue; }
                pc = 0x4F6204;
                continue;
            }
            0x4F6204 => {
                edx = self.m.r32(ebp);
                edx = self.m.r32(edx.wrapping_add(0x14));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x2F);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F6215);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F6215); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5F80, 0x4F6215);
                eax = self.m.r32(ebp);
                edx = self.m.r32(eax.wrapping_add(8));
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F621F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F621F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5F80, 0x4F621F);
                fl_a = (((eax & 0xFF) & 3) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x4F6204; continue; }
                pc = 0x4F6223;
                continue;
            }
            0x4F6223 => {
                fl_a = self.m.r32(esp.wrapping_add(0x24)) & 0x4000; fl_b = 0;
                if fl_a == 0 { pc = 0x4F6265; continue; }
                pc = 0x4F622D;
                continue;
            }
            0x4F622D => {
                eax = self.m.r32(ebp);
                edx = self.m.r32(eax.wrapping_add(8));
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F6237);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F6237); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5F80, 0x4F6237);
                ecx = self.m.r32(esp.wrapping_add(0x34));
                edx = self.m.r32(esp.wrapping_add(0x30));
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = self.m.r32(ebp);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6B39C8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F6253);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F6253); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5F80, 0x4F6253);
                eax = esp.wrapping_add(0x3C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6B39C8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F6263);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b29e0(&mut r) { self.gen_bt.push(0x4F6263); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5F80, 0x4F6263);
                pc = 0x4F62D8;
                continue;
            }
            0x4F6265 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r16(esp.wrapping_add(0x10)) as u32)) & 0xFFFF); fl_b = (((esi & 0xFFFF)) & 0xFFFF);
                if fl_a <= fl_b { pc = 0x4F62A4; continue; }
                pc = 0x4F626E;
                continue;
            }
            0x4F626E => {
                pc = 0x4F6270;
                continue;
            }
            0x4F6270 => {
                eax = (self.m.r16(esp.wrapping_add(0x1C)) as u32);
                eax = eax.wrapping_mul(ebx);
                let addo = 7;
                eax = eax.wrapping_add(7);
                fl_a = eax; fl_b = addo;
                ecx = (esi & 0xFFFF);
                ecx = ecx.wrapping_mul(self.m.r32(esp.wrapping_add(0x2C)));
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
                eax = self.m.r32(ebp);
                edx = self.m.r32(eax.wrapping_add(0x14));
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F629A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F629A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5F80, 0x4F629A);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = (((self.m.r16(esp.wrapping_add(0x10)) as u32)) & 0xFFFF);
                if fl_a < fl_b { pc = 0x4F6270; continue; }
                pc = 0x4F62A4;
                continue;
            }
            0x4F62A4 => {
                fl_a = self.m.r32(esp.wrapping_add(0x24)) & 0x8000; fl_b = 0;
                if fl_a == 0 { pc = 0x4F62D4; continue; }
                pc = 0x4F62AE;
                continue;
            }
            0x4F62AE => {
                eax = self.m.r32(esp.wrapping_add(0x20));
                fl_a = self.m.r32(eax.wrapping_add(0xC)); fl_b = 8;
                if fl_a != fl_b { pc = 0x4F62D4; continue; }
                pc = 0x4F62B8;
                continue;
            }
            0x4F62B8 => {
                edx = self.m.r32(eax.wrapping_add(0x18));
                ecx = self.m.r32(eax.wrapping_add(0x10));
                eax = self.m.r32(eax.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx;
                fl_c = (((edx as i32) >> (2 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (2 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x44);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F62D4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b2beb(&mut r) { self.gen_bt.push(0x4F62D4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F5F80, 0x4F62D4);
                pc = 0x4F62D4;
                continue;
            }
            0x4F62D4 => {
                esi = self.m.r32(esp.wrapping_add(0x20));
                pc = 0x4F62D8;
                continue;
            }
            0x4F62D8 => {
                eax = esi;
                pc = 0x4F62DA;
                continue;
            }
            0x4F62DA => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x4F62DC;
                continue;
            }
            0x4F62DC => {
                ecx = self.m.r32(esp.wrapping_add(0x438));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x43C;
                esp = esp.wrapping_add(0x43C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4f6300 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f6300(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F6300, 0);
        let mut pc = 0x4F6300u32;
        loop {
            match pc {
            0x4F6300 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F6311);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_566520(&mut r) { self.gen_bt.push(0x4F6311); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F6300, 0x4F6311);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4F6326; continue; }
                pc = 0x4F6315;
                continue;
            }
            0x4F6315 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(eax.wrapping_add(4));
                edx = self.m.r32(edx.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F6322);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F6322); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F6300, 0x4F6322);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x4F6355; continue; }
                pc = 0x4F6326;
                continue;
            }
            0x4F6326 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F632C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5666d0(&mut r) { self.gen_bt.push(0x4F632C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F6300, 0x4F632C);
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x4F6338; continue; }
                pc = 0x4F6332;
                continue;
            }
            0x4F6332 => {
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
            0x4F6338 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F6341);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f5f80(&mut r) { self.gen_bt.push(0x4F6341); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F6300, 0x4F6341);
                edi = eax;
                eax = self.m.r32(esi);
                edx = self.m.r32(eax);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F634D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F634D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F6300, 0x4F634D);
                eax = edi;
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
            0x4F6355 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F635D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f5e80(&mut r) { self.gen_bt.push(0x4F635D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F6300, 0x4F635D);
                edi = eax;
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

    /// WA 0x4f6370 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f6370(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F6370, 0);
        let mut pc = 0x4F6370u32;
        loop {
            match pc {
            0x4F6370 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0xC));
                eax = ebp;
                eax = eax.wrapping_mul(ecx);
                let addo = 7;
                eax = eax.wrapping_add(7);
                fl_a = eax; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x10), (eax));
                eax = eax.wrapping_mul(edi);
                self.m.w32(esp.wrapping_add(0xC), (eax));
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                let addo = 0x20;
                eax = eax.wrapping_add(0x20);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi, (0x6640EC));
                self.m.w32(esi.wrapping_add(0xC), (ecx));
                self.m.w32(esi.wrapping_add(0x14), (ebp));
                self.m.w32(esi.wrapping_add(0x18), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F63B5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x4F63B5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F6370, 0x4F63B5);
                ebx = eax;
                eax = self.m.r32(esp.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F63C4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x4F63C4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F6370, 0x4F63C4);
                ecx = self.m.r32(esi.wrapping_add(0x10));
                ecx = ecx.wrapping_mul(edi);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(8), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F63D6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x4F63D6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F6370, 0x4F63D6);
                eax = 0;
                fl_a = 0; fl_b = 0;
                let addo = 0x1C;
                esp = esp.wrapping_add(0x1C);
                fl_a = esp; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x24), (ebp));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(4), (eax));
                self.m.w32(esi.wrapping_add(0x1C), (eax));
                self.m.w32(esi.wrapping_add(0x20), (eax));
                self.m.w32(esi.wrapping_add(0x28), (edi));
                eax = esi;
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

    /// WA 0x4f6400 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f6400(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F6400, 0);
        let mut pc = 0x4F6400u32;
        loop {
            match pc {
            0x4F6400 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ecx.wrapping_add(0x18));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(4), (eax));
                if (fl_a as i32) <= 0 { pc = 0x4F6466; continue; }
                pc = 0x4F6411;
                continue;
            }
            0x4F6411 => {
                eax = self.m.r32(ecx.wrapping_add(0x14));
                eax = eax.wrapping_mul(self.m.r32(ecx.wrapping_add(0xC)));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = self.m.r32(ecx.wrapping_add(0x10));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ecx.wrapping_add(8));
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (edx));
                ebx = esi;
                pc = 0x4F6430;
                continue;
            }
            0x4F6430 => {
                edx = eax;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx & edx; fl_b = 0;
                esi = edi;
                if (fl_a as i32) <= 0 { pc = 0x4F6452; continue; }
                pc = 0x4F643A;
                continue;
            }
            0x4F643A => {
                pc = 0x4F6440;
                continue;
            }
            0x4F6440 => {
                ebp = (self.m.r8(esi) as u32);
                ecx = ecx.rotate_left(3 & 31);
                fl_a = ecx; fl_b = 0;
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                let addo = ebp;
                ecx = ecx.wrapping_add(ebp);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x4F6440; continue; }
                pc = 0x4F6452;
                continue;
            }
            0x4F6452 => {
                let addo = ecx;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_add(ecx)); self.m.w32(esp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = addo;
                let addo = self.m.r32(esp.wrapping_add(0x14));
                edi = edi.wrapping_add(self.m.r32(esp.wrapping_add(0x14)));
                fl_a = edi; fl_b = addo;
                fl_a = ebx; fl_b = 1;
                ebx = ebx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x4F6430; continue; }
                pc = 0x4F645F;
                continue;
            }
            0x4F645F => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x4F6466;
                continue;
            }
            0x4F6466 => {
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

    /// WA 0x4f6470 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f6470(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F6470, 0);
        let mut pc = 0x4F6470u32;
        loop {
            match pc {
            0x4F6470 => {
                eax = self.m.r32(esp.wrapping_add(4));
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4F647F; continue; }
                pc = 0x4F647A;
                continue;
            }
            0x4F647A => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F647F => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0xC));
                self.m.w32(eax.wrapping_add(8), (edi));
                edi = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(eax.wrapping_add(0x10), (edi));
                self.m.w32(eax.wrapping_add(0x14), (edx));
                self.m.w32(eax.wrapping_add(0x18), (ecx));
                self.m.w32(eax.wrapping_add(0x1C), (0));
                self.m.w32(eax.wrapping_add(0x20), (0));
                self.m.w32(eax.wrapping_add(0x24), (edx));
                self.m.w32(eax.wrapping_add(0x28), (ecx));
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4f64c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f64c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F64C0, 0);
        let mut pc = 0x4F64C0u32;
        loop {
            match pc {
            0x4F64C0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x10));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0xC)); fl_b = 8;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x1C));
                if fl_a != fl_b { pc = 0x4F6587; continue; }
                pc = 0x4F64DA;
                continue;
            }
            0x4F64DA => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x4F6587; continue; }
                pc = 0x4F64E2;
                continue;
            }
            0x4F64E2 => {
                fl_a = esi & esi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x4F6587; continue; }
                pc = 0x4F64EA;
                continue;
            }
            0x4F64EA => {
                fl_a = self.m.r32(ecx.wrapping_add(0x24)); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4F6587; continue; }
                pc = 0x4F64F3;
                continue;
            }
            0x4F64F3 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x28)); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4F6587; continue; }
                pc = 0x4F64FC;
                continue;
            }
            0x4F64FC => {
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0x1C));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4F6587; continue; }
                pc = 0x4F6505;
                continue;
            }
            0x4F6505 => {
                fl_a = esi; fl_b = self.m.r32(ecx.wrapping_add(0x20));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4F6587; continue; }
                pc = 0x4F650A;
                continue;
            }
            0x4F650A => {
                edx = self.m.r32(ecx.wrapping_add(0x1C));
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x4F6513; continue; }
                pc = 0x4F6511;
                continue;
            }
            0x4F6511 => {
                ebp = edx;
                pc = 0x4F6513;
                continue;
            }
            0x4F6513 => {
                edx = self.m.r32(ecx.wrapping_add(0x20));
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x4F651C; continue; }
                pc = 0x4F651A;
                continue;
            }
            0x4F651A => {
                ebx = edx;
                pc = 0x4F651C;
                continue;
            }
            0x4F651C => {
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4F6525; continue; }
                pc = 0x4F6523;
                continue;
            }
            0x4F6523 => {
                eax = edx;
                pc = 0x4F6525;
                continue;
            }
            0x4F6525 => {
                edx = self.m.r32(ecx.wrapping_add(0x28));
                fl_a = esi; fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4F652E; continue; }
                pc = 0x4F652C;
                continue;
            }
            0x4F652C => {
                esi = edx;
                pc = 0x4F652E;
                continue;
            }
            0x4F652E => {
                edx = eax;
                fl_a = edx; fl_b = ebp;
                edx = edx.wrapping_sub(ebp);
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x4F654E; continue; }
                pc = 0x4F6536;
                continue;
            }
            0x4F6536 => {
                edx = self.m.r32(ecx);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F6542);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F6542); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F64C0, 0x4F6542);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F654E => {
                fl_a = edi; fl_b = 0x10000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F657B; continue; }
                pc = 0x4F6556;
                continue;
            }
            0x4F6556 => {
                eax = self.m.r32(ecx.wrapping_add(0x10));
                fl_c = ((edi as u64) >> (32 - 16)) as u32 & 1;
                edi = edi.wrapping_shl(0x10 & 31);
                fl_a = edi; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esi; fl_b = ebx;
                esi = esi.wrapping_sub(ebx);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = eax.wrapping_mul(ebx);
                let addo = self.m.r32(ecx.wrapping_add(8));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(8)));
                fl_a = eax; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F657B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3466(&mut r) { self.gen_bt.push(0x4F657B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F64C0, 0x4F657B);
                pc = 0x4F657B;
                continue;
            }
            0x4F657B => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F6587 => {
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
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4f6590 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f6590(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F6590, 0);
        let mut pc = 0x4F6590u32;
        loop {
            match pc {
            0x4F6590 => {
                fl_a = self.m.r32(eax.wrapping_add(0xC)); fl_b = 8;
                if fl_a == fl_b { pc = 0x4F659B; continue; }
                pc = 0x4F6596;
                continue;
            }
            0x4F6596 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F659B => {
                edx = self.m.r32(eax.wrapping_add(0x18));
                ecx = self.m.r32(eax.wrapping_add(0x10));
                eax = self.m.r32(eax.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx;
                fl_c = (((edx as i32) >> (2 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (2 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0xC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F65B7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b2beb(&mut r) { self.gen_bt.push(0x4F65B7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F6590, 0x4F65B7);
                eax = 1;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4f65c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f65c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F65C0, 0);
        let mut pc = 0x4F65C0u32;
        loop {
            match pc {
            0x4F65C0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edi.wrapping_add(0x18)); fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4F65ED; continue; }
                pc = 0x4F65C8;
                continue;
            }
            0x4F65C8 => {
                ecx = self.m.r32(edi.wrapping_add(0x10));
                eax = ecx;
                ecx = ecx.wrapping_mul(esi);
                let addo = self.m.r32(edi.wrapping_add(8));
                ecx = ecx.wrapping_add(self.m.r32(edi.wrapping_add(8)));
                fl_a = ecx; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F65E5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b2a4a(&mut r) { self.gen_bt.push(0x4F65E5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F65C0, 0x4F65E5);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = self.m.r32(edi.wrapping_add(0x18));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F65C8; continue; }
                pc = 0x4F65ED;
                continue;
            }
            0x4F65ED => {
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

    /// WA 0x4f65f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f65f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F65F0, 0);
        let mut pc = 0x4F65F0u32;
        loop {
            match pc {
            0x4F65F0 => {
                fl_a = esp; fl_b = 0x20;
                esp = esp.wrapping_sub(0x20);
                { let v = (self.m.r32(esp.wrapping_add(0x2C)) as i32 as f64); self.fpu.push(v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x30)); fl_b = ebx;
                { let v = self.fpu[self.fpu.len() - 1 - 0] + ({ let a = 0x6796C8; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x14), (ebx));
                { let v = self.fpu[self.fpu.len() - 1 - 0] * self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 0] = v; }
                { let v = self.fpu[self.fpu.len() - 1 - 0] - ({ let a = 0x6796C0; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp.wrapping_add(0x20); self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.push(0.0);
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp.wrapping_add(0x18); self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4F66CD; continue; }
                pc = 0x4F6621;
                continue;
            }
            0x4F6621 => {
                eax = self.m.r32(esp.wrapping_add(0x30));
                self.m.w32(esp.wrapping_add(8), (eax));
                pc = 0x4F6629;
                continue;
            }
            0x4F6629 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F662E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_606210(&mut r) { self.gen_bt.push(0x4F662E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F65F0, 0x4F662E);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F6633);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db560(&mut r) { self.gen_bt.push(0x4F6633); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F65F0, 0x4F6633);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x4F66A1; continue; }
                pc = 0x4F6637;
                continue;
            }
            0x4F6637 => {
                ecx = self.m.r32(esp.wrapping_add(0x30));
                let addo = ecx;
                ebx = ebx.wrapping_add(ecx);
                fl_a = ebx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                ebx = self.m.r32(esp.wrapping_add(0x2C));
                ebp = ebx;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                pc = 0x4F6650;
                continue;
            }
            0x4F6650 => {
                eax = self.m.r32(esp.wrapping_add(8));
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F6660);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F6660); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F65F0, 0x4F6660);
                ecx = self.m.r32(esp.wrapping_add(8));
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F6670);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F6670); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F65F0, 0x4F6670);
                ecx = self.m.r32(esp.wrapping_add(0xC));
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F6680);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F6680); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F65F0, 0x4F6680);
                ecx = self.m.r32(esp.wrapping_add(0xC));
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F6690);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F6690); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F65F0, 0x4F6690);
                fl_a = ebx; fl_b = 1;
                ebx = ebx.wrapping_sub(1);
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x10), v); }
                if fl_a != fl_b { pc = 0x4F6650; continue; }
                pc = 0x4F669D;
                continue;
            }
            0x4F669D => {
                ebx = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x4F66A1;
                continue;
            }
            0x4F66A1 => {
                { let v = ({ let a = esp.wrapping_add(0x18); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                fl_a = self.m.r32(esp.wrapping_add(8)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(8)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(8), v); }
                { let v = self.fpu[self.fpu.len() - 1 - 0] + ({ let a = 0x6796B0; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x34));
                self.m.w32(esp.wrapping_add(0x14), (ebx));
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp.wrapping_add(0x18); self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                { let v = ({ let a = esp.wrapping_add(0x20); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }) - self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1] = v; }
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp.wrapping_add(0x20); self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F6629; continue; }
                pc = 0x4F66CD;
                continue;
            }
            0x4F66CD => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let v = self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 0] = v; }
                self.fpu.pop();
                eax = 1;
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

    /// WA 0x4f66e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f66e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F66E0, 0);
        let mut pc = 0x4F66E0u32;
        loop {
            match pc {
            0x4F66E0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x10));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x10));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x14));
                esi = eax;
                fl_a = edi; fl_b = esi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F674B; continue; }
                pc = 0x4F66F6;
                continue;
            }
            0x4F66F6 => {
                fl_a = ebp; fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F674B; continue; }
                pc = 0x4F66FA;
                continue;
            }
            0x4F66FA => {
                fl_a = edi; fl_b = self.m.r32(ecx.wrapping_add(0x24));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F674B; continue; }
                pc = 0x4F66FF;
                continue;
            }
            0x4F66FF => {
                fl_a = ebp; fl_b = self.m.r32(ecx.wrapping_add(0x28));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F674B; continue; }
                pc = 0x4F6704;
                continue;
            }
            0x4F6704 => {
                eax = self.m.r32(ecx.wrapping_add(0x1C));
                fl_a = esi; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4F674B; continue; }
                pc = 0x4F670B;
                continue;
            }
            0x4F670B => {
                edx = self.m.r32(ecx.wrapping_add(0x20));
                fl_a = ebx; fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4F674B; continue; }
                pc = 0x4F6712;
                continue;
            }
            0x4F6712 => {
                fl_a = edi; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F6718; continue; }
                pc = 0x4F6716;
                continue;
            }
            0x4F6716 => {
                edi = eax;
                pc = 0x4F6718;
                continue;
            }
            0x4F6718 => {
                fl_a = ebp; fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F671E; continue; }
                pc = 0x4F671C;
                continue;
            }
            0x4F671C => {
                ebp = edx;
                pc = 0x4F671E;
                continue;
            }
            0x4F671E => {
                eax = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = esi; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4F6727; continue; }
                pc = 0x4F6725;
                continue;
            }
            0x4F6725 => {
                esi = eax;
                pc = 0x4F6727;
                continue;
            }
            0x4F6727 => {
                eax = self.m.r32(ecx.wrapping_add(0x28));
                fl_a = ebx; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4F6730; continue; }
                pc = 0x4F672E;
                continue;
            }
            0x4F672E => {
                ebx = eax;
                pc = 0x4F6730;
                continue;
            }
            0x4F6730 => {
                edx = self.m.r32(esp.wrapping_add(0x20));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F673F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F673F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F66E0, 0x4F673F);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F674B => {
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
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4f6760 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f6760(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F6760, 0);
        let mut pc = 0x4F6760u32;
        loop {
            match pc {
            0x4F6760 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0xC));
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F67A2; continue; }
                pc = 0x4F676E;
                continue;
            }
            0x4F676E => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x18));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x4F6774;
                continue;
            }
            0x4F6774 => {
                esi = self.m.r32(esp.wrapping_add(0x14));
                fl_a = esi; fl_b = ebp;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F6797; continue; }
                pc = 0x4F677C;
                continue;
            }
            0x4F677C => {
                pc = 0x4F6780;
                continue;
            }
            0x4F6780 => {
                ecx = self.m.r32(esp.wrapping_add(0x24));
                eax = self.m.r32(edi);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F6790);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F6790); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F6760, 0x4F6790);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = ebp;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F6780; continue; }
                pc = 0x4F6797;
                continue;
            }
            0x4F6797 => {
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x20));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F6774; continue; }
                pc = 0x4F67A0;
                continue;
            }
            0x4F67A0 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x4F67A2;
                continue;
            }
            0x4F67A2 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4f67b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f67b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F67B0, 0);
        let mut pc = 0x4F67B0u32;
        loop {
            match pc {
            0x4F67B0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0xC));
                fl_a = esi; fl_b = ebx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F67DE; continue; }
                pc = 0x4F67C1;
                continue;
            }
            0x4F67C1 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x20));
                pc = 0x4F67C6;
                continue;
            }
            0x4F67C6 => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                eax = self.m.r32(edi);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F67D6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F67D6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F67B0, 0x4F67D6);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F67C6; continue; }
                pc = 0x4F67DD;
                continue;
            }
            0x4F67DD => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x4F67DE;
                continue;
            }
            0x4F67DE => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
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

    /// WA 0x4f67f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f67f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F67F0, 0);
        let mut pc = 0x4F67F0u32;
        loop {
            match pc {
            0x4F67F0 => {
                fl_a = edx; fl_b = eax;
                ecx = self.m.r32(esp.wrapping_add(4));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0xC));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F684C; continue; }
                pc = 0x4F67FD;
                continue;
            }
            0x4F67FD => {
                fl_a = ebx; fl_b = self.m.r32(ecx.wrapping_add(0x20));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F684C; continue; }
                pc = 0x4F6802;
                continue;
            }
            0x4F6802 => {
                fl_a = ebx; fl_b = self.m.r32(ecx.wrapping_add(0x28));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F684C; continue; }
                pc = 0x4F6807;
                continue;
            }
            0x4F6807 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = edx; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F6816; continue; }
                pc = 0x4F680F;
                continue;
            }
            0x4F680F => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F6816 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ecx.wrapping_add(0x1C));
                fl_a = eax; fl_b = esi;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x4F6826; continue; }
                pc = 0x4F681E;
                continue;
            }
            0x4F681E => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F6826 => {
                fl_a = edx; fl_b = esi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F682C; continue; }
                pc = 0x4F682A;
                continue;
            }
            0x4F682A => {
                edx = esi;
                pc = 0x4F682C;
                continue;
            }
            0x4F682C => {
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4F6832; continue; }
                pc = 0x4F6830;
                continue;
            }
            0x4F6830 => {
                eax = edi;
                pc = 0x4F6832;
                continue;
            }
            0x4F6832 => {
                edi = self.m.r32(esp.wrapping_add(0x18));
                esi = self.m.r32(ecx);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(4));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F6841);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F6841); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F67F0, 0x4F6841);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F684C => {
                eax = 0;
                fl_a = 0; fl_b = 0;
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

    /// WA 0x4f6860 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f6860(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F6860, 0);
        let mut pc = 0x4F6860u32;
        loop {
            match pc {
            0x4F6860 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x10));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x10));
                fl_a = esi; fl_b = ebx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F688E; continue; }
                pc = 0x4F6871;
                continue;
            }
            0x4F6871 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x20));
                pc = 0x4F6876;
                continue;
            }
            0x4F6876 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                eax = self.m.r32(edi);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F6886);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F6886); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F6860, 0x4F6886);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F6876; continue; }
                pc = 0x4F688D;
                continue;
            }
            0x4F688D => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x4F688E;
                continue;
            }
            0x4F688E => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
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

    /// WA 0x4f68a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f68a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F68A0, 0);
        let mut pc = 0x4F68A0u32;
        loop {
            match pc {
            0x4F68A0 => {
                fl_a = edx; fl_b = eax;
                ecx = self.m.r32(esp.wrapping_add(4));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0xC));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F68FC; continue; }
                pc = 0x4F68AD;
                continue;
            }
            0x4F68AD => {
                fl_a = ebx; fl_b = self.m.r32(ecx.wrapping_add(0x1C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F68FC; continue; }
                pc = 0x4F68B2;
                continue;
            }
            0x4F68B2 => {
                fl_a = ebx; fl_b = self.m.r32(ecx.wrapping_add(0x24));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F68FC; continue; }
                pc = 0x4F68B7;
                continue;
            }
            0x4F68B7 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ecx.wrapping_add(0x28));
                fl_a = edx; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F68C6; continue; }
                pc = 0x4F68BF;
                continue;
            }
            0x4F68BF => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F68C6 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ecx.wrapping_add(0x20));
                fl_a = eax; fl_b = esi;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x4F68D6; continue; }
                pc = 0x4F68CE;
                continue;
            }
            0x4F68CE => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F68D6 => {
                fl_a = edx; fl_b = esi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F68DC; continue; }
                pc = 0x4F68DA;
                continue;
            }
            0x4F68DA => {
                edx = esi;
                pc = 0x4F68DC;
                continue;
            }
            0x4F68DC => {
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4F68E2; continue; }
                pc = 0x4F68E0;
                continue;
            }
            0x4F68E0 => {
                eax = edi;
                pc = 0x4F68E2;
                continue;
            }
            0x4F68E2 => {
                edi = self.m.r32(esp.wrapping_add(0x18));
                esi = self.m.r32(ecx);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F68F1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F68F1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F68A0, 0x4F68F1);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F68FC => {
                eax = 0;
                fl_a = 0; fl_b = 0;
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

    /// WA 0x4f6910 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f6910(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F6910, 0);
        let mut pc = 0x4F6910u32;
        loop {
            match pc {
            0x4F6910 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                eax = self.m.r32(ebp.wrapping_add(0x18));
                fl_a = esp; fl_b = 0x38;
                esp = esp.wrapping_sub(0x38);
                fl_a = ecx & ecx; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x4F70A9; continue; }
                pc = 0x4F6929;
                continue;
            }
            0x4F6929 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x14)); fl_b = 0;
                if fl_a == fl_b { pc = 0x4F70A9; continue; }
                pc = 0x4F6933;
                continue;
            }
            0x4F6933 => {
                edx = self.m.r32(eax.wrapping_add(8));
                edi = self.m.r32(eax.wrapping_add(0x10));
                eax = self.m.r32(esi.wrapping_add(0x20));
                ebx = self.m.r32(esi.wrapping_add(0x1C));
                self.m.w32(esp.wrapping_add(8), (edx));
                edx = self.m.r32(esi.wrapping_add(0x28));
                self.m.w32(esp.wrapping_add(0x2C), (edx));
                edx = self.m.r32(ebp.wrapping_add(8));
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                self.m.w32(esp.wrapping_add(0x38), (edx));
                edx = self.m.r32(ebp.wrapping_add(0x14));
                self.m.w32(esp.wrapping_add(0x24), (eax));
                eax = self.m.r32(esi.wrapping_add(0x24));
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = eax;
                self.m.w32(esp.wrapping_add(0x3C), (edx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F70A9; continue; }
                pc = 0x4F696F;
                continue;
            }
            0x4F696F => {
                fl_a = self.m.r32(esp.wrapping_add(0x38)); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4F70A9; continue; }
                pc = 0x4F6979;
                continue;
            }
            0x4F6979 => {
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x2C));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F70A9; continue; }
                pc = 0x4F6983;
                continue;
            }
            0x4F6983 => {
                edx = self.m.r32(esp.wrapping_add(0x24));
                fl_a = self.m.r32(esp.wrapping_add(0x3C)); fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4F70A9; continue; }
                pc = 0x4F6991;
                continue;
            }
            0x4F6991 => {
                ecx = self.m.r32(ebp.wrapping_add(8));
                fl_a = ecx; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4F699A; continue; }
                pc = 0x4F6998;
                continue;
            }
            0x4F6998 => {
                ebx = ecx;
                pc = 0x4F699A;
                continue;
            }
            0x4F699A => {
                ecx = self.m.r32(esp.wrapping_add(0x38));
                fl_a = ecx; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F69A4; continue; }
                pc = 0x4F69A2;
                continue;
            }
            0x4F69A2 => {
                eax = ecx;
                pc = 0x4F69A4;
                continue;
            }
            0x4F69A4 => {
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = ecx; fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4F69AF; continue; }
                pc = 0x4F69AB;
                continue;
            }
            0x4F69AB => {
                self.m.w32(esp.wrapping_add(0x24), (ecx));
                pc = 0x4F69AF;
                continue;
            }
            0x4F69AF => {
                ecx = self.m.r32(esp.wrapping_add(0x3C));
                edx = self.m.r32(esp.wrapping_add(0x2C));
                fl_a = ecx; fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F69C1; continue; }
                pc = 0x4F69BB;
                continue;
            }
            0x4F69BB => {
                edx = ecx;
                self.m.w32(esp.wrapping_add(0x2C), (edx));
                pc = 0x4F69C1;
                continue;
            }
            0x4F69C1 => {
                fl_a = ebx; fl_b = eax;
                if fl_a == fl_b { pc = 0x4F70A9; continue; }
                pc = 0x4F69C9;
                continue;
            }
            0x4F69C9 => {
                fl_a = self.m.r32(esp.wrapping_add(0x24)); fl_b = edx;
                if fl_a == fl_b { pc = 0x4F70A9; continue; }
                pc = 0x4F69D3;
                continue;
            }
            0x4F69D3 => {
                ecx = self.m.r32(ebp.wrapping_add(0x28));
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                let addo = 0xFFFFFFFF;
                ecx = ecx.wrapping_add(0xFFFFFFFF);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 0xE;
                if fl_a > fl_b { pc = 0x4F6A8B; continue; }
                pc = 0x4F69E9;
                continue;
            }
            0x4F69E9 => {
                ecx = (self.m.r8(ecx.wrapping_add(0x4F70D4)) as u32);
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x4F70B4));
                continue;
            }
            0x4F69F7 => {
                ecx = self.m.r32(ebp.wrapping_add(8));
                edx = self.m.r32(esp.wrapping_add(0x24));
                fl_a = edx; fl_b = self.m.r32(ebp.wrapping_add(0xC));
                edx = edx.wrapping_sub(self.m.r32(ebp.wrapping_add(0xC)));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                let addo = self.m.r32(ebp.wrapping_add(0x10));
                ecx = ecx.wrapping_add(self.m.r32(ebp.wrapping_add(0x10)));
                fl_a = ecx; fl_b = addo;
                let addo = ecx;
                { let v = (self.m.r32(ebp.wrapping_add(0x1C)).wrapping_add(ecx)); self.m.w32(ebp.wrapping_add(0x1C), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0x1C)); fl_b = addo;
                let addo = edx;
                { let v = (self.m.r32(ebp.wrapping_add(0x20)).wrapping_add(edx)); self.m.w32(ebp.wrapping_add(0x20), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0x20)); fl_b = addo;
                pc = 0x4F6A9D;
                continue;
            }
            0x4F6A11 => {
                ecx = ebx;
                fl_a = ecx; fl_b = self.m.r32(ebp.wrapping_add(8));
                ecx = ecx.wrapping_sub(self.m.r32(ebp.wrapping_add(8)));
                let addo = ecx;
                { let v = (self.m.r32(ebp.wrapping_add(0x1C)).wrapping_add(ecx)); self.m.w32(ebp.wrapping_add(0x1C), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0x1C)); fl_b = addo;
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x2C));
                ecx = ecx.wrapping_sub(self.m.r32(esp.wrapping_add(0x2C)));
                let addo = self.m.r32(ebp.wrapping_add(0x14));
                ecx = ecx.wrapping_add(self.m.r32(ebp.wrapping_add(0x14)));
                fl_a = ecx; fl_b = addo;
                pc = 0x4F6A9A;
                continue;
            }
            0x4F6A25 => {
                ecx = self.m.r32(ebp.wrapping_add(8));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                let addo = self.m.r32(ebp.wrapping_add(0x10));
                ecx = ecx.wrapping_add(self.m.r32(ebp.wrapping_add(0x10)));
                fl_a = ecx; fl_b = addo;
                let addo = ecx;
                { let v = (self.m.r32(ebp.wrapping_add(0x1C)).wrapping_add(ecx)); self.m.w32(ebp.wrapping_add(0x1C), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0x1C)); fl_b = addo;
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x2C));
                ecx = ecx.wrapping_sub(self.m.r32(esp.wrapping_add(0x2C)));
                let addo = self.m.r32(ebp.wrapping_add(0x14));
                ecx = ecx.wrapping_add(self.m.r32(ebp.wrapping_add(0x14)));
                fl_a = ecx; fl_b = addo;
                pc = 0x4F6A9A;
                continue;
            }
            0x4F6A3C => {
                edx = self.m.r32(esp.wrapping_add(0x24));
                fl_a = edx; fl_b = self.m.r32(ebp.wrapping_add(0xC));
                edx = edx.wrapping_sub(self.m.r32(ebp.wrapping_add(0xC)));
                ecx = ebx;
                let addo = edx;
                { let v = (self.m.r32(ebp.wrapping_add(0x1C)).wrapping_add(edx)); self.m.w32(ebp.wrapping_add(0x1C), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0x1C)); fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(ebp.wrapping_add(8));
                ecx = ecx.wrapping_sub(self.m.r32(ebp.wrapping_add(8)));
                pc = 0x4F6A9A;
                continue;
            }
            0x4F6A4D => {
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                let addo = self.m.r32(ebp.wrapping_add(0x14));
                ecx = ecx.wrapping_add(self.m.r32(ebp.wrapping_add(0x14)));
                fl_a = ecx; fl_b = addo;
                let addo = ecx;
                { let v = (self.m.r32(ebp.wrapping_add(0x1C)).wrapping_add(ecx)); self.m.w32(ebp.wrapping_add(0x1C), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0x1C)); fl_b = addo;
                ecx = self.m.r32(ebp.wrapping_add(8));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                let addo = self.m.r32(ebp.wrapping_add(0x10));
                ecx = ecx.wrapping_add(self.m.r32(ebp.wrapping_add(0x10)));
                fl_a = ecx; fl_b = addo;
                pc = 0x4F6A9A;
                continue;
            }
            0x4F6A62 => {
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                let addo = self.m.r32(ebp.wrapping_add(0x14));
                ecx = ecx.wrapping_add(self.m.r32(ebp.wrapping_add(0x14)));
                fl_a = ecx; fl_b = addo;
                edx = ebx;
                fl_a = edx; fl_b = self.m.r32(ebp.wrapping_add(8));
                edx = edx.wrapping_sub(self.m.r32(ebp.wrapping_add(8)));
                let addo = ecx;
                { let v = (self.m.r32(ebp.wrapping_add(0x1C)).wrapping_add(ecx)); self.m.w32(ebp.wrapping_add(0x1C), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0x1C)); fl_b = addo;
                let addo = edx;
                { let v = (self.m.r32(ebp.wrapping_add(0x20)).wrapping_add(edx)); self.m.w32(ebp.wrapping_add(0x20), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0x20)); fl_b = addo;
                pc = 0x4F6A9D;
                continue;
            }
            0x4F6A77 => {
                ecx = self.m.r32(esp.wrapping_add(0x24));
                fl_a = ecx; fl_b = self.m.r32(ebp.wrapping_add(0xC));
                ecx = ecx.wrapping_sub(self.m.r32(ebp.wrapping_add(0xC)));
                let addo = ecx;
                { let v = (self.m.r32(ebp.wrapping_add(0x1C)).wrapping_add(ecx)); self.m.w32(ebp.wrapping_add(0x1C), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0x1C)); fl_b = addo;
                ecx = self.m.r32(ebp.wrapping_add(8));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                let addo = self.m.r32(ebp.wrapping_add(0x10));
                ecx = ecx.wrapping_add(self.m.r32(ebp.wrapping_add(0x10)));
                fl_a = ecx; fl_b = addo;
                pc = 0x4F6A9A;
                continue;
            }
            0x4F6A8B => {
                ecx = self.m.r32(esp.wrapping_add(0x24));
                edx = ebx;
                fl_a = edx; fl_b = self.m.r32(ebp.wrapping_add(8));
                edx = edx.wrapping_sub(self.m.r32(ebp.wrapping_add(8)));
                let addo = edx;
                { let v = (self.m.r32(ebp.wrapping_add(0x1C)).wrapping_add(edx)); self.m.w32(ebp.wrapping_add(0x1C), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0x1C)); fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(ebp.wrapping_add(0xC));
                ecx = ecx.wrapping_sub(self.m.r32(ebp.wrapping_add(0xC)));
                pc = 0x4F6A9A;
                continue;
            }
            0x4F6A9A => {
                let addo = ecx;
                { let v = (self.m.r32(ebp.wrapping_add(0x20)).wrapping_add(ecx)); self.m.w32(ebp.wrapping_add(0x20), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0x20)); fl_b = addo;
                pc = 0x4F6A9D;
                continue;
            }
            0x4F6A9D => {
                ecx = self.m.r32(esi.wrapping_add(0xC));
                fl_a = ecx; fl_b = 8;
                edx = self.m.r32(ebp.wrapping_add(0x18));
                if fl_a != fl_b { pc = 0x4F6E57; continue; }
                pc = 0x4F6AAC;
                continue;
            }
            0x4F6AAC => {
                fl_a = self.m.r32(edx.wrapping_add(0xC)); fl_b = ecx;
                if fl_a != fl_b { pc = 0x4F6E57; continue; }
                pc = 0x4F6AB5;
                continue;
            }
            0x4F6AB5 => {
                ecx = self.m.r32(ebp.wrapping_add(0x28));
                ecx = ecx & 0xFFFF;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = 3;
                if fl_a > fl_b { pc = 0x4F6FC2; continue; }
                pc = 0x4F6AC7;
                continue;
            }
            0x4F6AC7 => {
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x4F70E4));
                continue;
            }
            0x4F6ACE => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = ecx; fl_b = 0xB;
                if fl_a > fl_b { pc = 0x4F6FC2; continue; }
                pc = 0x4F6ADB;
                continue;
            }
            0x4F6ADB => {
                ecx = (self.m.r8(ecx.wrapping_add(0x4F7100)) as u32);
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x4F70F4));
                continue;
            }
            0x4F6AE9 => {
                edx = self.m.r32(esp.wrapping_add(0x24));
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = edi.wrapping_mul(self.m.r32(ebp.wrapping_add(0x20)));
                let addo = self.m.r32(esp.wrapping_add(0x14));
                edi = edi.wrapping_add(self.m.r32(esp.wrapping_add(0x14)));
                fl_a = edi; fl_b = addo;
                let addo = self.m.r32(ebp.wrapping_add(0x1C));
                edi = edi.wrapping_add(self.m.r32(ebp.wrapping_add(0x1C)));
                fl_a = edi; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = eax.wrapping_mul(edx);
                let addo = self.m.r32(esi.wrapping_add(8));
                eax = eax.wrapping_add(self.m.r32(esi.wrapping_add(8)));
                fl_a = eax; fl_b = addo;
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(ebp.wrapping_add(0x24)); fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x4F6B2D; continue; }
                pc = 0x4F6B17;
                continue;
            }
            0x4F6B17 => {
                eax = self.m.r32(ebp.wrapping_add(0x24));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F6B20);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b32c3(&mut r) { self.gen_bt.push(0x4F6B20); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F6910, 0x4F6B20);
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x28);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F6B2D => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F6B32);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b2b92(&mut r) { self.gen_bt.push(0x4F6B32); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F6910, 0x4F6B32);
                pc = 0x4F6B32;
                continue;
            }
            0x4F6B32 => {
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x28);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F6B3F => {
                fl_a = self.m.r32(ebp.wrapping_add(0x24)); fl_b = 0;
                if fl_a == fl_b { pc = 0x4F6C6B; continue; }
                pc = 0x4F6B49;
                continue;
            }
            0x4F6B49 => {
                ecx = eax;
                fl_a = ecx; fl_b = ebx;
                ecx = ecx.wrapping_sub(ebx);
                ecx = ecx & 3;
                fl_a = ecx; fl_b = 0;
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_a = eax; fl_b = 0x80;
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                self.m.w32(esp.wrapping_add(0xC), (0));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F6BD8; continue; }
                pc = 0x4F6B6B;
                continue;
            }
            0x4F6B6B => {
                eax = self.m.r32(esp.wrapping_add(0x2C));
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x24));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x24)));
                edx = edi;
                edx = edx.wrapping_mul(self.m.r32(ebp.wrapping_add(0x20)));
                let addo = self.m.r32(esp.wrapping_add(8));
                edx = edx.wrapping_add(self.m.r32(esp.wrapping_add(8)));
                fl_a = edx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x1C));
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                pc = 0x4F6B90;
                continue;
            }
            0x4F6B90 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(esp.wrapping_add(0x1C));
                eax = self.m.r32(esi.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x10));
                { let v = 0x80; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = eax.wrapping_mul(self.m.r32(esp.wrapping_add(0x38)));
                let addo = self.m.r32(esi.wrapping_add(8));
                eax = eax.wrapping_add(self.m.r32(esi.wrapping_add(8)));
                fl_a = eax; fl_b = addo;
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0x24));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F6BC0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b2c32(&mut r) { self.gen_bt.push(0x4F6BC0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F6910, 0x4F6BC0);
                eax = self.m.r32(esp.wrapping_add(0xC));
                let addo = 0x80;
                eax = eax.wrapping_add(0x80);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0xC), (eax));
                let addo = 0x80;
                eax = eax.wrapping_add(0x80);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x14));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4F6B90; continue; }
                pc = 0x4F6BD8;
                continue;
            }
            0x4F6BD8 => {
                edx = self.m.r32(esp.wrapping_add(0x2C));
                fl_a = edx; fl_b = self.m.r32(esp.wrapping_add(0x24));
                edx = edx.wrapping_sub(self.m.r32(esp.wrapping_add(0x24)));
                eax = self.m.r32(esi.wrapping_add(0x10));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                ecx = ecx.wrapping_mul(self.m.r32(ebp.wrapping_add(0x20)));
                self.m.w32(esp.wrapping_add(0x14), (edx));
                edx = self.m.r32(esp.wrapping_add(0x18));
                edx = edx & 0x7F;
                fl_a = edx; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(esp.wrapping_add(0x24), (ecx));
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                let addo = self.m.r32(esp.wrapping_add(0x10));
                ecx = ecx.wrapping_add(self.m.r32(esp.wrapping_add(0x10)));
                fl_a = ecx; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = self.m.r32(ebp.wrapping_add(0x1C));
                ecx = ecx.wrapping_add(self.m.r32(ebp.wrapping_add(0x1C)));
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = eax.wrapping_mul(self.m.r32(esp.wrapping_add(0x38)));
                let addo = self.m.r32(esi.wrapping_add(8));
                eax = eax.wrapping_add(self.m.r32(esi.wrapping_add(8)));
                fl_a = eax; fl_b = addo;
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0x24));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F6C20);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b2c32(&mut r) { self.gen_bt.push(0x4F6C20); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F6910, 0x4F6C20);
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = 0;
                if fl_a == fl_b { pc = 0x4F6C98; continue; }
                pc = 0x4F6C27;
                continue;
            }
            0x4F6C27 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(esp.wrapping_add(0x18));
                eax = self.m.r32(esi.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x18));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x24));
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                let addo = self.m.r32(esp.wrapping_add(0x10));
                edx = edx.wrapping_add(self.m.r32(esp.wrapping_add(0x10)));
                fl_a = edx; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = self.m.r32(ebp.wrapping_add(0x1C));
                edx = edx.wrapping_add(self.m.r32(ebp.wrapping_add(0x1C)));
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = eax.wrapping_mul(self.m.r32(esp.wrapping_add(0x38)));
                let addo = self.m.r32(esi.wrapping_add(8));
                eax = eax.wrapping_add(self.m.r32(esi.wrapping_add(8)));
                fl_a = eax; fl_b = addo;
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0x24));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F6C5E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3263(&mut r) { self.gen_bt.push(0x4F6C5E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F6910, 0x4F6C5E);
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x28);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F6C6B => {
                edx = self.m.r32(esp.wrapping_add(0x24));
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = edi.wrapping_mul(self.m.r32(ebp.wrapping_add(0x20)));
                let addo = self.m.r32(esp.wrapping_add(0x14));
                edi = edi.wrapping_add(self.m.r32(esp.wrapping_add(0x14)));
                fl_a = edi; fl_b = addo;
                let addo = self.m.r32(ebp.wrapping_add(0x1C));
                edi = edi.wrapping_add(self.m.r32(ebp.wrapping_add(0x1C)));
                fl_a = edi; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = eax.wrapping_mul(edx);
                let addo = self.m.r32(esi.wrapping_add(8));
                eax = eax.wrapping_add(self.m.r32(esi.wrapping_add(8)));
                fl_a = eax; fl_b = addo;
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F6C98);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b2b5d(&mut r) { self.gen_bt.push(0x4F6C98); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F6910, 0x4F6C98);
                pc = 0x4F6C98;
                continue;
            }
            0x4F6C98 => {
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x28);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F6CA5 => {
                ecx = self.m.r32(esp.wrapping_add(0x24));
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x2C));
                self.m.w32(esp.wrapping_add(0xC), (ecx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F6D0D; continue; }
                pc = 0x4F6CB3;
                continue;
            }
            0x4F6CB3 => {
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                self.m.w32(esp.wrapping_add(0x10), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x1C));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (eax));
                eax = edi;
                eax = eax.wrapping_mul(self.m.r32(ebp.wrapping_add(0x20)));
                let addo = self.m.r32(esp.wrapping_add(8));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(8)));
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                pc = 0x4F6CD1;
                continue;
            }
            0x4F6CD1 => {
                edx = self.m.r32(esp.wrapping_add(0x10));
                eax = self.m.r32(esp.wrapping_add(0x18));
                ecx = self.m.r32(esp.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0x10));
                edx = edx.wrapping_mul(self.m.r32(esp.wrapping_add(0x10)));
                let addo = self.m.r32(esi.wrapping_add(8));
                edx = edx.wrapping_add(self.m.r32(esi.wrapping_add(8)));
                fl_a = edx; fl_b = addo;
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = ebx;
                edx = edx.wrapping_add(ebx);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F6CF8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b2b05(&mut r) { self.gen_bt.push(0x4F6CF8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F6910, 0x4F6CF8);
                eax = self.m.r32(esp.wrapping_add(0xC));
                let addo = edi;
                { let v = (self.m.r32(esp.wrapping_add(0x14)).wrapping_add(edi)); self.m.w32(esp.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = addo;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x2C));
                self.m.w32(esp.wrapping_add(0xC), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F6CD1; continue; }
                pc = 0x4F6D0D;
                continue;
            }
            0x4F6D0D => {
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x28);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F6D1A => {
                ecx = self.m.r32(esp.wrapping_add(0x24));
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x2C));
                self.m.w32(esp.wrapping_add(0xC), (ecx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F6D8C; continue; }
                pc = 0x4F6D28;
                continue;
            }
            0x4F6D28 => {
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                self.m.w32(esp.wrapping_add(0x10), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x1C));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (eax));
                eax = edi;
                eax = eax.wrapping_mul(self.m.r32(ebp.wrapping_add(0x20)));
                let addo = self.m.r32(esp.wrapping_add(8));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(8)));
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                pc = 0x4F6D50;
                continue;
            }
            0x4F6D50 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                ecx = self.m.r32(esp.wrapping_add(0x18));
                edx = self.m.r32(esp.wrapping_add(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x10));
                eax = eax.wrapping_mul(self.m.r32(esp.wrapping_add(0x10)));
                let addo = self.m.r32(esi.wrapping_add(8));
                eax = eax.wrapping_add(self.m.r32(esi.wrapping_add(8)));
                fl_a = eax; fl_b = addo;
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F6D77);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b2aad(&mut r) { self.gen_bt.push(0x4F6D77); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F6910, 0x4F6D77);
                eax = self.m.r32(esp.wrapping_add(0xC));
                let addo = edi;
                { let v = (self.m.r32(esp.wrapping_add(0x14)).wrapping_add(edi)); self.m.w32(esp.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = addo;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x2C));
                self.m.w32(esp.wrapping_add(0xC), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F6D50; continue; }
                pc = 0x4F6D8C;
                continue;
            }
            0x4F6D8C => {
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x28);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F6D99 => {
                ecx = self.m.r32(esi.wrapping_add(0x10));
                ecx = ecx.wrapping_mul(self.m.r32(esp.wrapping_add(0x24)));
                let addo = self.m.r32(esi.wrapping_add(8));
                ecx = ecx.wrapping_add(self.m.r32(esi.wrapping_add(8)));
                fl_a = ecx; fl_b = addo;
                edx = self.m.r32(esp.wrapping_add(0x2C));
                fl_a = edx; fl_b = self.m.r32(esp.wrapping_add(0x24));
                edx = edx.wrapping_sub(self.m.r32(esp.wrapping_add(0x24)));
                let addo = ebx;
                ecx = ecx.wrapping_add(ebx);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0xC), (ecx));
                ecx = edi;
                ecx = ecx.wrapping_mul(self.m.r32(ebp.wrapping_add(0x20)));
                let addo = self.m.r32(esp.wrapping_add(8));
                ecx = ecx.wrapping_add(self.m.r32(esp.wrapping_add(8)));
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                let addo = self.m.r32(ebp.wrapping_add(0x1C));
                ecx = ecx.wrapping_add(self.m.r32(ebp.wrapping_add(0x1C)));
                fl_a = ecx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0xC));
                ecx = ecx & 3;
                fl_a = ecx; fl_b = 0;
                fl_a = eax; fl_b = 4;
                self.m.w32(esp.wrapping_add(0x18), (edx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F6E2E; continue; }
                pc = 0x4F6DD9;
                continue;
            }
            0x4F6DD9 => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x4F6E2E; continue; }
                pc = 0x4F6DDD;
                continue;
            }
            0x4F6DDD => {
                eax = self.m.r32(esi.wrapping_add(0x10));
                ebx = 4;
                fl_a = ebx; fl_b = ecx;
                ebx = ebx.wrapping_sub(ecx);
                ecx = edx;
                edx = self.m.r32(esp.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x10));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F6DFC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b332a(&mut r) { self.gen_bt.push(0x4F6DFC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F6910, 0x4F6DFC);
                edx = self.m.r32(esp.wrapping_add(0x18));
                eax = self.m.r32(esp.wrapping_add(0x10));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0x10));
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx.wrapping_add(eax.wrapping_mul(1));
                eax = self.m.r32(esp.wrapping_add(0x18));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = eax;
                ebx = ebx.wrapping_add(eax);
                fl_a = ebx; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F6E21);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b332a(&mut r) { self.gen_bt.push(0x4F6E21); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F6910, 0x4F6E21);
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x28);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F6E2E => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                ecx = edx;
                edx = self.m.r32(esp.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x10));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F6E4A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b332a(&mut r) { self.gen_bt.push(0x4F6E4A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F6910, 0x4F6E4A);
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x28);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F6E57 => {
                fl_a = ecx; fl_b = 1;
                if fl_a != fl_b { pc = 0x4F6FC2; continue; }
                pc = 0x4F6E60;
                continue;
            }
            0x4F6E60 => {
                fl_a = self.m.r32(edx.wrapping_add(0xC)); fl_b = ecx;
                if fl_a != fl_b { pc = 0x4F6FC2; continue; }
                pc = 0x4F6E69;
                continue;
            }
            0x4F6E69 => {
                ecx = ebx;
                ecx = ecx & 0x80000007;
                fl_a = ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x4F6E78; continue; }
                pc = 0x4F6E73;
                continue;
            }
            0x4F6E73 => {
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                ecx = ecx | 0xFFFFFFF8;
                fl_a = ecx; fl_b = 0;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = 0;
                pc = 0x4F6E78;
                continue;
            }
            0x4F6E78 => {
                if (fl_a.wrapping_sub(fl_b) as u32) != 0 { pc = 0x4F6FC2; continue; }
                pc = 0x4F6E7E;
                continue;
            }
            0x4F6E7E => {
                ecx = eax;
                ecx = ecx & 0x80000007;
                fl_a = ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x4F6E8D; continue; }
                pc = 0x4F6E88;
                continue;
            }
            0x4F6E88 => {
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                ecx = ecx | 0xFFFFFFF8;
                fl_a = ecx; fl_b = 0;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = 0;
                pc = 0x4F6E8D;
                continue;
            }
            0x4F6E8D => {
                if (fl_a.wrapping_sub(fl_b) as u32) != 0 { pc = 0x4F6FC2; continue; }
                pc = 0x4F6E93;
                continue;
            }
            0x4F6E93 => {
                ecx = self.m.r32(ebp.wrapping_add(0x1C));
                ecx = ecx & 0x80000007;
                fl_a = ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x4F6EA3; continue; }
                pc = 0x4F6E9E;
                continue;
            }
            0x4F6E9E => {
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                ecx = ecx | 0xFFFFFFF8;
                fl_a = ecx; fl_b = 0;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = 0;
                pc = 0x4F6EA3;
                continue;
            }
            0x4F6EA3 => {
                if (fl_a.wrapping_sub(fl_b) as u32) != 0 { pc = 0x4F6FC2; continue; }
                pc = 0x4F6EA9;
                continue;
            }
            0x4F6EA9 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x24)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4F6FC2; continue; }
                pc = 0x4F6EB3;
                continue;
            }
            0x4F6EB3 => {
                ecx = self.m.r32(ebp.wrapping_add(0x28));
                fl_a = ecx; fl_b = 3;
                if fl_a > fl_b { pc = 0x4F6FC5; continue; }
                pc = 0x4F6EBF;
                continue;
            }
            0x4F6EBF => {
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x4F710C));
                continue;
            }
            0x4F6EC6 => {
                ecx = self.m.r32(esp.wrapping_add(0x24));
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x2C));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F6F2D; continue; }
                pc = 0x4F6ED0;
                continue;
            }
            0x4F6ED0 => {
                edx = edi;
                edx = edx.wrapping_mul(self.m.r32(ebp.wrapping_add(0x20)));
                let addo = self.m.r32(esp.wrapping_add(8));
                edx = edx.wrapping_add(self.m.r32(esp.wrapping_add(8)));
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x1C));
                fl_c = (((ebx as i32) >> (3 - 1)) as u32) & 1;
                ebx = (((ebx as i32) >> (3 & 31)) as u32);
                fl_a = ebx; fl_b = 0;
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (ebx));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                ebx = ecx;
                pc = 0x4F6F00;
                continue;
            }
            0x4F6F00 => {
                edx = self.m.r32(esi.wrapping_add(0x10));
                eax = self.m.r32(esp.wrapping_add(0x1C));
                edx = edx.wrapping_mul(ebx);
                let addo = self.m.r32(esi.wrapping_add(8));
                edx = edx.wrapping_add(self.m.r32(esi.wrapping_add(8)));
                fl_a = edx; fl_b = addo;
                ecx = self.m.r32(esp.wrapping_add(0x18));
                let addo = self.m.r32(esp.wrapping_add(0x14));
                edx = edx.wrapping_add(self.m.r32(esp.wrapping_add(0x14)));
                fl_a = edx; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F6F1D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x4F6F1D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F6910, 0x4F6F1D);
                let addo = edi;
                { let v = (self.m.r32(esp.wrapping_add(0x24)).wrapping_add(edi)); self.m.w32(esp.wrapping_add(0x24), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x24)); fl_b = addo;
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x2C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F6F00; continue; }
                pc = 0x4F6F2D;
                continue;
            }
            0x4F6F2D => {
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x28);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F6F3A => {
                ecx = self.m.r32(esp.wrapping_add(0x24));
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x2C));
                self.m.w32(esp.wrapping_add(0xC), (ecx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F6FB5; continue; }
                pc = 0x4F6F48;
                continue;
            }
            0x4F6F48 => {
                ecx = edi;
                ecx = ecx.wrapping_mul(self.m.r32(ebp.wrapping_add(0x20)));
                let addo = self.m.r32(esp.wrapping_add(8));
                ecx = ecx.wrapping_add(self.m.r32(esp.wrapping_add(8)));
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x1C));
                edx = ebx;
                ebx = self.m.r32(esp.wrapping_add(0xC));
                fl_c = (((edx as i32) >> (3 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (3 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (edx));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                pc = 0x4F6F7A;
                continue;
            }
            0x4F6F76 => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x4F6F7A;
                continue;
            }
            0x4F6F7A => {
                ecx = self.m.r32(esi.wrapping_add(0x10));
                ecx = ecx.wrapping_mul(ebx);
                let addo = self.m.r32(esi.wrapping_add(8));
                ecx = ecx.wrapping_add(self.m.r32(esi.wrapping_add(8)));
                fl_a = ecx; fl_b = addo;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = self.m.r32(esp.wrapping_add(0x10));
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x4F6FA2; continue; }
                pc = 0x4F6F8D;
                continue;
            }
            0x4F6F8D => {
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                pc = 0x4F6F91;
                continue;
            }
            0x4F6F91 => {
                edx = (edx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                { let v = ((self.m.r8(ecx) as u32) | (edx & 0xFF)) as u8; self.m.w8(ecx, v); }
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = 0;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x1C)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x1C), v); }
                if fl_a != fl_b { pc = 0x4F6F91; continue; }
                pc = 0x4F6FA2;
                continue;
            }
            0x4F6FA2 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x2C));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F6F76; continue; }
                pc = 0x4F6FB5;
                continue;
            }
            0x4F6FB5 => {
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x28);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F6FC2 => {
                ecx = self.m.r32(ebp.wrapping_add(0x28));
                pc = 0x4F6FC5;
                continue;
            }
            0x4F6FC5 => {
                edi = self.m.r32(esi.wrapping_add(0xC));
                fl_a = self.m.r32(edx.wrapping_add(0xC)); fl_b = edi;
                if fl_a != fl_b { pc = 0x4F7083; continue; }
                pc = 0x4F6FD1;
                continue;
            }
            0x4F6FD1 => {
                let addo = 0xFFFFFFFF;
                edi = edi.wrapping_add(0xFFFFFFFF);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = 0x1F;
                if fl_a > fl_b { pc = 0x4F7083; continue; }
                pc = 0x4F6FDD;
                continue;
            }
            0x4F6FDD => {
                edi = (self.m.r8(edi.wrapping_add(0x4F7130)) as u32);
                pc = self.m.r32(edi.wrapping_mul(4).wrapping_add(0x4F711C));
                continue;
            }
            0x4F6FEB => {
                edi = self.m.r32(ebp.wrapping_add(0x24));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebp.wrapping_add(0x1C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x3C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebp.wrapping_add(0x20));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x3C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F7009);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f80c0(&mut r) { self.gen_bt.push(0x4F7009); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F6910, 0x4F7009);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x28);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F7011 => {
                edi = self.m.r32(ebp.wrapping_add(0x24));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebp.wrapping_add(0x1C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x3C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebp.wrapping_add(0x20));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x3C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F702F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f80c0(&mut r) { self.gen_bt.push(0x4F702F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F6910, 0x4F702F);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x28);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F7037 => {
                edi = self.m.r32(ebp.wrapping_add(0x24));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebp.wrapping_add(0x1C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x3C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebp.wrapping_add(0x20));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x3C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F7055);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f80c0(&mut r) { self.gen_bt.push(0x4F7055); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F6910, 0x4F7055);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x28);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F705D => {
                edi = self.m.r32(ebp.wrapping_add(0x24));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebp.wrapping_add(0x1C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x3C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebp.wrapping_add(0x20));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x3C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F707B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f80c0(&mut r) { self.gen_bt.push(0x4F707B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F6910, 0x4F707B);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x28);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F7083 => {
                edi = self.m.r32(ebp.wrapping_add(0x24));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebp.wrapping_add(0x1C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x3C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebp.wrapping_add(0x20));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x3C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F70A1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f80c0(&mut r) { self.gen_bt.push(0x4F70A1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F6910, 0x4F70A1);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x28);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F70A9 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x28);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4f7150 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f7150(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F7150, 0);
        let mut pc = 0x4F7150u32;
        loop {
            match pc {
            0x4F7150 => {
                fl_a = esp; fl_b = 0x14;
                esp = esp.wrapping_sub(0x14);
                edx = self.m.r32(eax.wrapping_add(0x20));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(eax.wrapping_add(0x1C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                ecx = self.m.r32(eax.wrapping_add(0x24));
                eax = self.m.r32(eax.wrapping_add(0x28));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = self.m.r32(esi);
                fl_c = ((ebp as u64) >> (32 - 16)) as u32 & 1;
                ebp = ebp.wrapping_shl(0x10 & 31);
                fl_a = ebp; fl_b = 0;
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                fl_a = eax; fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x10), (edx));
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                self.m.w32(esp.wrapping_add(0x24), (0));
                self.m.w32(esp.wrapping_add(0xC), (0));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F719E; continue; }
                pc = 0x4F7196;
                continue;
            }
            0x4F7196 => {
                self.m.w32(esp.wrapping_add(0x24), (1));
                pc = 0x4F719E;
                continue;
            }
            0x4F719E => {
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4F71A7; continue; }
                pc = 0x4F71A2;
                continue;
            }
            0x4F71A2 => {
                { let v = (self.m.r32(esp.wrapping_add(0x24)) | 2); self.m.w32(esp.wrapping_add(0x24), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x24)); fl_b = 0;
                pc = 0x4F71A7;
                continue;
            }
            0x4F71A7 => {
                ecx = self.m.r32(ebx);
                fl_a = ecx; fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F71B2; continue; }
                pc = 0x4F71AD;
                continue;
            }
            0x4F71AD => {
                { let v = (self.m.r32(esp.wrapping_add(0x24)) | 4); self.m.w32(esp.wrapping_add(0x24), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x24)); fl_b = 0;
                pc = 0x4F71B2;
                continue;
            }
            0x4F71B2 => {
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x14));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4F71BD; continue; }
                pc = 0x4F71B8;
                continue;
            }
            0x4F71B8 => {
                { let v = (self.m.r32(esp.wrapping_add(0x24)) | 8); self.m.w32(esp.wrapping_add(0x24), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x24)); fl_b = 0;
                pc = 0x4F71BD;
                continue;
            }
            0x4F71BD => {
                ecx = self.m.r32(esp.wrapping_add(0x28));
                ecx = self.m.r32(ecx);
                fl_a = ecx; fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F71D3; continue; }
                pc = 0x4F71CB;
                continue;
            }
            0x4F71CB => {
                self.m.w32(esp.wrapping_add(0xC), (1));
                pc = 0x4F71D3;
                continue;
            }
            0x4F71D3 => {
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x18));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4F71DE; continue; }
                pc = 0x4F71D9;
                continue;
            }
            0x4F71D9 => {
                { let v = (self.m.r32(esp.wrapping_add(0xC)) | 2); self.m.w32(esp.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esp.wrapping_add(0xC)); fl_b = 0;
                pc = 0x4F71DE;
                continue;
            }
            0x4F71DE => {
                ecx = self.m.r32(edi);
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x10));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F71EB; continue; }
                pc = 0x4F71E6;
                continue;
            }
            0x4F71E6 => {
                { let v = (self.m.r32(esp.wrapping_add(0xC)) | 4); self.m.w32(esp.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esp.wrapping_add(0xC)); fl_b = 0;
                pc = 0x4F71EB;
                continue;
            }
            0x4F71EB => {
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x14));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4F71F6; continue; }
                pc = 0x4F71F1;
                continue;
            }
            0x4F71F1 => {
                { let v = (self.m.r32(esp.wrapping_add(0xC)) | 8); self.m.w32(esp.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esp.wrapping_add(0xC)); fl_b = 0;
                pc = 0x4F71F6;
                continue;
            }
            0x4F71F6 => {
                edx = self.m.r32(esp.wrapping_add(0x24));
                fl_a = self.m.r32(esp.wrapping_add(0xC)) & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x4F720B; continue; }
                pc = 0x4F7200;
                continue;
            }
            0x4F7200 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F720B => {
                fl_a = eax; fl_b = ebp;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F723D; continue; }
                pc = 0x4F720F;
                continue;
            }
            0x4F720F => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F7220);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x4F7220); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F7150, 0x4F7220);
                ecx = self.m.r32(ebx);
                edx = eax;
                eax = self.m.r32(edi);
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(esp.wrapping_add(0x18));
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebx, (eax));
                self.m.w32(esi, (ebp));
                pc = 0x4F726F;
                continue;
            }
            0x4F723D => {
                edx = self.m.r32(esp.wrapping_add(0x18));
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4F726F; continue; }
                pc = 0x4F7245;
                continue;
            }
            0x4F7245 => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F7254);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x4F7254); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F7150, 0x4F7254);
                ecx = self.m.r32(ebx);
                edx = eax;
                eax = self.m.r32(edi);
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(esp.wrapping_add(0x18));
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebx, (eax));
                self.m.w32(esi, (edx));
                pc = 0x4F726F;
                continue;
            }
            0x4F726F => {
                eax = self.m.r32(esp.wrapping_add(0x28));
                eax = self.m.r32(eax);
                fl_a = eax; fl_b = ebp;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F72A5; continue; }
                pc = 0x4F7279;
                continue;
            }
            0x4F7279 => {
                ecx = self.m.r32(esi);
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                edx = ebp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F7288);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x4F7288); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F7150, 0x4F7288);
                ecx = self.m.r32(edi);
                edx = eax;
                eax = self.m.r32(ebx);
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                self.m.w32(edi, (eax));
                eax = self.m.r32(esp.wrapping_add(0x28));
                self.m.w32(eax, (ebp));
                pc = 0x4F72D5;
                continue;
            }
            0x4F72A5 => {
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4F72D5; continue; }
                pc = 0x4F72A9;
                continue;
            }
            0x4F72A9 => {
                ecx = self.m.r32(esi);
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F72B6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x4F72B6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F7150, 0x4F72B6);
                ecx = self.m.r32(edi);
                edx = eax;
                eax = self.m.r32(ebx);
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(esp.wrapping_add(0x18));
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                self.m.w32(edi, (eax));
                eax = self.m.r32(esp.wrapping_add(0x28));
                self.m.w32(eax, (edx));
                pc = 0x4F72D5;
                continue;
            }
            0x4F72D5 => {
                eax = self.m.r32(ebx);
                ecx = self.m.r32(esp.wrapping_add(0x10));
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F72E7; continue; }
                pc = 0x4F72DF;
                continue;
            }
            0x4F72DF => {
                fl_a = self.m.r32(edi); fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F7200; continue; }
                pc = 0x4F72E7;
                continue;
            }
            0x4F72E7 => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4F72F7; continue; }
                pc = 0x4F72EF;
                continue;
            }
            0x4F72EF => {
                fl_a = self.m.r32(edi); fl_b = edx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x4F7200; continue; }
                pc = 0x4F72F7;
                continue;
            }
            0x4F72F7 => {
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F7329; continue; }
                pc = 0x4F72FB;
                continue;
            }
            0x4F72FB => {
                edx = self.m.r32(edi);
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F7308);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x4F7308); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F7150, 0x4F7308);
                ecx = self.m.r32(esi);
                edx = eax;
                eax = self.m.r32(esp.wrapping_add(0x28));
                eax = self.m.r32(eax);
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                ecx = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(esi, (eax));
                self.m.w32(ebx, (ecx));
                pc = 0x4F735D;
                continue;
            }
            0x4F7329 => {
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4F7361; continue; }
                pc = 0x4F732D;
                continue;
            }
            0x4F732D => {
                ecx = self.m.r32(edi);
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F733A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x4F733A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F7150, 0x4F733A);
                ecx = self.m.r32(esi);
                edx = eax;
                eax = self.m.r32(esp.wrapping_add(0x28));
                eax = self.m.r32(eax);
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                ecx = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(esi, (eax));
                self.m.w32(ebx, (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x4F735D;
                continue;
            }
            0x4F735D => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x4F7361;
                continue;
            }
            0x4F7361 => {
                eax = self.m.r32(edi);
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F7395; continue; }
                pc = 0x4F7367;
                continue;
            }
            0x4F7367 => {
                edx = self.m.r32(ebx);
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F7374);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x4F7374); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F7150, 0x4F7374);
                ebx = self.m.r32(esp.wrapping_add(0x28));
                ecx = self.m.r32(ebx);
                edx = eax;
                eax = self.m.r32(esi);
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebx, (eax));
                eax = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(edi, (eax));
                pc = 0x4F73C5;
                continue;
            }
            0x4F7395 => {
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4F73C5; continue; }
                pc = 0x4F7399;
                continue;
            }
            0x4F7399 => {
                ecx = self.m.r32(ebx);
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F73A6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x4F73A6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F7150, 0x4F73A6);
                ebx = self.m.r32(esp.wrapping_add(0x28));
                ecx = self.m.r32(ebx);
                edx = eax;
                eax = self.m.r32(esi);
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(esp.wrapping_add(0x14));
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebx, (eax));
                self.m.w32(edi, (edx));
                pc = 0x4F73C5;
                continue;
            }
            0x4F73C5 => {
                esi = self.m.r32(esi);
                fl_a = esi; fl_b = ebp;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F73D7; continue; }
                pc = 0x4F73CB;
                continue;
            }
            0x4F73CB => {
                eax = self.m.r32(esp.wrapping_add(0x28));
                fl_a = self.m.r32(eax); fl_b = ebp;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F7200; continue; }
                pc = 0x4F73D7;
                continue;
            }
            0x4F73D7 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                fl_a = esi; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4F73EB; continue; }
                pc = 0x4F73DF;
                continue;
            }
            0x4F73DF => {
                ecx = self.m.r32(esp.wrapping_add(0x28));
                fl_a = self.m.r32(ecx); fl_b = eax;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x4F7200; continue; }
                pc = 0x4F73EB;
                continue;
            }
            0x4F73EB => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4f7400 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f7400(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F7400, 0);
        let mut pc = 0x4F7400u32;
        loop {
            match pc {
            0x4F7400 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x10));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                edx = esi;
                esi = esi & 0xFFFF0000;
                fl_a = esi; fl_b = 0;
                edi = edi & 0xFFFF0000;
                fl_a = edi; fl_b = 0;
                let addo = 0x8000;
                esi = esi.wrapping_add(0x8000);
                fl_a = esi; fl_b = addo;
                let addo = 0x8000;
                edi = edi.wrapping_add(0x8000);
                fl_a = edi; fl_b = addo;
                fl_a = esi; fl_b = edi;
                if fl_a == fl_b { pc = 0x4F7478; continue; }
                pc = 0x4F7430;
                continue;
            }
            0x4F7430 => {
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = ecx; fl_b = ebx;
                ecx = ecx.wrapping_sub(ebx);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F743B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x4F743B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F7400, 0x4F743B);
                fl_a = edi; fl_b = esi;
                edi = edi.wrapping_sub(esi);
                fl_c = (((edi as i32) >> (16 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (0x10 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                fl_c = (((esi as i32) >> (16 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (0x10 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                fl_a = edi & edi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                if (fl_a as i32) < 0 { pc = 0x4F7478; continue; }
                pc = 0x4F744B;
                continue;
            }
            0x4F744B => {
                pc = 0x4F7450;
                continue;
            }
            0x4F7450 => {
                ecx = self.m.r32(esp.wrapping_add(0x20));
                eax = self.m.r32(ebp);
                eax = self.m.r32(eax.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebx.wrapping_add(0x8000);
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                fl_a = edi; fl_b = 1;
                edi = edi.wrapping_sub(1);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F746D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F746D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F7400, 0x4F746D);
                let addo = self.m.r32(esp.wrapping_add(0x1C));
                ebx = ebx.wrapping_add(self.m.r32(esp.wrapping_add(0x1C)));
                fl_a = ebx; fl_b = addo;
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x4F7450; continue; }
                pc = 0x4F7478;
                continue;
            }
            0x4F7478 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x4f7480 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f7480(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F7480, 0);
        let mut pc = 0x4F7480u32;
        loop {
            match pc {
            0x4F7480 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0xC));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x18));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                edx = esi;
                esi = esi & 0xFFFF0000;
                fl_a = esi; fl_b = 0;
                edi = edi & 0xFFFF0000;
                fl_a = edi; fl_b = 0;
                let addo = 0x8000;
                esi = esi.wrapping_add(0x8000);
                fl_a = esi; fl_b = addo;
                let addo = 0x8000;
                edi = edi.wrapping_add(0x8000);
                fl_a = edi; fl_b = addo;
                fl_a = esi; fl_b = edi;
                if fl_a == fl_b { pc = 0x4F74F8; continue; }
                pc = 0x4F74B0;
                continue;
            }
            0x4F74B0 => {
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = ecx; fl_b = ebx;
                ecx = ecx.wrapping_sub(ebx);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F74BB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x4F74BB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F7480, 0x4F74BB);
                fl_a = edi; fl_b = esi;
                edi = edi.wrapping_sub(esi);
                fl_c = (((edi as i32) >> (16 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (0x10 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                fl_c = (((esi as i32) >> (16 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (0x10 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                fl_a = edi & edi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                if (fl_a as i32) < 0 { pc = 0x4F74F8; continue; }
                pc = 0x4F74CB;
                continue;
            }
            0x4F74CB => {
                pc = 0x4F74D0;
                continue;
            }
            0x4F74D0 => {
                ecx = self.m.r32(esp.wrapping_add(0x20));
                eax = self.m.r32(ebp);
                eax = self.m.r32(eax.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebx.wrapping_add(0x8000);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                fl_a = edi; fl_b = 1;
                edi = edi.wrapping_sub(1);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F74ED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F74ED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F7480, 0x4F74ED);
                let addo = self.m.r32(esp.wrapping_add(0x1C));
                ebx = ebx.wrapping_add(self.m.r32(esp.wrapping_add(0x1C)));
                fl_a = ebx; fl_b = addo;
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x4F74D0; continue; }
                pc = 0x4F74F8;
                continue;
            }
            0x4F74F8 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x4f7500 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f7500(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F7500, 0);
        let mut pc = 0x4F7500u32;
        loop {
            match pc {
            0x4F7500 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebp.wrapping_add(0x18));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(0x14));
                eax = esi;
                fl_a = eax; fl_b = self.m.r32(ebp.wrapping_add(0xC));
                eax = eax.wrapping_sub(self.m.r32(ebp.wrapping_add(0xC)));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_add(0x10));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebx = eax;
                ebx = ebx ^ edx;
                fl_a = ebx; fl_b = 0;
                eax = ecx;
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                fl_a = ebx; fl_b = edx;
                ebx = ebx.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = ebx; fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F758C; continue; }
                pc = 0x4F752C;
                continue;
            }
            0x4F752C => {
                eax = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = eax; fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4F753F; continue; }
                pc = 0x4F7533;
                continue;
            }
            0x4F7533 => {
                self.m.w32(ebp.wrapping_add(0xC), (esi));
                self.m.w32(ebp.wrapping_add(0x14), (eax));
                self.m.w32(ebp.wrapping_add(0x10), (ecx));
                self.m.w32(ebp.wrapping_add(0x18), (edi));
                pc = 0x4F753F;
                continue;
            }
            0x4F753F => {
                esi = self.m.r32(ebp.wrapping_add(8));
                eax = ebp.wrapping_add(0x14);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebp.wrapping_add(0x18);
                ecx = ebp.wrapping_add(0xC);
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F7557);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f7150(&mut r) { self.gen_bt.push(0x4F7557); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F7500, 0x4F7557);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x4F7566; continue; }
                pc = 0x4F755B;
                continue;
            }
            0x4F755B => {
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
                esp = esp.wrapping_add(0x1C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F7566 => {
                edx = self.m.r32(ebp.wrapping_add(0x1C));
                eax = self.m.r32(ebp.wrapping_add(0x10));
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebp.wrapping_add(0x18));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F757E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f7400(&mut r) { self.gen_bt.push(0x4F757E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F7500, 0x4F757E);
                eax = 1;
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
            0x4F758C => {
                fl_a = edi; fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4F759F; continue; }
                pc = 0x4F7590;
                continue;
            }
            0x4F7590 => {
                eax = self.m.r32(ebp.wrapping_add(0xC));
                self.m.w32(ebp.wrapping_add(0xC), (esi));
                self.m.w32(ebp.wrapping_add(0x14), (eax));
                self.m.w32(ebp.wrapping_add(0x10), (ecx));
                self.m.w32(ebp.wrapping_add(0x18), (edi));
                pc = 0x4F759F;
                continue;
            }
            0x4F759F => {
                esi = self.m.r32(ebp.wrapping_add(8));
                edx = ebp.wrapping_add(0x14);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_add(0x10);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebp.wrapping_add(0x18);
                ecx = ebp.wrapping_add(0xC);
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F75B7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f7150(&mut r) { self.gen_bt.push(0x4F75B7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F7500, 0x4F75B7);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4F755B; continue; }
                pc = 0x4F75BB;
                continue;
            }
            0x4F75BB => {
                ecx = self.m.r32(ebp.wrapping_add(0x1C));
                edx = self.m.r32(ebp.wrapping_add(0x10));
                eax = self.m.r32(ebp.wrapping_add(0xC));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0x18));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F75D3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f7480(&mut r) { self.gen_bt.push(0x4F75D3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F7500, 0x4F75D3);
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
                esp = esp.wrapping_add(0x1C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4f75f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f75f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F75F0, 0);
        let mut pc = 0x4F75F0u32;
        loop {
            match pc {
            0x4F75F0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x14));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp;
                edi = eax;
                ebp = ebp & 0xFFFF0000;
                fl_a = ebp; fl_b = 0;
                edi = edi & 0xFFFF0000;
                fl_a = edi; fl_b = 0;
                let addo = 0x8000;
                ebp = ebp.wrapping_add(0x8000);
                fl_a = ebp; fl_b = addo;
                let addo = 0x8000;
                edi = edi.wrapping_add(0x8000);
                fl_a = edi; fl_b = addo;
                fl_a = ebp; fl_b = edi;
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                if fl_a == fl_b { pc = 0x4F76BF; continue; }
                pc = 0x4F7624;
                continue;
            }
            0x4F7624 => {
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x18));
                ecx = ecx.wrapping_sub(self.m.r32(esp.wrapping_add(0x18)));
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F7631);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x4F7631); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F75F0, 0x4F7631);
                ecx = ebp;
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                ecx = ecx.wrapping_sub(self.m.r32(esp.wrapping_add(0x1C)));
                self.m.w32(esp.wrapping_add(0xC), (eax));
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = eax;
                { let v = (self.m.r32(esp.wrapping_add(0x18)).wrapping_add(eax)); self.m.w32(esp.wrapping_add(0x18), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = addo;
                fl_a = edi; fl_b = ebp;
                edi = edi.wrapping_sub(ebp);
                fl_c = (((edi as i32) >> (16 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (0x10 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_c = (((ebp as i32) >> (16 - 1)) as u32) & 1;
                ebp = (((ebp as i32) >> (0x10 & 31)) as u32);
                fl_a = ebp; fl_b = 0;
                fl_a = edi & edi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (edi));
                if fl_a == 0 { pc = 0x4F76BF; continue; }
                pc = 0x4F7658;
                continue;
            }
            0x4F7658 => {
                edx = ebp.wrapping_add(1);
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                pc = 0x4F765F;
                continue;
            }
            0x4F765F => {
                edi = self.m.r32(esp.wrapping_add(0x18));
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x14));
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x14)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x14), v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((edi as i32) >> (16 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (0x10 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F7677);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F7677); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F75F0, 0x4F7677);
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F7687);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F7687); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F75F0, 0x4F7687);
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F7696);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F7696); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F75F0, 0x4F7696);
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x24));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F76A6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F76A6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F75F0, 0x4F76A6);
                eax = self.m.r32(esp.wrapping_add(0xC));
                let addo = eax;
                { let v = (self.m.r32(esp.wrapping_add(0x18)).wrapping_add(eax)); self.m.w32(esp.wrapping_add(0x18), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = addo;
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (edi));
                if fl_a != fl_b { pc = 0x4F765F; continue; }
                pc = 0x4F76BF;
                continue;
            }
            0x4F76BF => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x4f76d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f76d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F76D0, 0);
        let mut pc = 0x4F76D0u32;
        loop {
            match pc {
            0x4F76D0 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x18));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x18));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp;
                edi = eax;
                ebp = ebp & 0xFFFF0000;
                fl_a = ebp; fl_b = 0;
                edi = edi & 0xFFFF0000;
                fl_a = edi; fl_b = 0;
                let addo = 0x8000;
                ebp = ebp.wrapping_add(0x8000);
                fl_a = ebp; fl_b = addo;
                let addo = 0x8000;
                edi = edi.wrapping_add(0x8000);
                fl_a = edi; fl_b = addo;
                fl_a = ebp; fl_b = edi;
                self.m.w32(esp.wrapping_add(0x20), (edx));
                if fl_a == fl_b { pc = 0x4F77A9; continue; }
                pc = 0x4F7706;
                continue;
            }
            0x4F7706 => {
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x18));
                ecx = ecx.wrapping_sub(self.m.r32(esp.wrapping_add(0x18)));
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F7713);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x4F7713); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F76D0, 0x4F7713);
                ecx = ebp;
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x20));
                ecx = ecx.wrapping_sub(self.m.r32(esp.wrapping_add(0x20)));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = eax;
                { let v = (self.m.r32(esp.wrapping_add(0x18)).wrapping_add(eax)); self.m.w32(esp.wrapping_add(0x18), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = addo;
                fl_a = edi; fl_b = ebp;
                edi = edi.wrapping_sub(ebp);
                fl_c = (((edi as i32) >> (16 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (0x10 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_c = (((ebp as i32) >> (16 - 1)) as u32) & 1;
                ebp = (((ebp as i32) >> (0x10 & 31)) as u32);
                fl_a = ebp; fl_b = 0;
                fl_a = edi & edi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (edi));
                if fl_a == 0 { pc = 0x4F77A9; continue; }
                pc = 0x4F773A;
                continue;
            }
            0x4F773A => {
                edx = ebp.wrapping_add(1);
                self.m.w32(esp.wrapping_add(0x20), (edx));
                pc = 0x4F7741;
                continue;
            }
            0x4F7741 => {
                edi = self.m.r32(esp.wrapping_add(0x18));
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x14));
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x1C)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x1C), v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((edi as i32) >> (16 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (0x10 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F7759);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F7759); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F76D0, 0x4F7759);
                edx = self.m.r32(esi);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi.wrapping_add(1);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x14), (eax));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x14));
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F776C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F776C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F76D0, 0x4F776C);
                eax = self.m.r32(esp.wrapping_add(0x20));
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(0x14));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F777C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F777C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F76D0, 0x4F777C);
                edi = self.m.r32(esp.wrapping_add(0x20));
                ecx = self.m.r32(esp.wrapping_add(0xC));
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F7790);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F7790); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F76D0, 0x4F7790);
                eax = self.m.r32(esp.wrapping_add(0x10));
                let addo = eax;
                { let v = (self.m.r32(esp.wrapping_add(0x18)).wrapping_add(eax)); self.m.w32(esp.wrapping_add(0x18), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = addo;
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = 0;
                self.m.w32(esp.wrapping_add(0x20), (edi));
                if fl_a != fl_b { pc = 0x4F7741; continue; }
                pc = 0x4F77A9;
                continue;
            }
            0x4F77A9 => {
                edi = self.m.r32(esp);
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

    /// WA 0x4f77c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f77c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F77C0, 0);
        let mut pc = 0x4F77C0u32;
        loop {
            match pc {
            0x4F77C0 => {
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x18));
                fl_a = ebp; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4F77DD; continue; }
                pc = 0x4F77CD;
                continue;
            }
            0x4F77CD => {
                ecx = ebp;
                ebp = eax;
                eax = ecx;
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                edx = ecx;
                pc = 0x4F77DD;
                continue;
            }
            0x4F77DD => {
                ecx = eax;
                eax = eax & 0xFFFF0000;
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (ebp));
                ebp = ebp & 0xFFFF0000;
                fl_a = ebp; fl_b = 0;
                let addo = 0x8000;
                eax = eax.wrapping_add(0x8000);
                fl_a = eax; fl_b = addo;
                let addo = 0x8000;
                ebp = ebp.wrapping_add(0x8000);
                fl_a = ebp; fl_b = addo;
                ebx = eax;
                fl_a = ebp; fl_b = ebx;
                if fl_a == fl_b { pc = 0x4F7904; continue; }
                pc = 0x4F7803;
                continue;
            }
            0x4F7803 => {
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x18));
                ecx = ecx.wrapping_sub(self.m.r32(esp.wrapping_add(0x18)));
                fl_a = edx; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                edx = edx.wrapping_sub(self.m.r32(esp.wrapping_add(0x1C)));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F7812);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x4F7812); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F77C0, 0x4F7812);
                ecx = ebp;
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x18));
                ecx = ecx.wrapping_sub(self.m.r32(esp.wrapping_add(0x18)));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = eax;
                { let v = (self.m.r32(esp.wrapping_add(0x1C)).wrapping_add(eax)); self.m.w32(esp.wrapping_add(0x1C), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = addo;
                fl_a = ebx; fl_b = ebp;
                ebx = ebx.wrapping_sub(ebp);
                fl_c = (((ebp as i32) >> (16 - 1)) as u32) & 1;
                ebp = (((ebp as i32) >> (0x10 & 31)) as u32);
                fl_a = ebp; fl_b = 0;
                fl_c = (((ebx as i32) >> (16 - 1)) as u32) & 1;
                ebx = (((ebx as i32) >> (0x10 & 31)) as u32);
                fl_a = ebx; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = ebx & ebx; fl_b = 0;
                ecx = ebp;
                self.m.w32(esp.wrapping_add(8), (ebx));
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                if fl_a == 0 { pc = 0x4F7904; continue; }
                pc = 0x4F7843;
                continue;
            }
            0x4F7843 => {
                ebp = ecx.wrapping_add(2);
                pc = 0x4F7854;
                continue;
            }
            0x4F7850 => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x4F7854;
                continue;
            }
            0x4F7854 => {
                ebx = self.m.r32(esp.wrapping_add(0x1C));
                edx = self.m.r32(esi);
                fl_a = self.m.r32(esp.wrapping_add(8)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(8)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(8), v); }
                fl_c = (((ebx as i32) >> (16 - 1)) as u32) & 1;
                ebx = (((ebx as i32) >> (0x10 & 31)) as u32);
                fl_a = ebx; fl_b = 0;
                eax = ebx.wrapping_sub(1);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = self.m.r32(edx.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F7873);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F7873); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F77C0, 0x4F7873);
                ecx = self.m.r32(esp.wrapping_add(0xC));
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(1);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F7886);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F7886); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F77C0, 0x4F7886);
                edx = self.m.r32(esi);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(3);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x14));
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F7895);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F7895); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F77C0, 0x4F7895);
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F78A1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F78A1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F77C0, 0x4F78A1);
                edx = self.m.r32(esi);
                eax = ebx.wrapping_add(1);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = ebp.wrapping_sub(3);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x14));
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F78B7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F78B7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F77C0, 0x4F78B7);
                eax = self.m.r32(esp.wrapping_add(0xC));
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F78C7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F78C7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F77C0, 0x4F78C7);
                ecx = self.m.r32(esp.wrapping_add(0x18));
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 2;
                ebx = ebx.wrapping_add(2);
                fl_a = ebx; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F78DA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F78DA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F77C0, 0x4F78DA);
                edx = self.m.r32(esi);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(1);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x14));
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F78E9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F78E9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F77C0, 0x4F78E9);
                ecx = self.m.r32(esp.wrapping_add(0x10));
                let addo = ecx;
                { let v = (self.m.r32(esp.wrapping_add(0x1C)).wrapping_add(ecx)); self.m.w32(esp.wrapping_add(0x1C), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = addo;
                let addo = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x18)).wrapping_add(1)); self.m.w32(esp.wrapping_add(0x18), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = addo;
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(8)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4F7850; continue; }
                pc = 0x4F7904;
                continue;
            }
            0x4F7904 => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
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

    /// WA 0x4f7910 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f7910(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F7910, 0);
        let mut pc = 0x4F7910u32;
        loop {
            match pc {
            0x4F7910 => {
                fl_a = esp; fl_b = 0x14;
                esp = esp.wrapping_sub(0x14);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x24));
                fl_a = ebp; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4F792D; continue; }
                pc = 0x4F791D;
                continue;
            }
            0x4F791D => {
                ecx = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(esp.wrapping_add(0x20), (edx));
                edx = ecx;
                ecx = ebp;
                ebp = eax;
                eax = ecx;
                pc = 0x4F792D;
                continue;
            }
            0x4F792D => {
                ecx = eax;
                eax = eax & 0xFFFF0000;
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x24), (ebp));
                ebp = ebp & 0xFFFF0000;
                fl_a = ebp; fl_b = 0;
                let addo = 0x8000;
                eax = eax.wrapping_add(0x8000);
                fl_a = eax; fl_b = addo;
                let addo = 0x8000;
                ebp = ebp.wrapping_add(0x8000);
                fl_a = ebp; fl_b = addo;
                ebx = eax;
                fl_a = ebp; fl_b = ebx;
                if fl_a == fl_b { pc = 0x4F7A50; continue; }
                pc = 0x4F7953;
                continue;
            }
            0x4F7953 => {
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x24));
                ecx = ecx.wrapping_sub(self.m.r32(esp.wrapping_add(0x24)));
                fl_a = edx; fl_b = self.m.r32(esp.wrapping_add(0x20));
                edx = edx.wrapping_sub(self.m.r32(esp.wrapping_add(0x20)));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F7962);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x4F7962); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F7910, 0x4F7962);
                ecx = ebp;
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x24));
                ecx = ecx.wrapping_sub(self.m.r32(esp.wrapping_add(0x24)));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = eax;
                { let v = (self.m.r32(esp.wrapping_add(0x20)).wrapping_add(eax)); self.m.w32(esp.wrapping_add(0x20), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x20)); fl_b = addo;
                fl_a = ebx; fl_b = ebp;
                ebx = ebx.wrapping_sub(ebp);
                fl_c = (((ebx as i32) >> (16 - 1)) as u32) & 1;
                ebx = (((ebx as i32) >> (0x10 & 31)) as u32);
                fl_a = ebx; fl_b = 0;
                fl_c = (((ebp as i32) >> (16 - 1)) as u32) & 1;
                ebp = (((ebp as i32) >> (0x10 & 31)) as u32);
                fl_a = ebp; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = ebx & ebx; fl_b = 0;
                self.m.w32(esp.wrapping_add(8), (ebx));
                self.m.w32(esp.wrapping_add(0x24), (ebp));
                if fl_a == 0 { pc = 0x4F7A50; continue; }
                pc = 0x4F7991;
                continue;
            }
            0x4F7991 => {
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                pc = 0x4F7994;
                continue;
            }
            0x4F7994 => {
                ebx = self.m.r32(esp.wrapping_add(0x20));
                edx = self.m.r32(esi);
                fl_a = self.m.r32(esp.wrapping_add(8)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(8)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(8), v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(2);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x14));
                fl_c = (((ebx as i32) >> (16 - 1)) as u32) & 1;
                ebx = (((ebx as i32) >> (0x10 & 31)) as u32);
                fl_a = ebx; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F79AF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F79AF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F7910, 0x4F79AF);
                edx = self.m.r32(esi);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(2);
                ecx = ebx.wrapping_add(1);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x14));
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F79C5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F79C5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F7910, 0x4F79C5);
                ecx = self.m.r32(esp.wrapping_add(0x24));
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx.wrapping_sub(1);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                self.m.w32(esp.wrapping_add(0x18), (eax));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F79DC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F79DC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F7910, 0x4F79DC);
                ecx = self.m.r32(esp.wrapping_add(0x24));
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx.wrapping_add(2);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F79F3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F79F3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F7910, 0x4F79F3);
                ecx = self.m.r32(esp.wrapping_add(0xC));
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F7A03);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F7A03); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F7910, 0x4F7A03);
                ecx = self.m.r32(esp.wrapping_add(0x10));
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F7A13);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F7A13); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F7910, 0x4F7A13);
                edx = self.m.r32(esi);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_add(1);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x14));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F7A22);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F7A22); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F7910, 0x4F7A22);
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_add(1);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x1C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F7A35);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F7A35); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F7910, 0x4F7A35);
                eax = self.m.r32(esp.wrapping_add(0x18));
                let addo = eax;
                { let v = (self.m.r32(esp.wrapping_add(0x20)).wrapping_add(eax)); self.m.w32(esp.wrapping_add(0x20), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x20)); fl_b = addo;
                let addo = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x24)).wrapping_add(1)); self.m.w32(esp.wrapping_add(0x24), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x24)); fl_b = addo;
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(8)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4F7994; continue; }
                pc = 0x4F7A50;
                continue;
            }
            0x4F7A50 => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4f7a60 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f7a60(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F7A60, 0);
        let mut pc = 0x4F7A60u32;
        loop {
            match pc {
            0x4F7A60 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ebp.wrapping_add(0x10));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_add(0xC));
                eax = esi;
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = eax;
                eax = self.m.r32(ebp.wrapping_add(0x18));
                ecx = ecx ^ edx;
                fl_a = ecx; fl_b = 0;
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = ecx; fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F7B16; continue; }
                pc = 0x4F7A90;
                continue;
            }
            0x4F7A90 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x4F7AA4; continue; }
                pc = 0x4F7A94;
                continue;
            }
            0x4F7A94 => {
                fl_a = ebx; fl_b = 0x10000;
                ebx = ebx.wrapping_sub(0x10000);
                fl_a = self.m.r32(ebp.wrapping_add(0x18)); fl_b = 0x10000;
                { let v = (self.m.r32(ebp.wrapping_add(0x18)).wrapping_sub(0x10000)); self.m.w32(ebp.wrapping_add(0x18), v); }
                self.m.w32(ebp.wrapping_add(0x10), (ebx));
                pc = 0x4F7AA4;
                continue;
            }
            0x4F7AA4 => {
                fl_a = edi; fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4F7AB7; continue; }
                pc = 0x4F7AA8;
                continue;
            }
            0x4F7AA8 => {
                eax = self.m.r32(ebp.wrapping_add(0x18));
                self.m.w32(ebp.wrapping_add(0xC), (esi));
                self.m.w32(ebp.wrapping_add(0x14), (edi));
                self.m.w32(ebp.wrapping_add(0x10), (eax));
                self.m.w32(ebp.wrapping_add(0x18), (ebx));
                pc = 0x4F7AB7;
                continue;
            }
            0x4F7AB7 => {
                esi = self.m.r32(ebp.wrapping_add(8));
                ecx = ebp.wrapping_add(0x14);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp.wrapping_add(0x10);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebp.wrapping_add(0x18);
                ecx = ebp.wrapping_add(0xC);
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F7ACF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f7150(&mut r) { self.gen_bt.push(0x4F7ACF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F7A60, 0x4F7ACF);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x4F7ADE; continue; }
                pc = 0x4F7AD3;
                continue;
            }
            0x4F7AD3 => {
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
                esp = esp.wrapping_add(0x20);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F7ADE => {
                ebx = self.m.r32(ebp.wrapping_add(0x10));
                eax = self.m.r32(ebp.wrapping_add(0xC));
                edi = self.m.r32(ebp.wrapping_add(0x20));
                edx = self.m.r32(ebp.wrapping_add(0x18));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0x14));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F7AF4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f77c0(&mut r) { self.gen_bt.push(0x4F7AF4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F7A60, 0x4F7AF4);
                ecx = self.m.r32(ebp.wrapping_add(0x1C));
                edx = self.m.r32(ebp.wrapping_add(0xC));
                eax = self.m.r32(ebp.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebp.wrapping_add(0x18));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F7B08);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f75f0(&mut r) { self.gen_bt.push(0x4F7B08); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F7A60, 0x4F7B08);
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x20);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F7B16 => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x4F7B2C; continue; }
                pc = 0x4F7B1A;
                continue;
            }
            0x4F7B1A => {
                fl_a = edi; fl_b = 0x10000;
                edi = edi.wrapping_sub(0x10000);
                fl_a = esi; fl_b = 0x10000;
                esi = esi.wrapping_sub(0x10000);
                self.m.w32(ebp.wrapping_add(0xC), (edi));
                self.m.w32(ebp.wrapping_add(0x14), (esi));
                pc = 0x4F7B2C;
                continue;
            }
            0x4F7B2C => {
                eax = self.m.r32(ebp.wrapping_add(0x18));
                fl_a = ebx; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4F7B3F; continue; }
                pc = 0x4F7B33;
                continue;
            }
            0x4F7B33 => {
                self.m.w32(ebp.wrapping_add(0xC), (esi));
                self.m.w32(ebp.wrapping_add(0x14), (edi));
                self.m.w32(ebp.wrapping_add(0x10), (eax));
                self.m.w32(ebp.wrapping_add(0x18), (ebx));
                pc = 0x4F7B3F;
                continue;
            }
            0x4F7B3F => {
                esi = self.m.r32(ebp.wrapping_add(8));
                eax = ebp.wrapping_add(0x14);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebp.wrapping_add(0x18);
                ecx = ebp.wrapping_add(0xC);
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F7B57);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f7150(&mut r) { self.gen_bt.push(0x4F7B57); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F7A60, 0x4F7B57);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4F7AD3; continue; }
                pc = 0x4F7B5F;
                continue;
            }
            0x4F7B5F => {
                ebx = self.m.r32(ebp.wrapping_add(0x10));
                edx = self.m.r32(ebp.wrapping_add(0xC));
                edi = self.m.r32(ebp.wrapping_add(0x20));
                eax = self.m.r32(ebp.wrapping_add(0x18));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebp.wrapping_add(0x14));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F7B75);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f7910(&mut r) { self.gen_bt.push(0x4F7B75); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F7A60, 0x4F7B75);
                eax = self.m.r32(ebp.wrapping_add(0x1C));
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0x18));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F7B89);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f76d0(&mut r) { self.gen_bt.push(0x4F7B89); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F7A60, 0x4F7B89);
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
                esp = esp.wrapping_add(0x20);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4f7ba0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f7ba0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F7BA0, 0);
        let mut pc = 0x4F7BA0u32;
        loop {
            match pc {
            0x4F7BA0 => {
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                eax = self.m.r32(ecx.wrapping_add(0x1C));
                ecx = self.m.r32(ecx.wrapping_add(0x24));
                edx = self.m.r32(esp.wrapping_add(0x18));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                fl_a = edx & edx; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x14), (eax));
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                esi = 0x8AE160;
                self.m.w32(esp.wrapping_add(0x1C), (0));
                if (fl_a as i32) <= 0 { pc = 0x4F7CE8; continue; }
                pc = 0x4F7BD4;
                continue;
            }
            0x4F7BD4 => {
                ebx = edx.wrapping_mul(8).wrapping_sub(8);
                pc = 0x4F7BDB;
                continue;
            }
            0x4F7BDB => {
                ebp = self.m.r32(esp.wrapping_add(0x1C));
                edx = self.m.r32(esp.wrapping_add(0x24));
                edi = self.m.r32(ebx.wrapping_add(edx.wrapping_mul(1)));
                let addo = ebp;
                ebp = ebp.wrapping_add(ebp);
                fl_a = ebp; fl_b = addo;
                let addo = ebp;
                ebp = ebp.wrapping_add(ebp);
                fl_a = ebp; fl_b = addo;
                let addo = ebp;
                ebp = ebp.wrapping_add(ebp);
                fl_a = ebp; fl_b = addo;
                fl_a = edi; fl_b = eax;
                self.m.w32(esp.wrapping_add(0x18), (ebp));
                ebp = self.m.r32(edx.wrapping_add(ebp.wrapping_mul(1)));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F7BFF; continue; }
                pc = 0x4F7BF7;
                continue;
            }
            0x4F7BF7 => {
                fl_a = ebp; fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F7CCC; continue; }
                pc = 0x4F7BFF;
                continue;
            }
            0x4F7BFF => {
                fl_a = edi; fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4F7C0B; continue; }
                pc = 0x4F7C03;
                continue;
            }
            0x4F7C03 => {
                fl_a = ebp; fl_b = ecx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x4F7CCC; continue; }
                pc = 0x4F7C0B;
                continue;
            }
            0x4F7C0B => {
                fl_a = edi; fl_b = eax;
                ecx = self.m.r32(esp.wrapping_add(0x18));
                ebx = self.m.r32(ebx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(4));
                edx = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(4));
                self.m.w32(esp.wrapping_add(0x18), (edx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F7C54; continue; }
                pc = 0x4F7C1F;
                continue;
            }
            0x4F7C1F => {
                ecx = ebp;
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F7C2C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x4F7C2C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F7BA0, 0x4F7C2C);
                edx = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x4F7C30;
                continue;
            }
            0x4F7C30 => {
                ecx = eax;
                eax = self.m.r32(esp.wrapping_add(0x18));
                self.m.w32(esi, (edx));
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ecx = self.m.r32(esp.wrapping_add(0x10));
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi, (eax));
                eax = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x4F7C76;
                continue;
            }
            0x4F7C54 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                fl_a = edi; fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4F7C6F; continue; }
                pc = 0x4F7C5C;
                continue;
            }
            0x4F7C5C => {
                eax = ebp;
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F7C69);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x4F7C69); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F7BA0, 0x4F7C69);
                edx = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x4F7C30;
                continue;
            }
            0x4F7C6F => {
                self.m.w32(esi, (edi));
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                self.m.w32(esi, (ebx));
                pc = 0x4F7C76;
                continue;
            }
            0x4F7C76 => {
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                fl_a = ebp; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F7C92; continue; }
                pc = 0x4F7C7D;
                continue;
            }
            0x4F7C7D => {
                fl_a = edi; fl_b = ebp;
                edi = edi.wrapping_sub(ebp);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F7C88);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x4F7C88); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F7BA0, 0x4F7C88);
                edx = eax;
                eax = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(esi, (eax));
                pc = 0x4F7CA9;
                continue;
            }
            0x4F7C92 => {
                fl_a = ebp; fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4F7CCC; continue; }
                pc = 0x4F7C96;
                continue;
            }
            0x4F7C96 => {
                fl_a = edi; fl_b = ebp;
                edi = edi.wrapping_sub(ebp);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = ecx; fl_b = ebp;
                ecx = ecx.wrapping_sub(ebp);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F7CA1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x4F7CA1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F7BA0, 0x4F7CA1);
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edx = eax;
                self.m.w32(esi, (ecx));
                pc = 0x4F7CA9;
                continue;
            }
            0x4F7CA9 => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                eax = ebx;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                ecx = self.m.r32(esp.wrapping_add(0x10));
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                self.m.w32(esi, (eax));
                eax = self.m.r32(esp.wrapping_add(0x14));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                pc = 0x4F7CCC;
                continue;
            }
            0x4F7CCC => {
                edx = self.m.r32(esp.wrapping_add(0x1C));
                ebx = edx.wrapping_mul(8);
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = self.m.r32(esp.wrapping_add(0x28));
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F7BDB; continue; }
                pc = 0x4F7CE8;
                continue;
            }
            0x4F7CE8 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = eax; fl_b = 0x8AE160;
                eax = eax.wrapping_sub(0x8AE160);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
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

    /// WA 0x4f7d00 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f7d00(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F7D00, 0);
        let mut pc = 0x4F7D00u32;
        loop {
            match pc {
            0x4F7D00 => {
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                eax = self.m.r32(ecx.wrapping_add(0x20));
                ecx = self.m.r32(ecx.wrapping_add(0x28));
                edx = self.m.r32(esp.wrapping_add(0x14));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                fl_a = edx & edx; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x14), (eax));
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                esi = 0x8AE058;
                self.m.w32(esp.wrapping_add(0x1C), (0));
                if (fl_a as i32) <= 0 { pc = 0x4F7E76; continue; }
                pc = 0x4F7D34;
                continue;
            }
            0x4F7D34 => {
                ebx = edx.wrapping_mul(8).wrapping_sub(8);
                pc = 0x4F7D3B;
                continue;
            }
            0x4F7D3B => {
                edx = self.m.r32(esp.wrapping_add(0x1C));
                edi = self.m.r32(ebx.wrapping_add(0x8AE164));
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                ebp = self.m.r32(edx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x8AE164));
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                fl_a = edi; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F7D5E; continue; }
                pc = 0x4F7D56;
                continue;
            }
            0x4F7D56 => {
                fl_a = ebp; fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F7E5A; continue; }
                pc = 0x4F7D5E;
                continue;
            }
            0x4F7D5E => {
                fl_a = edi; fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4F7D6A; continue; }
                pc = 0x4F7D62;
                continue;
            }
            0x4F7D62 => {
                fl_a = ebp; fl_b = ecx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x4F7E5A; continue; }
                pc = 0x4F7D6A;
                continue;
            }
            0x4F7D6A => {
                fl_a = edi; fl_b = eax;
                edx = self.m.r32(edx.wrapping_add(0x8AE160));
                ebx = self.m.r32(ebx.wrapping_add(0x8AE160));
                self.m.w32(esp.wrapping_add(0x18), (edx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F7DAF; continue; }
                pc = 0x4F7D7E;
                continue;
            }
            0x4F7D7E => {
                ecx = ebp;
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F7D8B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x4F7D8B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F7D00, 0x4F7D8B);
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edx = eax;
                eax = self.m.r32(esp.wrapping_add(0x18));
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi, (eax));
                eax = self.m.r32(esp.wrapping_add(0x14));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                self.m.w32(esi, (eax));
                pc = 0x4F7DED;
                continue;
            }
            0x4F7DAF => {
                fl_a = edi; fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4F7DE6; continue; }
                pc = 0x4F7DB3;
                continue;
            }
            0x4F7DB3 => {
                edx = ebp;
                fl_a = edx; fl_b = edi;
                edx = edx.wrapping_sub(edi);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F7DC0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x4F7DC0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F7D00, 0x4F7DC0);
                ecx = eax;
                eax = self.m.r32(esp.wrapping_add(0x18));
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi, (eax));
                eax = self.m.r32(esp.wrapping_add(0x14));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(esp.wrapping_add(0x10));
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                self.m.w32(esi, (edx));
                ecx = edx;
                pc = 0x4F7DED;
                continue;
            }
            0x4F7DE6 => {
                self.m.w32(esi, (ebx));
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                self.m.w32(esi, (edi));
                pc = 0x4F7DED;
                continue;
            }
            0x4F7DED => {
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                fl_a = ebp; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F7E22; continue; }
                pc = 0x4F7DF4;
                continue;
            }
            0x4F7DF4 => {
                fl_a = edi; fl_b = ebp;
                edi = edi.wrapping_sub(ebp);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F7DFF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x4F7DFF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F7D00, 0x4F7DFF);
                ecx = self.m.r32(esp.wrapping_add(0x18));
                edx = eax;
                eax = ebx;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                ecx = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(esi, (eax));
                eax = self.m.r32(esp.wrapping_add(0x14));
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                self.m.w32(esi, (eax));
                pc = 0x4F7E54;
                continue;
            }
            0x4F7E22 => {
                fl_a = ebp; fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4F7E5A; continue; }
                pc = 0x4F7E26;
                continue;
            }
            0x4F7E26 => {
                fl_a = edi; fl_b = ebp;
                edi = edi.wrapping_sub(ebp);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = ecx; fl_b = ebp;
                ecx = ecx.wrapping_sub(ebp);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F7E31);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x4F7E31); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F7D00, 0x4F7E31);
                ecx = self.m.r32(esp.wrapping_add(0x18));
                edx = eax;
                eax = ebx;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi, (eax));
                eax = self.m.r32(esp.wrapping_add(0x10));
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                self.m.w32(esi, (eax));
                ecx = eax;
                eax = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x4F7E54;
                continue;
            }
            0x4F7E54 => {
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                pc = 0x4F7E5A;
                continue;
            }
            0x4F7E5A => {
                edx = self.m.r32(esp.wrapping_add(0x1C));
                ebx = edx.wrapping_mul(8);
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = self.m.r32(esp.wrapping_add(0x24));
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F7D3B; continue; }
                pc = 0x4F7E76;
                continue;
            }
            0x4F7E76 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = eax; fl_b = 0x8AE058;
                eax = eax.wrapping_sub(0x8AE058);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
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

    /// WA 0x4f7e90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f7e90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F7E90, 0);
        let mut pc = 0x4F7E90u32;
        loop {
            match pc {
            0x4F7E90 => {
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x18));
                eax = self.m.r32(ebx.wrapping_add(0x20));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebx.wrapping_add(0x28));
                self.m.w32(0x8AE15C, (eax));
                eax = self.m.r32(esp.wrapping_add(0x20));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(0x8AE158, (esi));
                self.m.w32(esp.wrapping_add(0x18), (edi));
                if (fl_a as i32) <= 0 { pc = 0x4F7FD3; continue; }
                pc = 0x4F7EBD;
                continue;
            }
            0x4F7EBD => {
                eax = eax.wrapping_mul(8).wrapping_sub(8);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x4F7ED0;
                continue;
            }
            0x4F7ED0 => {
                edx = self.m.r32(eax.wrapping_add(0x8AE05C));
                ebp = edi.wrapping_mul(8);
                ebx = self.m.r32(ebp.wrapping_add(0x8AE05C));
                ecx = ebx.wrapping_add(0x7FFF);
                esi = edx.wrapping_add(0x7FFF);
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                fl_c = (((esi as i32) >> (16 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (0x10 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                fl_a = ecx; fl_b = esi;
                self.m.w32(esp.wrapping_add(0x10), (edx));
                if fl_a == fl_b { pc = 0x4F7FB0; continue; }
                pc = 0x4F7F01;
                continue;
            }
            0x4F7F01 => {
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4F7F28; continue; }
                pc = 0x4F7F03;
                continue;
            }
            0x4F7F03 => {
                edi = self.m.r32(eax.wrapping_add(0x8AE058));
                eax = self.m.r32(ebp.wrapping_add(0x8AE058));
                ebp = ecx;
                ecx = esi;
                esi = ebp;
                ebp = ebx;
                ebx = edx;
                edx = ebp;
                self.m.w32(esp.wrapping_add(0x10), (ebp));
                ebp = ecx.wrapping_mul(2).wrapping_add(0x8AD858);
                pc = 0x4F7F3B;
                continue;
            }
            0x4F7F28 => {
                edi = self.m.r32(ebp.wrapping_add(0x8AE058));
                eax = self.m.r32(eax.wrapping_add(0x8AE058));
                ebp = ecx.wrapping_mul(2).wrapping_add(0x8AD058);
                pc = 0x4F7F3B;
                continue;
            }
            0x4F7F3B => {
                fl_a = ecx; fl_b = self.m.r32(0x8AE158);
                self.m.w32(esp.wrapping_add(0x18), (ebp));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F7F51; continue; }
                pc = 0x4F7F4B;
                continue;
            }
            0x4F7F4B => {
                self.m.w32(0x8AE158, (ecx));
                pc = 0x4F7F51;
                continue;
            }
            0x4F7F51 => {
                fl_a = esi; fl_b = self.m.r32(0x8AE15C);
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4F7F5F; continue; }
                pc = 0x4F7F59;
                continue;
            }
            0x4F7F59 => {
                self.m.w32(0x8AE15C, (esi));
                pc = 0x4F7F5F;
                continue;
            }
            0x4F7F5F => {
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                ebp = edx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = ebp; fl_b = ebx;
                ebp = ebp.wrapping_sub(ebx);
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ebp as i32 as i64; if d == 0 { return Err(Gap::Insn(0x4F7F66)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                edx = eax;
                eax = ecx;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                let addo = 0x8000;
                eax = eax.wrapping_add(0x8000);
                fl_a = eax; fl_b = addo;
                eax = eax.wrapping_mul(edx);
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                eax = esi;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x10));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x10)));
                ebx = esi;
                let addo = 0x8000;
                eax = eax.wrapping_add(0x8000);
                fl_a = eax; fl_b = addo;
                eax = eax.wrapping_mul(edx);
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                let addo = self.m.r32(esp.wrapping_add(0x14));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x14)));
                fl_a = eax; fl_b = addo;
                fl_a = ebx; fl_b = ecx;
                ebx = ebx.wrapping_sub(ecx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ebx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x4F7F97)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                ecx = self.m.r32(esp.wrapping_add(0x18));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x8000;
                edi = edi.wrapping_add(0x8000);
                fl_a = edi; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F7FAC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3400(&mut r) { self.gen_bt.push(0x4F7FAC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F7E90, 0x4F7FAC);
                edi = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x4F7FB0;
                continue;
            }
            0x4F7FB0 => {
                eax = edi.wrapping_mul(8);
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x28));
                self.m.w32(esp.wrapping_add(0x1C), (edi));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F7ED0; continue; }
                pc = 0x4F7FC8;
                continue;
            }
            0x4F7FC8 => {
                ebx = self.m.r32(esp.wrapping_add(0x24));
                esi = self.m.r32(0x8AE158);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x4F7FD3;
                continue;
            }
            0x4F7FD3 => {
                fl_a = esi; fl_b = self.m.r32(0x8AE15C);
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F8018; continue; }
                pc = 0x4F7FDB;
                continue;
            }
            0x4F7FDB => {
                pc = 0x4F7FE0;
                continue;
            }
            0x4F7FE0 => {
                eax = (((self.m.r16(esi.wrapping_mul(2).wrapping_add(0x8AD858)) as u32) as u16 as i16 as i32) as u32);
                ecx = (((self.m.r16(esi.wrapping_mul(2).wrapping_add(0x8AD058)) as u32) as u16 as i16 as i32) as u32);
                fl_a = eax; fl_b = ecx;
                if fl_a == fl_b { pc = 0x4F800D; continue; }
                pc = 0x4F7FF4;
                continue;
            }
            0x4F7FF4 => {
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4F7FFC; continue; }
                pc = 0x4F7FF6;
                continue;
            }
            0x4F7FF6 => {
                edx = eax;
                eax = ecx;
                ecx = edx;
                pc = 0x4F7FFC;
                continue;
            }
            0x4F7FFC => {
                edi = self.m.r32(esp.wrapping_add(0x28));
                edx = self.m.r32(ebx);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(4));
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F800D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F800D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F7E90, 0x4F800D);
                pc = 0x4F800D;
                continue;
            }
            0x4F800D => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = self.m.r32(0x8AE15C);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F7FE0; continue; }
                pc = 0x4F8018;
                continue;
            }
            0x4F8018 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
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

}
