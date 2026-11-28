//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x540130 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_540130(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x540130, 0);
        let mut pc = 0x540130u32;
        loop {
            match pc {
            0x540130 => {
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = 0x20;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x540183; continue; }
                pc = 0x54013C;
                continue;
            }
            0x54013C => {
                eax = self.m.r32(esi);
                edx = eax;
                fl_c = (((eax as i32) >> (24 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x18 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                ecx = eax;
                eax = self.m.r32(ebx.wrapping_add(0x24));
                edi = (self.m.r8(eax) as u32);
                edx = edx & 0xFFFFFF;
                fl_a = edx; fl_b = 0;
                fl_a = ecx; fl_b = edi;
                if fl_a >= fl_b { pc = 0x540183; continue; }
                pc = 0x540155;
                continue;
            }
            0x540155 => {
                edi = (((self.m.r8(eax.wrapping_add(0xD9DD)) as u32) as u8 as i8 as i32) as u32);
                fl_a = ecx; fl_b = edi;
                if fl_a == fl_b { pc = 0x540183; continue; }
                pc = 0x540160;
                continue;
            }
            0x540160 => {
                eax = ecx;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                eax = !eax;
                eax = eax & edi;
                fl_a = eax; fl_b = 0;
                fl_a = (((self.m.r8(eax.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x7E12)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x540183; continue; }
                pc = 0x540174;
                continue;
            }
            0x540174 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(4), (edx));
                self.m.w32(esi, (ecx));
                eax = 0x77;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x540183 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0xC;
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

    /// WA 0x540190 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_540190(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x540190, 0);
        let mut pc = 0x540190u32;
        loop {
            match pc {
            0x540190 => {
                eax = self.m.r32(ecx.wrapping_add(0x5E0));
                edx = self.m.r32(ecx.wrapping_add(0x77A4));
                let addo = 0xA0;
                eax = eax.wrapping_add(0xA0);
                fl_a = eax; fl_b = addo;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                let addo = 0x3000000;
                edx = edx.wrapping_add(0x3000000);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5401B0; continue; }
                pc = 0x5401AE;
                continue;
            }
            0x5401AE => {
                eax = edx;
                pc = 0x5401B0;
                continue;
            }
            0x5401B0 => {
                edx = self.m.r32(ecx.wrapping_add(0x24));
                self.m.w32(ecx.wrapping_add(0x77A8), (eax));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x11F;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5401DC; continue; }
                pc = 0x5401C5;
                continue;
            }
            0x5401C5 => {
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = 0x28;
                eax = eax.wrapping_add(0x28);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x8000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5401DC; continue; }
                pc = 0x5401D2;
                continue;
            }
            0x5401D2 => {
                self.m.w32(ecx.wrapping_add(0x77A8), (0x7FD70000));
                pc = 0x5401DC;
                continue;
            }
            0x5401DC => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5401e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5401e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5401E0, 0);
        let mut pc = 0x5401E0u32;
        loop {
            match pc {
            0x5401E0 => {
                eax = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B748; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(ebx.wrapping_add(8), (eax));
                self.m.w32(ebx.wrapping_add(0xC), (eax));
                self.m.w32(ebx, (eax));
                self.m.w32(ebx.wrapping_add(4), (eax));
                eax = 0x1E;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebx.wrapping_add(0x18), (eax));
                self.m.w32(ebx.wrapping_add(0x1C), (eax));
                eax = 0x1C;
                edi = 0;
                fl_a = 0; fl_b = 0;
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebx.wrapping_add(0x28), (edi));
                self.m.w32(ebx.wrapping_add(0x10), (2));
                self.m.w32(ebx.wrapping_add(0x14), (2));
                self.m.w32(ebx.wrapping_add(0x20), (eax));
                self.m.w32(ebx.wrapping_add(0x24), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54023A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x54023A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5401E0, 0x54023A);
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x540245);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x540245); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5401E0, 0x540245);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x1C), (esi));
                fl_a = esi; fl_b = edi;
                self.m.w32(esp.wrapping_add(0x14), (edi));
                if fl_a == fl_b { pc = 0x540276; continue; }
                pc = 0x540254;
                continue;
            }
            0x540254 => {
                eax = self.m.r32(ebx.wrapping_add(0x20));
                edi = self.m.r32(ebx.wrapping_add(0x24));
                let addo = 2;
                eax = eax.wrapping_add(2);
                fl_a = eax; fl_b = addo;
                let addo = 2;
                edi = edi.wrapping_add(2);
                fl_a = edi; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 8;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54026B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x54026B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5401E0, 0x54026B);
                self.m.w32(esi, (0x664144));
                self.m.w32(ebx.wrapping_add(0x2C), (esi));
                pc = 0x540279;
                continue;
            }
            0x540276 => {
                self.m.w32(ebx.wrapping_add(0x2C), (edi));
                pc = 0x540279;
                continue;
            }
            0x540279 => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebx;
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

    /// WA 0x540290 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_540290(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x540290, 0);
        let mut pc = 0x540290u32;
        loop {
            match pc {
            0x540290 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x18));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esp.wrapping_add(0x18));
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x5402B0; continue; }
                pc = 0x5402A6;
                continue;
            }
            0x5402A6 => {
                self.m.w32(esp.wrapping_add(0x18), (0));
                pc = 0x5402BF;
                continue;
            }
            0x5402B0 => {
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5402BF; continue; }
                pc = 0x5402B7;
                continue;
            }
            0x5402B7 => {
                self.m.w32(esp.wrapping_add(0x18), (0x10000));
                pc = 0x5402BF;
                continue;
            }
            0x5402BF => {
                eax = self.m.r32(edi.wrapping_add(0x20));
                { let p = (eax as i32 as i64) * (self.m.r32(esp.wrapping_add(0x18)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ecx = eax;
                eax = self.m.r32(edi.wrapping_add(0x24));
                ecx = (ecx >> 16) | (edx.wrapping_shl(16));
                fl_a = ecx; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (self.m.r32(esp.wrapping_add(0x18)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                ecx = ecx & 0xFFFFFFFE;
                fl_a = ecx; fl_b = 0;
                eax = eax & 0xFFFFFFFE;
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = ecx; fl_b = self.m.r32(edi);
                self.m.w32(ebx, (ecx));
                self.m.w32(esi, (eax));
                if fl_a != fl_b { pc = 0x540320; continue; }
                pc = 0x5402EB;
                continue;
            }
            0x5402EB => {
                fl_a = eax; fl_b = self.m.r32(edi.wrapping_add(4));
                if fl_a != fl_b { pc = 0x540320; continue; }
                pc = 0x5402F0;
                continue;
            }
            0x5402F0 => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                fl_a = edx; fl_b = self.m.r32(edi.wrapping_add(0x28));
                if fl_a != fl_b { pc = 0x540320; continue; }
                pc = 0x5402F9;
                continue;
            }
            0x5402F9 => {
                edx = self.m.r32(esp.wrapping_add(0x20));
                fl_a = edx; fl_b = self.m.r32(edi.wrapping_add(0xC));
                if fl_a != fl_b { pc = 0x540320; continue; }
                pc = 0x540302;
                continue;
            }
            0x540302 => {
                fl_a = ebp; fl_b = self.m.r32(edi.wrapping_add(8));
                if fl_a != fl_b { pc = 0x540320; continue; }
                pc = 0x540307;
                continue;
            }
            0x540307 => {
                eax = self.m.r32(edi);
                let addo = 2;
                eax = eax.wrapping_add(2);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebx, (eax));
                eax = self.m.r32(edi.wrapping_add(4));
                let addo = 2;
                eax = eax.wrapping_add(2);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi, (eax));
                eax = self.m.r32(edi.wrapping_add(0x2C));
                esi = self.m.r32(esp);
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
            0x540320 => {
                edx = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(edi.wrapping_add(4), (eax));
                let addo = 2;
                eax = eax.wrapping_add(2);
                fl_a = eax; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi, (ecx));
                let addo = 2;
                ecx = ecx.wrapping_add(2);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esi, (eax));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebx, (ecx));
                eax = ecx;
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x540343);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f66e0(&mut r) { self.gen_bt.push(0x540343); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x540290, 0x540343);
                eax = self.m.r32(ebx);
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x540359);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f67f0(&mut r) { self.gen_bt.push(0x540359); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x540290, 0x540359);
                edx = self.m.r32(edi.wrapping_add(0x2C));
                eax = self.m.r32(esi);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                edx = 1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54036F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f68a0(&mut r) { self.gen_bt.push(0x54036F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x540290, 0x54036F);
                ecx = self.m.r32(ebx);
                edx = self.m.r32(edi.wrapping_add(0x2C));
                eax = self.m.r32(esi);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                edx = 1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x540389);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f68a0(&mut r) { self.gen_bt.push(0x540389); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x540290, 0x540389);
                eax = self.m.r32(esi);
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebx);
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5403A3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f67f0(&mut r) { self.gen_bt.push(0x5403A3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x540290, 0x5403A3);
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5403B3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5403B3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x540290, 0x5403B3);
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                eax = self.m.r32(ebx);
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x14));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5403C7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5403C7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x540290, 0x5403C7);
                edx = self.m.r32(esi);
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x14));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5403DB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5403DB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x540290, 0x5403DB);
                eax = self.m.r32(esi);
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                edx = self.m.r32(ecx);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebx);
                edx = self.m.r32(edx.wrapping_add(0x14));
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5403F3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5403F3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x540290, 0x5403F3);
                eax = self.m.r32(edi.wrapping_add(0x24));
                fl_a = eax; fl_b = self.m.r32(esi);
                eax = eax.wrapping_sub(self.m.r32(esi));
                ebx = self.m.r32(ebx);
                let addo = 2;
                eax = eax.wrapping_add(2);
                fl_a = eax; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(edi.wrapping_add(0x14));
                eax = eax.wrapping_add(self.m.r32(edi.wrapping_add(0x14)));
                fl_a = eax; fl_b = addo;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi.wrapping_add(0x20));
                esi = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                let addo = 2;
                eax = eax.wrapping_add(2);
                fl_a = eax; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(edi.wrapping_add(0x10));
                eax = eax.wrapping_add(self.m.r32(edi.wrapping_add(0x10)));
                fl_a = eax; fl_b = addo;
                ecx = ebx.wrapping_sub(2);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x24));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x540431);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6910(&mut r) { self.gen_bt.push(0x540431); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x540290, 0x540431);
                eax = self.m.r32(edi.wrapping_add(0x2C));
                esi = self.m.r32(esp);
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
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x540440 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_540440(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x540440, 0);
        let mut pc = 0x540440u32;
        loop {
            match pc {
            0x540440 => {
                eax = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B748; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x14));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 2;
                self.m.w32(ebx.wrapping_add(0x18), (eax));
                self.m.w32(ebx.wrapping_add(0x1C), (eax));
                eax = self.m.r32(esp.wrapping_add(0x1C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebx.wrapping_add(0x30), (eax));
                eax = 0x1C;
                ebp = 0;
                fl_a = 0; fl_b = 0;
                edi = 0x1E;
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebx.wrapping_add(0x20), (edi));
                self.m.w32(ebx.wrapping_add(0x24), (edi));
                self.m.w32(ebx.wrapping_add(0x14), (8));
                self.m.w32(ebx.wrapping_add(0xC), (ecx));
                self.m.w32(ebx.wrapping_add(0x10), (edx));
                self.m.w32(ebx.wrapping_add(0x28), (eax));
                self.m.w32(ebx.wrapping_add(0x2C), (eax));
                self.m.w32(ebx.wrapping_add(8), (ebp));
                self.m.w32(ebx, (ebp));
                self.m.w32(ebx.wrapping_add(4), (ebp));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5404A3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5404A3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x540440, 0x5404A3);
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5404AE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5404AE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x540440, 0x5404AE);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x20), (esi));
                fl_a = esi; fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x18), (ebp));
                if fl_a == fl_b { pc = 0x5404D5; continue; }
                pc = 0x5404BD;
                continue;
            }
            0x5404BD => {
                { let v = 0xE2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi.wrapping_sub(0x16);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5404CA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x5404CA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x540440, 0x5404CA);
                self.m.w32(esi, (0x664144));
                self.m.w32(ebx.wrapping_add(0x34), (esi));
                pc = 0x5404D8;
                continue;
            }
            0x5404D5 => {
                self.m.w32(ebx.wrapping_add(0x34), (ebp));
                pc = 0x5404D8;
                continue;
            }
            0x5404D8 => {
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
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5404f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5404f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5404F0, 0);
        let mut pc = 0x5404F0u32;
        loop {
            match pc {
            0x5404F0 => {
                edx = self.m.r32(esp.wrapping_add(4));
                fl_a = edx & edx; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0xC));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                if fl_a != 0 { pc = 0x540509; continue; }
                pc = 0x540501;
                continue;
            }
            0x540501 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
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
            0x540509 => {
                fl_a = edx; fl_b = self.m.r32(edi.wrapping_add(8));
                if fl_a != fl_b { pc = 0x540520; continue; }
                pc = 0x54050E;
                continue;
            }
            0x54050E => {
                eax = self.m.r32(edi);
                ecx = self.m.r32(edi.wrapping_add(4));
                self.m.w32(ebx, (eax));
                eax = self.m.r32(edi.wrapping_add(0x34));
                self.m.w32(esi, (ecx));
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
            0x540520 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edi.wrapping_add(0x14)); fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x540550; continue; }
                pc = 0x540529;
                continue;
            }
            0x540529 => {
                pc = 0x540530;
                continue;
            }
            0x540530 => {
                ebp = 1;
                ebp = ebp.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = ebp; fl_b = 0;
                fl_a = edx & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x540548; continue; }
                pc = 0x54053B;
                continue;
            }
            0x54053B => {
                ebp = self.m.r32(edi.wrapping_add(0x30));
                fl_a = self.m.r32(ebp.wrapping_add(ecx.wrapping_mul(8))); fl_b = 0;
                if fl_a == fl_b { pc = 0x540548; continue; }
                pc = 0x540545;
                continue;
            }
            0x540545 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                pc = 0x540548;
                continue;
            }
            0x540548 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(edi.wrapping_add(0x14));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x540530; continue; }
                pc = 0x540550;
                continue;
            }
            0x540550 => {
                edx = self.m.r32(edi.wrapping_add(0x28));
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                edx = edx.wrapping_mul(eax);
                eax = edx.wrapping_add(2);
                edx = self.m.r32(edi.wrapping_add(0x10));
                let addo = 2;
                ecx = ecx.wrapping_add(2);
                fl_a = ecx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi, (ecx));
                self.m.w32(edi.wrapping_add(4), (ecx));
                ecx = self.m.r32(edi.wrapping_add(0x34));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebx, (eax));
                self.m.w32(edi, (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x540579);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f66e0(&mut r) { self.gen_bt.push(0x540579); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5404F0, 0x540579);
                eax = self.m.r32(edi.wrapping_add(0xC));
                ecx = self.m.r32(edi.wrapping_add(0x34));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebx);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x540592);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f67f0(&mut r) { self.gen_bt.push(0x540592); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5404F0, 0x540592);
                edx = self.m.r32(edi.wrapping_add(0xC));
                eax = self.m.r32(esi);
                ecx = self.m.r32(edi.wrapping_add(0x34));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5405AB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f68a0(&mut r) { self.gen_bt.push(0x5405AB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5404F0, 0x5405AB);
                edx = self.m.r32(edi.wrapping_add(0xC));
                ecx = self.m.r32(ebx);
                eax = self.m.r32(esi);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(edi.wrapping_add(0x34));
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                edx = 1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5405C8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f68a0(&mut r) { self.gen_bt.push(0x5405C8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5404F0, 0x5405C8);
                eax = self.m.r32(edi.wrapping_add(0xC));
                ecx = self.m.r32(esi);
                edx = self.m.r32(edi.wrapping_add(0x34));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebx);
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                edx = 1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5405E5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f67f0(&mut r) { self.gen_bt.push(0x5405E5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5404F0, 0x5405E5);
                ecx = self.m.r32(edi.wrapping_add(0x34));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5405F5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5405F5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5404F0, 0x5405F5);
                ecx = self.m.r32(edi.wrapping_add(0x34));
                edx = self.m.r32(ebx);
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x14));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x540609);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x540609); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5404F0, 0x540609);
                eax = self.m.r32(esi);
                ecx = self.m.r32(edi.wrapping_add(0x34));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x14));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54061D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54061D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5404F0, 0x54061D);
                edx = self.m.r32(esi);
                ecx = self.m.r32(edi.wrapping_add(0x34));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x14));
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebx);
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x540635);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x540635); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5404F0, 0x540635);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edi.wrapping_add(0x14)); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54068C; continue; }
                pc = 0x54063E;
                continue;
            }
            0x54063E => {
                edx = 1;
                ecx = ebx;
                edx = edx.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = edx; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x10)) & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x540684; continue; }
                pc = 0x54064D;
                continue;
            }
            0x54064D => {
                eax = self.m.r32(edi.wrapping_add(0x30));
                fl_a = self.m.r32(eax.wrapping_add(ebx.wrapping_mul(8))); fl_b = 0;
                ecx = eax.wrapping_add(ebx.wrapping_mul(8));
                if fl_a == fl_b { pc = 0x540684; continue; }
                pc = 0x540659;
                continue;
            }
            0x540659 => {
                edx = self.m.r32(edi.wrapping_add(0x1C));
                ecx = self.m.r32(ecx);
                eax = self.m.r32(edi.wrapping_add(0x28));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(edi.wrapping_add(0x34));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(edi.wrapping_add(0x18));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(edi.wrapping_add(0x2C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = eax.wrapping_mul(ebp);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x540681);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6910(&mut r) { self.gen_bt.push(0x540681); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5404F0, 0x540681);
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                pc = 0x540684;
                continue;
            }
            0x540684 => {
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = self.m.r32(edi.wrapping_add(0x14));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x54063E; continue; }
                pc = 0x54068C;
                continue;
            }
            0x54068C => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(edi.wrapping_add(8), (eax));
                eax = self.m.r32(edi.wrapping_add(0x34));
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

    /// WA 0x5406a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5406a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5406A0, 0);
        let mut pc = 0x5406A0u32;
        loop {
            match pc {
            0x5406A0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = 0x30; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5406AC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5406AC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5406A0, 0x5406AC);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax, (ecx));
                self.m.w32(eax.wrapping_add(4), (ecx));
                self.m.w32(eax.wrapping_add(8), (ecx));
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                ecx = esi;
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                let addo = esi;
                ecx = ecx.wrapping_add(esi);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                ecx = ecx & 0x800000FF;
                fl_a = ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x5406D5; continue; }
                pc = 0x5406CD;
                continue;
            }
            0x5406CD => {
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                ecx = ecx | 0xFFFFFF00;
                fl_a = ecx; fl_b = 0;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = 0;
                pc = 0x5406D5;
                continue;
            }
            0x5406D5 => {
                edx = self.m.r32(ebx.wrapping_add(ecx.wrapping_mul(4)));
                self.m.w32(eax, (edx));
                edx = self.m.r32(esp.wrapping_add(0xC));
                self.m.w32(eax.wrapping_add(4), (edi));
                self.m.w32(eax.wrapping_add(8), (esi));
                self.m.w32(eax.wrapping_add(0xC), (edx));
                self.m.w32(ebx.wrapping_add(ecx.wrapping_mul(4)), (eax));
                eax = 1;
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

    /// WA 0x540700 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_540700(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x540700, 0);
        let mut pc = 0x540700u32;
        loop {
            match pc {
            0x540700 => {
                eax = esi;
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                ecx = eax;
                ecx = ecx & 0x800000FF;
                fl_a = ecx; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                if (fl_a as i32) >= 0 { pc = 0x540720; continue; }
                pc = 0x540718;
                continue;
            }
            0x540718 => {
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                ecx = ecx | 0xFFFFFF00;
                fl_a = ecx; fl_b = 0;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = 0;
                pc = 0x540720;
                continue;
            }
            0x540720 => {
                eax = self.m.r32(ebx.wrapping_add(ecx.wrapping_mul(4)));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x540742; continue; }
                pc = 0x540729;
                continue;
            }
            0x540729 => {
                pc = 0x540730;
                continue;
            }
            0x540730 => {
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = edi;
                if fl_a != fl_b { pc = 0x54073A; continue; }
                pc = 0x540735;
                continue;
            }
            0x540735 => {
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = esi;
                if fl_a == fl_b { pc = 0x540748; continue; }
                pc = 0x54073A;
                continue;
            }
            0x54073A => {
                edx = eax;
                eax = self.m.r32(eax);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x540730; continue; }
                pc = 0x540742;
                continue;
            }
            0x540742 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x540748 => {
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x540762; continue; }
                pc = 0x54074C;
                continue;
            }
            0x54074C => {
                ecx = self.m.r32(eax);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edx, (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x540756);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x540756); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x540700, 0x540756);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x540762 => {
                edx = self.m.r32(eax);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebx.wrapping_add(ecx.wrapping_mul(4)), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54076D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x54076D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x540700, 0x54076D);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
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

    /// WA 0x540780 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_540780(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x540780, 0);
        let mut pc = 0x540780u32;
        loop {
            match pc {
            0x540780 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x3B0)); fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5407C6; continue; }
                pc = 0x54078B;
                continue;
            }
            0x54078B => {
                ecx = esi.wrapping_add(0x48);
                pc = 0x540790;
                continue;
            }
            0x540790 => {
                fl_a = self.m.r32(ecx.wrapping_sub(0x18)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5407B8; continue; }
                pc = 0x540796;
                continue;
            }
            0x540796 => {
                eax = self.m.r32(ecx.wrapping_sub(8));
                let addo = self.m.r32(ecx);
                eax = eax.wrapping_add(self.m.r32(ecx));
                fl_a = eax; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x10), (eax));
                eax = self.m.r32(ecx.wrapping_sub(4));
                let addo = self.m.r32(ecx.wrapping_add(4));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(4)));
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x18), (1));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x14), (eax));
                pc = 0x5407B8;
                continue;
            }
            0x5407B8 => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                let addo = 0x38;
                ecx = ecx.wrapping_add(0x38);
                fl_a = ecx; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(esi.wrapping_add(0x3B0));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x540790; continue; }
                pc = 0x5407C6;
                continue;
            }
            0x5407C6 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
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

    /// WA 0x5407d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5407d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5407D0, 0);
        let mut pc = 0x5407D0u32;
        loop {
            match pc {
            0x5407D0 => {
                ecx = self.m.r32(eax.wrapping_add(0x1C));
                fl_a = edx; fl_b = ecx;
                self.m.w32(eax.wrapping_add(0x10), (edx));
                self.m.w32(eax.wrapping_add(0x14), (esi));
                self.m.w32(eax.wrapping_add(0x18), (1));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5407E7; continue; }
                pc = 0x5407E4;
                continue;
            }
            0x5407E4 => {
                self.m.w32(eax.wrapping_add(0x10), (ecx));
                pc = 0x5407E7;
                continue;
            }
            0x5407E7 => {
                ecx = self.m.r32(eax.wrapping_add(0x20));
                fl_a = esi; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5407F1; continue; }
                pc = 0x5407EE;
                continue;
            }
            0x5407EE => {
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                pc = 0x5407F1;
                continue;
            }
            0x5407F1 => {
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0x10)); fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5407FC; continue; }
                pc = 0x5407F9;
                continue;
            }
            0x5407F9 => {
                self.m.w32(eax.wrapping_add(0x10), (ecx));
                pc = 0x5407FC;
                continue;
            }
            0x5407FC => {
                ecx = self.m.r32(eax.wrapping_add(0x28));
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x540807; continue; }
                pc = 0x540804;
                continue;
            }
            0x540804 => {
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                pc = 0x540807;
                continue;
            }
            0x540807 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x540810 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_540810(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x540810, 0);
        let mut pc = 0x540810u32;
        loop {
            match pc {
            0x540810 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebx.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebx.wrapping_add(0x10));
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x540824);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5408b0(&mut r) { self.gen_bt.push(0x540824); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x540810, 0x540824);
                ecx = eax;
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x540832; continue; }
                pc = 0x54082A;
                continue;
            }
            0x54082A => {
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
            0x540832 => {
                eax = ecx.wrapping_mul(8);
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                esi = ebx.wrapping_add(eax.wrapping_mul(8));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esi.wrapping_add(0x60));
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x540892; continue; }
                pc = 0x540846;
                continue;
            }
            0x540846 => {
                edx = self.m.r32(esi.wrapping_add(0x40));
                eax = self.m.r32(esi.wrapping_add(0x48));
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 5;
                eax = eax.wrapping_sub(5);
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = edi;
                edi = self.m.r32(esp.wrapping_add(0x14));
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 3;
                eax = eax.wrapping_sub(3);
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = edi as i32 as i64; if d == 0 { return Err(Gap::Insn(0x540864)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x54086E; continue; }
                pc = 0x54086A;
                continue;
            }
            0x54086A => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x54087A;
                continue;
            }
            0x54086E => {
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54087A; continue; }
                pc = 0x540875;
                continue;
            }
            0x540875 => {
                eax = 0x10000;
                pc = 0x54087A;
                continue;
            }
            0x54087A => {
                self.m.w32(ebp, (eax));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0x58), (0xFFFFFFFF));
                eax = ecx;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebx.wrapping_add(0x2C), (ecx));
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x540892 => {
                ecx = self.m.r32(esi.wrapping_add(0x30));
                edx = self.m.r32(esp.wrapping_add(0x18));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(edx, (ecx));
                eax = 1;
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

    /// WA 0x5408b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5408b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5408B0, 0);
        let mut pc = 0x5408B0u32;
        loop {
            match pc {
            0x5408B0 => {
                eax = self.m.r32(ecx.wrapping_add(0x2C));
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5408E4; continue; }
                pc = 0x5408B7;
                continue;
            }
            0x5408B7 => {
                edx = self.m.r32(ecx.wrapping_add(0x3B0));
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5408E1; continue; }
                pc = 0x5408C1;
                continue;
            }
            0x5408C1 => {
                let addo = 0x44;
                ecx = ecx.wrapping_add(0x44);
                fl_a = ecx; fl_b = addo;
                pc = 0x5408C4;
                continue;
            }
            0x5408C4 => {
                fl_a = edi; fl_b = self.m.r32(ecx.wrapping_sub(4));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5408D7; continue; }
                pc = 0x5408C9;
                continue;
            }
            0x5408C9 => {
                fl_a = esi; fl_b = self.m.r32(ecx);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5408D7; continue; }
                pc = 0x5408CD;
                continue;
            }
            0x5408CD => {
                fl_a = edi; fl_b = self.m.r32(ecx.wrapping_add(4));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5408D7; continue; }
                pc = 0x5408D2;
                continue;
            }
            0x5408D2 => {
                fl_a = esi; fl_b = self.m.r32(ecx.wrapping_add(8));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5408E4; continue; }
                pc = 0x5408D7;
                continue;
            }
            0x5408D7 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 0x38;
                ecx = ecx.wrapping_add(0x38);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5408C4; continue; }
                pc = 0x5408E1;
                continue;
            }
            0x5408E1 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5408E4;
                continue;
            }
            0x5408E4 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5408f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5408f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5408F0, 0);
        let mut pc = 0x5408F0u32;
        loop {
            match pc {
            0x5408F0 => {
                fl_a = self.m.r32(esi.wrapping_add(0x3B0)); fl_b = 0x10;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x10));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x54090E; continue; }
                pc = 0x540906;
                continue;
            }
            0x540906 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x1C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x54090E => {
                ecx = self.m.r32(esi.wrapping_add(4));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x28));
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x24);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x540929);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x540929); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5408F0, 0x540929);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x540906; continue; }
                pc = 0x54092D;
                continue;
            }
            0x54092D => {
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x540941; continue; }
                pc = 0x540934;
                continue;
            }
            0x540934 => {
                eax = self.m.r32(esp.wrapping_add(0x20));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                pc = 0x540941;
                continue;
            }
            0x540941 => {
                eax = self.m.r32(esi.wrapping_add(0x3B0));
                edx = self.m.r32(esp.wrapping_add(0x10));
                ecx = eax.wrapping_mul(8);
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                self.m.w32(esi.wrapping_add(ecx.wrapping_mul(8)).wrapping_add(0x30), (edx));
                eax = self.m.r32(esi.wrapping_add(0x3B0));
                edx = self.m.r32(esp.wrapping_add(0x14));
                ecx = eax.wrapping_mul(8);
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                self.m.w32(esi.wrapping_add(ecx.wrapping_mul(8)).wrapping_add(0x34), (edx));
                eax = self.m.r32(esi.wrapping_add(0x3B0));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                ecx = eax.wrapping_mul(8);
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                self.m.w32(esi.wrapping_add(ecx.wrapping_mul(8)), (edi));
                eax = self.m.r32(esi.wrapping_add(0x3B0));
                edx = eax.wrapping_mul(8);
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                self.m.w32(esi.wrapping_add(edx.wrapping_mul(8)).wrapping_add(0x3C), (ebx));
                eax = self.m.r32(esi.wrapping_add(0x3B0));
                edx = eax.wrapping_mul(8);
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                ecx = edi.wrapping_sub(3);
                self.m.w32(esi.wrapping_add(edx.wrapping_mul(8)).wrapping_add(0x40), (ecx));
                eax = self.m.r32(esi.wrapping_add(0x3B0));
                ecx = eax.wrapping_mul(8);
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                self.m.w32(esi.wrapping_add(ecx.wrapping_mul(8)).wrapping_add(0x44), (ebx));
                edx = self.m.r32(esp.wrapping_add(0x20));
                eax = self.m.r32(esi.wrapping_add(0x3B0));
                ecx = edx.wrapping_add(edi.wrapping_mul(1)).wrapping_add(1);
                edx = eax.wrapping_mul(8);
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                self.m.w32(esi.wrapping_add(edx.wrapping_mul(8)).wrapping_add(0x48), (ecx));
                eax = self.m.r32(esp.wrapping_add(0x18));
                ecx = eax.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(1);
                eax = self.m.r32(esi.wrapping_add(0x3B0));
                edx = eax.wrapping_mul(8);
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                self.m.w32(esi.wrapping_add(edx.wrapping_mul(8)).wrapping_add(0x4C), (ecx));
                eax = self.m.r32(esi.wrapping_add(0x3B0));
                ecx = eax.wrapping_mul(8);
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                self.m.w32(esi.wrapping_add(ecx.wrapping_mul(8)).wrapping_add(0x50), (0x10));
                eax = self.m.r32(esi.wrapping_add(0x3B0));
                edx = eax.wrapping_mul(8);
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                self.m.w32(esi.wrapping_add(edx.wrapping_mul(8)).wrapping_add(0x54), (0xF));
                eax = self.m.r32(esi.wrapping_add(0x3B0));
                edx = eax.wrapping_mul(8);
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                ecx = ecx | 0xFFFFFFFF;
                fl_a = ecx; fl_b = 0;
                self.m.w32(esi.wrapping_add(edx.wrapping_mul(8)).wrapping_add(0x58), (ecx));
                eax = self.m.r32(esi.wrapping_add(0x3B0));
                edx = eax.wrapping_mul(8);
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                self.m.w32(esi.wrapping_add(edx.wrapping_mul(8)).wrapping_add(0x5C), (ecx));
                eax = self.m.r32(esi.wrapping_add(0x3B0));
                ecx = eax.wrapping_mul(8);
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_a = ebp & ebp; fl_b = 0;
                self.m.w32(esi.wrapping_add(ecx.wrapping_mul(8)).wrapping_add(0x60), (ebp));
                if fl_a == 0 { pc = 0x540AEF; continue; }
                pc = 0x540A68;
                continue;
            }
            0x540A68 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x14));
                ecx = self.m.r32(esp.wrapping_add(0x20));
                edx = ecx.wrapping_add(edi.wrapping_mul(1)).wrapping_add(1);
                ecx = self.m.r32(esi.wrapping_add(0x3B0));
                ebp = ecx.wrapping_mul(8);
                fl_a = ebp; fl_b = ecx;
                ebp = ebp.wrapping_sub(ecx);
                self.m.w32(esi.wrapping_add(ebp.wrapping_mul(8)).wrapping_add(0x40), (edx));
                ecx = self.m.r32(esi.wrapping_add(0x3B0));
                ebp = ecx.wrapping_mul(8);
                fl_a = ebp; fl_b = ecx;
                ebp = ebp.wrapping_sub(ecx);
                edx = ebx.wrapping_add(1);
                self.m.w32(esi.wrapping_add(ebp.wrapping_mul(8)).wrapping_add(0x44), (edx));
                ecx = self.m.r32(esi.wrapping_add(0x3B0));
                edx = ecx.wrapping_mul(8);
                fl_a = edx; fl_b = ecx;
                edx = edx.wrapping_sub(ecx);
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(edx.wrapping_mul(8)).wrapping_add(0x40));
                eax = eax.wrapping_sub(self.m.r32(esi.wrapping_add(edx.wrapping_mul(8)).wrapping_add(0x40)));
                ecx = esi.wrapping_add(edx.wrapping_mul(8));
                let addo = self.m.r32(esp.wrapping_add(0x20));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x20)));
                fl_a = eax; fl_b = addo;
                eax = eax.wrapping_add(edi.wrapping_mul(1)).wrapping_sub(4);
                self.m.w32(ecx.wrapping_add(0x48), (eax));
                eax = self.m.r32(esi.wrapping_add(0x3B0));
                ecx = self.m.r32(esp.wrapping_add(0x18));
                edx = eax.wrapping_mul(8);
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                let addo = ebx;
                ecx = ecx.wrapping_add(ebx);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esi.wrapping_add(edx.wrapping_mul(8)).wrapping_add(0x4C), (ecx));
                eax = self.m.r32(esi.wrapping_add(0x3B0));
                edx = self.m.r32(esp.wrapping_add(0x24));
                ecx = eax.wrapping_mul(8);
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                self.m.w32(esi.wrapping_add(ecx.wrapping_mul(8)).wrapping_add(0x64), (edx));
                pc = 0x540AEF;
                continue;
            }
            0x540AEF => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x3B0)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x3B0), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x3B0)); fl_b = addo;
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

    /// WA 0x540b00 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_540b00(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x540B00, 0);
        let mut pc = 0x540B00u32;
        loop {
            match pc {
            0x540B00 => {
                fl_a = esp; fl_b = 0x24;
                esp = esp.wrapping_sub(0x24);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edi.wrapping_add(0x3B0)); fl_b = eax;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x540B27; continue; }
                pc = 0x540B10;
                continue;
            }
            0x540B10 => {
                ecx = edi.wrapping_add(0x5C);
                pc = 0x540B13;
                continue;
            }
            0x540B13 => {
                self.m.w32(ecx, (0));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 0x38;
                ecx = ecx.wrapping_add(0x38);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(edi.wrapping_add(0x3B0));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x540B13; continue; }
                pc = 0x540B27;
                continue;
            }
            0x540B27 => {
                fl_a = self.m.r32(edi.wrapping_add(0x18)); fl_b = 0;
                if fl_a == fl_b { pc = 0x540B7B; continue; }
                pc = 0x540B2D;
                continue;
            }
            0x540B2D => {
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = ecx & ecx; fl_b = 0;
                esi = self.m.r32(edi.wrapping_add(0x14));
                ebx = self.m.r32(edi.wrapping_add(0x10));
                if fl_a != 0 { pc = 0x540B68; continue; }
                pc = 0x540B3A;
                continue;
            }
            0x540B3A => {
                edx = self.m.r32(edi.wrapping_add(0x3B0));
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x540B7B; continue; }
                pc = 0x540B44;
                continue;
            }
            0x540B44 => {
                eax = edi.wrapping_add(0x44);
                pc = 0x540B47;
                continue;
            }
            0x540B47 => {
                fl_a = ebx; fl_b = self.m.r32(eax.wrapping_sub(4));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x540B5A; continue; }
                pc = 0x540B4C;
                continue;
            }
            0x540B4C => {
                fl_a = esi; fl_b = self.m.r32(eax);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x540B5A; continue; }
                pc = 0x540B50;
                continue;
            }
            0x540B50 => {
                fl_a = ebx; fl_b = self.m.r32(eax.wrapping_add(4));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x540B5A; continue; }
                pc = 0x540B55;
                continue;
            }
            0x540B55 => {
                fl_a = esi; fl_b = self.m.r32(eax.wrapping_add(8));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x540B66; continue; }
                pc = 0x540B5A;
                continue;
            }
            0x540B5A => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 0x38;
                eax = eax.wrapping_add(0x38);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x540B47; continue; }
                pc = 0x540B64;
                continue;
            }
            0x540B64 => {
                pc = 0x540B7B;
                continue;
            }
            0x540B66 => {
                fl_a = ecx & ecx; fl_b = 0;
                pc = 0x540B68;
                continue;
            }
            0x540B68 => {
                if (fl_a as i32) < 0 { pc = 0x540B7B; continue; }
                pc = 0x540B6A;
                continue;
            }
            0x540B6A => {
                eax = ecx.wrapping_mul(8);
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                self.m.w32(edi.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x5C), (1));
                pc = 0x540B7B;
                continue;
            }
            0x540B7B => {
                fl_a = self.m.r32(edi.wrapping_add(0x3B0)); fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (0));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x540DD6; continue; }
                pc = 0x540B90;
                continue;
            }
            0x540B90 => {
                esi = edi.wrapping_add(0x54);
                pc = 0x540B93;
                continue;
            }
            0x540B93 => {
                eax = self.m.r32(esi.wrapping_add(8));
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = eax;
                if fl_a == fl_b { pc = 0x540DBC; continue; }
                pc = 0x540B9F;
                continue;
            }
            0x540B9F => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x540BA7; continue; }
                pc = 0x540BA3;
                continue;
            }
            0x540BA3 => {
                eax = self.m.r32(esi);
                pc = 0x540BAA;
                continue;
            }
            0x540BA7 => {
                eax = self.m.r32(esi.wrapping_sub(4));
                pc = 0x540BAA;
                continue;
            }
            0x540BAA => {
                ecx = self.m.r32(edi.wrapping_add(4));
                edx = self.m.r32(ecx);
                ebx = esp.wrapping_add(0x2C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = esp.wrapping_add(0x2C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esi.wrapping_sub(0x20));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esi.wrapping_sub(0x18));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esi.wrapping_sub(0x1C));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(edi);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x1C));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x540BCE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x540BCE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x540B00, 0x540BCE);
                fl_a = self.m.r32(esi.wrapping_add(8)); fl_b = 0;
                ecx = self.m.r32(edi);
                edx = self.m.r32(ecx.wrapping_add(0x14));
                self.m.w32(esp.wrapping_add(0x28), (edx));
                eax = self.m.r32(ecx.wrapping_add(0x18));
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                if fl_a != fl_b { pc = 0x540D54; continue; }
                pc = 0x540BE8;
                continue;
            }
            0x540BE8 => {
                edx = self.m.r32(edi.wrapping_add(8));
                ebp = self.m.r32(esi.wrapping_sub(0xC));
                ebx = self.m.r32(esi.wrapping_sub(0x14));
                fl_a = ebx; fl_b = ebp;
                eax = self.m.r32(esi.wrapping_sub(8));
                self.m.w32(esp.wrapping_add(0x14), (edx));
                edx = self.m.r32(esi.wrapping_sub(0x10));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                self.m.w32(esp.wrapping_add(0x24), (ebp));
                self.m.w32(esp.wrapping_add(0xC), (edx));
                self.m.w32(esp.wrapping_add(0x1C), (ebp));
                self.m.w32(esp.wrapping_add(0x20), (ebx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x540C5B; continue; }
                pc = 0x540C13;
                continue;
            }
            0x540C13 => {
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0x20));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x540C5B; continue; }
                pc = 0x540C18;
                continue;
            }
            0x540C18 => {
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0x28));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x540C5B; continue; }
                pc = 0x540C1D;
                continue;
            }
            0x540C1D => {
                fl_a = ebx; fl_b = self.m.r32(ecx.wrapping_add(0x24));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x540C5B; continue; }
                pc = 0x540C22;
                continue;
            }
            0x540C22 => {
                eax = self.m.r32(ecx.wrapping_add(0x1C));
                fl_a = ebp; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x540C5B; continue; }
                pc = 0x540C29;
                continue;
            }
            0x540C29 => {
                fl_a = ebx; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x540C31; continue; }
                pc = 0x540C2D;
                continue;
            }
            0x540C2D => {
                self.m.w32(esp.wrapping_add(0x20), (eax));
                pc = 0x540C31;
                continue;
            }
            0x540C31 => {
                eax = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = ebp; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x540C3C; continue; }
                pc = 0x540C38;
                continue;
            }
            0x540C38 => {
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                pc = 0x540C3C;
                continue;
            }
            0x540C3C => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(4));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x24));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x2C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x540C57);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x540C57); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x540B00, 0x540C57);
                edx = self.m.r32(esp.wrapping_add(0xC));
                pc = 0x540C5B;
                continue;
            }
            0x540C5B => {
                fl_a = ebx; fl_b = ebp;
                ecx = self.m.r32(edi);
                self.m.w32(esp.wrapping_add(0x20), (ebp));
                self.m.w32(esp.wrapping_add(0x1C), (ebx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x540CB5; continue; }
                pc = 0x540C69;
                continue;
            }
            0x540C69 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0x20));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x540CB5; continue; }
                pc = 0x540C72;
                continue;
            }
            0x540C72 => {
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0x28));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x540CB5; continue; }
                pc = 0x540C77;
                continue;
            }
            0x540C77 => {
                fl_a = ebx; fl_b = self.m.r32(ecx.wrapping_add(0x24));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x540CB5; continue; }
                pc = 0x540C7C;
                continue;
            }
            0x540C7C => {
                eax = self.m.r32(ecx.wrapping_add(0x1C));
                fl_a = ebp; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x540CB5; continue; }
                pc = 0x540C83;
                continue;
            }
            0x540C83 => {
                fl_a = ebx; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x540C8B; continue; }
                pc = 0x540C87;
                continue;
            }
            0x540C87 => {
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                pc = 0x540C8B;
                continue;
            }
            0x540C8B => {
                eax = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = ebp; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x540C96; continue; }
                pc = 0x540C92;
                continue;
            }
            0x540C92 => {
                self.m.w32(esp.wrapping_add(0x20), (eax));
                pc = 0x540C96;
                continue;
            }
            0x540C96 => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(4));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x28));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x28));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x540CB1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x540CB1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x540B00, 0x540CB1);
                edx = self.m.r32(esp.wrapping_add(0xC));
                pc = 0x540CB5;
                continue;
            }
            0x540CB5 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                ecx = self.m.r32(edi);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = edx; fl_b = eax;
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                self.m.w32(esp.wrapping_add(0x20), (edx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x540D0C; continue; }
                pc = 0x540CCA;
                continue;
            }
            0x540CCA => {
                fl_a = ebx; fl_b = self.m.r32(ecx.wrapping_add(0x1C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x540D0C; continue; }
                pc = 0x540CCF;
                continue;
            }
            0x540CCF => {
                fl_a = ebx; fl_b = self.m.r32(ecx.wrapping_add(0x24));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x540D0C; continue; }
                pc = 0x540CD4;
                continue;
            }
            0x540CD4 => {
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0x28));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x540D08; continue; }
                pc = 0x540CD9;
                continue;
            }
            0x540CD9 => {
                ebp = self.m.r32(ecx.wrapping_add(0x20));
                fl_a = eax; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x540D08; continue; }
                pc = 0x540CE0;
                continue;
            }
            0x540CE0 => {
                fl_a = edx; fl_b = ebp;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x540CE8; continue; }
                pc = 0x540CE4;
                continue;
            }
            0x540CE4 => {
                self.m.w32(esp.wrapping_add(0x20), (ebp));
                pc = 0x540CE8;
                continue;
            }
            0x540CE8 => {
                edx = self.m.r32(ecx.wrapping_add(0x28));
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x540CF1; continue; }
                pc = 0x540CEF;
                continue;
            }
            0x540CEF => {
                eax = edx;
                pc = 0x540CF1;
                continue;
            }
            0x540CF1 => {
                ebp = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(8));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x28));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x540D04);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x540D04); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x540B00, 0x540D04);
                edx = self.m.r32(esp.wrapping_add(0xC));
                pc = 0x540D08;
                continue;
            }
            0x540D08 => {
                ebp = self.m.r32(esp.wrapping_add(0x24));
                pc = 0x540D0C;
                continue;
            }
            0x540D0C => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = edx; fl_b = eax;
                ecx = self.m.r32(edi);
                self.m.w32(esp.wrapping_add(0x24), (edx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x540D54; continue; }
                pc = 0x540D1A;
                continue;
            }
            0x540D1A => {
                fl_a = ebp; fl_b = self.m.r32(ecx.wrapping_add(0x1C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x540D54; continue; }
                pc = 0x540D1F;
                continue;
            }
            0x540D1F => {
                fl_a = ebp; fl_b = self.m.r32(ecx.wrapping_add(0x24));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x540D54; continue; }
                pc = 0x540D24;
                continue;
            }
            0x540D24 => {
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0x28));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x540D54; continue; }
                pc = 0x540D29;
                continue;
            }
            0x540D29 => {
                ebx = self.m.r32(ecx.wrapping_add(0x20));
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x540D54; continue; }
                pc = 0x540D30;
                continue;
            }
            0x540D30 => {
                fl_a = edx; fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x540D38; continue; }
                pc = 0x540D34;
                continue;
            }
            0x540D34 => {
                self.m.w32(esp.wrapping_add(0x24), (ebx));
                pc = 0x540D38;
                continue;
            }
            0x540D38 => {
                edx = self.m.r32(ecx.wrapping_add(0x28));
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x540D41; continue; }
                pc = 0x540D3F;
                continue;
            }
            0x540D3F => {
                eax = edx;
                pc = 0x540D41;
                continue;
            }
            0x540D41 => {
                ebx = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x2C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x540D54);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x540D54); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x540B00, 0x540D54);
                pc = 0x540D54;
                continue;
            }
            0x540D54 => {
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x540DBC; continue; }
                pc = 0x540D5A;
                continue;
            }
            0x540D5A => {
                eax = self.m.r32(edi.wrapping_add(8));
                ecx = self.m.r32(esi.wrapping_sub(8));
                edx = self.m.r32(esi.wrapping_sub(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_sub(0xC));
                fl_a = ecx; fl_b = 2;
                ecx = ecx.wrapping_sub(2);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_sub(0x14));
                let addo = 3;
                edx = edx.wrapping_add(3);
                fl_a = edx; fl_b = addo;
                let addo = 3;
                ecx = ecx.wrapping_add(3);
                fl_a = ecx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(edi);
                fl_a = eax; fl_b = 2;
                eax = eax.wrapping_sub(2);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x540D80);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f66e0(&mut r) { self.gen_bt.push(0x540D80); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x540B00, 0x540D80);
                edx = self.m.r32(esi.wrapping_add(0x10));
                eax = self.m.r32(esi.wrapping_sub(8));
                ecx = self.m.r32(esi.wrapping_sub(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0xC));
                fl_a = eax; fl_b = 2;
                eax = eax.wrapping_sub(2);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x30));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_a = eax; fl_b = 0xA;
                eax = eax.wrapping_sub(0xA);
                { let p = (eax as i32 as i64) * (self.m.r32(edx) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(3);
                ecx = self.m.r32(esi.wrapping_sub(0x10));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(esi.wrapping_sub(0x14));
                let addo = 3;
                ecx = ecx.wrapping_add(3);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(edi);
                let addo = 3;
                edx = edx.wrapping_add(3);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x540DBC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f66e0(&mut r) { self.gen_bt.push(0x540DBC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x540B00, 0x540DBC);
                pc = 0x540DBC;
                continue;
            }
            0x540DBC => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 0x38;
                esi = esi.wrapping_add(0x38);
                fl_a = esi; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(edi.wrapping_add(0x3B0));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x540B93; continue; }
                pc = 0x540DD6;
                continue;
            }
            0x540DD6 => {
                fl_a = self.m.r32(edi.wrapping_add(0x3B0)); fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (0));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x540F85; continue; }
                pc = 0x540DEB;
                continue;
            }
            0x540DEB => {
                edx = edi.wrapping_add(0x48);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                pc = 0x540DF2;
                continue;
            }
            0x540DF2 => {
                eax = self.m.r32(edx.wrapping_add(0x14));
                fl_a = self.m.r32(edx.wrapping_add(0x10)); fl_b = eax;
                if fl_a == fl_b { pc = 0x540F67; continue; }
                pc = 0x540DFE;
                continue;
            }
            0x540DFE => {
                fl_a = eax; fl_b = 1;
                if fl_a != fl_b { pc = 0x540F61; continue; }
                pc = 0x540E07;
                continue;
            }
            0x540E07 => {
                ecx = self.m.r32(edx.wrapping_add(4));
                ebp = self.m.r32(edx);
                esi = self.m.r32(edx.wrapping_sub(8));
                fl_a = esi; fl_b = ebp;
                eax = self.m.r32(edi.wrapping_add(0xC));
                ebx = self.m.r32(edx.wrapping_sub(4));
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                ecx = self.m.r32(edi);
                self.m.w32(esp.wrapping_add(0x14), (eax));
                self.m.w32(esp.wrapping_add(0x24), (ebp));
                self.m.w32(esp.wrapping_add(0x20), (esi));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x540E6F; continue; }
                pc = 0x540E2B;
                continue;
            }
            0x540E2B => {
                fl_a = ebx; fl_b = self.m.r32(ecx.wrapping_add(0x20));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x540E6F; continue; }
                pc = 0x540E30;
                continue;
            }
            0x540E30 => {
                fl_a = ebx; fl_b = self.m.r32(ecx.wrapping_add(0x28));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x540E6F; continue; }
                pc = 0x540E35;
                continue;
            }
            0x540E35 => {
                fl_a = esi; fl_b = self.m.r32(ecx.wrapping_add(0x24));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x540E6F; continue; }
                pc = 0x540E3A;
                continue;
            }
            0x540E3A => {
                eax = self.m.r32(ecx.wrapping_add(0x1C));
                fl_a = ebp; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x540E6F; continue; }
                pc = 0x540E41;
                continue;
            }
            0x540E41 => {
                fl_a = esi; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x540E49; continue; }
                pc = 0x540E45;
                continue;
            }
            0x540E45 => {
                self.m.w32(esp.wrapping_add(0x20), (eax));
                pc = 0x540E49;
                continue;
            }
            0x540E49 => {
                eax = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = ebp; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x540E54; continue; }
                pc = 0x540E50;
                continue;
            }
            0x540E50 => {
                self.m.w32(esp.wrapping_add(0x24), (eax));
                pc = 0x540E54;
                continue;
            }
            0x540E54 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(4));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x28));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x2C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x540E6B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x540E6B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x540B00, 0x540E6B);
                edx = self.m.r32(esp.wrapping_add(0xC));
                pc = 0x540E6F;
                continue;
            }
            0x540E6F => {
                fl_a = esi; fl_b = ebp;
                ecx = self.m.r32(edi);
                self.m.w32(esp.wrapping_add(0x24), (ebp));
                self.m.w32(esp.wrapping_add(0x20), (esi));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x540EC9; continue; }
                pc = 0x540E7D;
                continue;
            }
            0x540E7D => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0x20));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x540EC9; continue; }
                pc = 0x540E86;
                continue;
            }
            0x540E86 => {
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0x28));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x540EC9; continue; }
                pc = 0x540E8B;
                continue;
            }
            0x540E8B => {
                fl_a = esi; fl_b = self.m.r32(ecx.wrapping_add(0x24));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x540EC9; continue; }
                pc = 0x540E90;
                continue;
            }
            0x540E90 => {
                eax = self.m.r32(ecx.wrapping_add(0x1C));
                fl_a = ebp; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x540EC9; continue; }
                pc = 0x540E97;
                continue;
            }
            0x540E97 => {
                fl_a = esi; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x540E9F; continue; }
                pc = 0x540E9B;
                continue;
            }
            0x540E9B => {
                self.m.w32(esp.wrapping_add(0x20), (eax));
                pc = 0x540E9F;
                continue;
            }
            0x540E9F => {
                eax = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = ebp; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x540EAA; continue; }
                pc = 0x540EA6;
                continue;
            }
            0x540EA6 => {
                self.m.w32(esp.wrapping_add(0x24), (eax));
                pc = 0x540EAA;
                continue;
            }
            0x540EAA => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(4));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x2C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x2C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x540EC5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x540EC5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x540B00, 0x540EC5);
                edx = self.m.r32(esp.wrapping_add(0xC));
                pc = 0x540EC9;
                continue;
            }
            0x540EC9 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                ecx = self.m.r32(edi);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = ebx; fl_b = eax;
                self.m.w32(esp.wrapping_add(0x20), (eax));
                self.m.w32(esp.wrapping_add(0x24), (ebx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x540F1B; continue; }
                pc = 0x540EDE;
                continue;
            }
            0x540EDE => {
                fl_a = esi; fl_b = self.m.r32(ecx.wrapping_add(0x1C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x540F1B; continue; }
                pc = 0x540EE3;
                continue;
            }
            0x540EE3 => {
                fl_a = esi; fl_b = self.m.r32(ecx.wrapping_add(0x24));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x540F1B; continue; }
                pc = 0x540EE8;
                continue;
            }
            0x540EE8 => {
                fl_a = ebx; fl_b = self.m.r32(ecx.wrapping_add(0x28));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x540F17; continue; }
                pc = 0x540EED;
                continue;
            }
            0x540EED => {
                edx = self.m.r32(ecx.wrapping_add(0x20));
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x540F17; continue; }
                pc = 0x540EF4;
                continue;
            }
            0x540EF4 => {
                fl_a = ebx; fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x540EFC; continue; }
                pc = 0x540EF8;
                continue;
            }
            0x540EF8 => {
                self.m.w32(esp.wrapping_add(0x24), (edx));
                pc = 0x540EFC;
                continue;
            }
            0x540EFC => {
                edx = self.m.r32(ecx.wrapping_add(0x28));
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x540F05; continue; }
                pc = 0x540F03;
                continue;
            }
            0x540F03 => {
                eax = edx;
                pc = 0x540F05;
                continue;
            }
            0x540F05 => {
                { let v = self.m.r32(esp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x2C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x540F17);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x540F17); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x540B00, 0x540F17);
                pc = 0x540F17;
                continue;
            }
            0x540F17 => {
                edx = self.m.r32(esp.wrapping_add(0xC));
                pc = 0x540F1B;
                continue;
            }
            0x540F1B => {
                eax = self.m.r32(esp.wrapping_add(0x20));
                fl_a = ebx; fl_b = eax;
                ecx = self.m.r32(edi);
                self.m.w32(esp.wrapping_add(0x24), (ebx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x540F61; continue; }
                pc = 0x540F29;
                continue;
            }
            0x540F29 => {
                fl_a = ebp; fl_b = self.m.r32(ecx.wrapping_add(0x1C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x540F61; continue; }
                pc = 0x540F2E;
                continue;
            }
            0x540F2E => {
                fl_a = ebp; fl_b = self.m.r32(ecx.wrapping_add(0x24));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x540F61; continue; }
                pc = 0x540F33;
                continue;
            }
            0x540F33 => {
                fl_a = ebx; fl_b = self.m.r32(ecx.wrapping_add(0x28));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x540F61; continue; }
                pc = 0x540F38;
                continue;
            }
            0x540F38 => {
                esi = self.m.r32(ecx.wrapping_add(0x20));
                fl_a = eax; fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x540F61; continue; }
                pc = 0x540F3F;
                continue;
            }
            0x540F3F => {
                fl_a = ebx; fl_b = esi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x540F45; continue; }
                pc = 0x540F43;
                continue;
            }
            0x540F43 => {
                esi = ebx;
                pc = 0x540F45;
                continue;
            }
            0x540F45 => {
                edx = self.m.r32(ecx.wrapping_add(0x28));
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x540F4E; continue; }
                pc = 0x540F4C;
                continue;
            }
            0x540F4C => {
                eax = edx;
                pc = 0x540F4E;
                continue;
            }
            0x540F4E => {
                ebx = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(ecx);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x540F5D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x540F5D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x540B00, 0x540F5D);
                edx = self.m.r32(esp.wrapping_add(0xC));
                pc = 0x540F61;
                continue;
            }
            0x540F61 => {
                ecx = self.m.r32(edx.wrapping_add(0x14));
                self.m.w32(edx.wrapping_add(0x10), (ecx));
                pc = 0x540F67;
                continue;
            }
            0x540F67 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 0x38;
                edx = edx.wrapping_add(0x38);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(edi.wrapping_add(0x3B0));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                self.m.w32(esp.wrapping_add(0xC), (edx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x540DF2; continue; }
                pc = 0x540F85;
                continue;
            }
            0x540F85 => {
                eax = self.m.r32(edi);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x24;
                esp = esp.wrapping_add(0x24);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x540fa0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_540fa0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x540FA0, 0);
        let mut pc = 0x540FA0u32;
        loop {
            match pc {
            0x540FA0 => {
                esp = esp.wrapping_add(0x24);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x541020 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_541020(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x541020, 0);
        let mut pc = 0x541020u32;
        loop {
            match pc {
            0x541020 => {
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x541060 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_541060(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x541060, 0);
        let mut pc = 0x541060u32;
        loop {
            match pc {
            0x541060 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                eax = edi.wrapping_add(3);
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                let addo = 0x20;
                eax = eax.wrapping_add(0x20);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(4), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x541076);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x541076); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x541060, 0x541076);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                ebx = eax;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x541082);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x541082); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x541060, 0x541082);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x18), (edi));
                self.m.w32(esi.wrapping_add(0x14), (edi));
                self.m.w32(esi.wrapping_add(0x10), (edi));
                self.m.w32(esi.wrapping_add(0xC), (edi));
                self.m.w32(esi.wrapping_add(8), (edi));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi, (ebx));
                eax = esi;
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

    /// WA 0x5410b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5410b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5410B0, 0);
        let mut pc = 0x5410B0u32;
        loop {
            match pc {
            0x5410B0 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x14)); fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x5410C6; continue; }
                pc = 0x5410B7;
                continue;
            }
            0x5410B7 => {
                eax = self.m.r32(ecx.wrapping_add(0x14));
                eax = self.m.r32(eax);
                self.m.w32(edx, (eax));
                esi = self.m.r32(ecx.wrapping_add(0x14));
                let addo = 8;
                esi = esi.wrapping_add(8);
                fl_a = esi; fl_b = addo;
                if fl_a != 0 { pc = 0x5410CC; continue; }
                pc = 0x5410C6;
                continue;
            }
            0x5410C6 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5410CC => {
                fl_a = eax; fl_b = 0x40C;
                if fl_a > fl_b { pc = 0x5410C6; continue; }
                pc = 0x5410D3;
                continue;
            }
            0x5410D3 => {
                let addo = 0xFFFFFFFC;
                eax = eax.wrapping_add(0xFFFFFFFC);
                fl_a = eax; fl_b = addo;
                self.m.w32(edx, (eax));
                if fl_a == 0 { pc = 0x5410EC; continue; }
                pc = 0x5410DA;
                continue;
            }
            0x5410DA => {
                edx = self.m.r32(esp.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi.wrapping_add(4);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5410E9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5410E9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5410B0, 0x5410E9);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x5410EC;
                continue;
            }
            0x5410EC => {
                eax = self.m.r32(esi);
                ecx = self.m.r32(esp.wrapping_add(8));
                self.m.w32(ecx, (eax));
                eax = 1;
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

    /// WA 0x541100 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_541100(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x541100, 0);
        let mut pc = 0x541100u32;
        loop {
            match pc {
            0x541100 => {
                eax = self.m.r32(ecx.wrapping_add(0x14));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54112A; continue; }
                pc = 0x541107;
                continue;
            }
            0x541107 => {
                eax = self.m.r32(eax.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(ecx.wrapping_add(0x14), (eax));
                if fl_a != 0 { pc = 0x541121; continue; }
                pc = 0x541111;
                continue;
            }
            0x541111 => {
                eax = self.m.r32(ecx.wrapping_add(8));
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(ecx.wrapping_add(0x18)).wrapping_add(0xFFFFFFFF)); self.m.w32(ecx.wrapping_add(0x18), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x18)); fl_b = addo;
                self.m.w32(ecx.wrapping_add(0xC), (eax));
                eax = 1;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x541121 => {
                fl_a = eax; fl_b = self.m.r32(ecx);
                eax = eax.wrapping_sub(self.m.r32(ecx));
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(ecx.wrapping_add(0x18)).wrapping_add(0xFFFFFFFF)); self.m.w32(ecx.wrapping_add(0x18), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x18)); fl_b = addo;
                self.m.w32(ecx.wrapping_add(0xC), (eax));
                pc = 0x54112A;
                continue;
            }
            0x54112A => {
                eax = 1;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x541130 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_541130(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x541130, 0);
        let mut pc = 0x541130u32;
        loop {
            match pc {
            0x541130 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                let addo = 3;
                esi = esi.wrapping_add(3);
                fl_a = esi; fl_b = addo;
                esi = esi & 0xFFFFFFFC;
                fl_a = esi; fl_b = 0;
                ecx = esi.wrapping_add(4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x541141);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9330(&mut r) { self.gen_bt.push(0x541141); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x541130, 0x541141);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x541149; continue; }
                pc = 0x541145;
                continue;
            }
            0x541145 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x541149 => {
                fl_a = esi & esi; fl_b = 0;
                ecx = self.m.r32(esp.wrapping_add(8));
                self.m.w32(eax, (ecx));
                if fl_a == 0 { pc = 0x541165; continue; }
                pc = 0x541153;
                continue;
            }
            0x541153 => {
                edx = self.m.r32(esp.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x541162);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x541162); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x541130, 0x541162);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x541165;
                continue;
            }
            0x541165 => {
                eax = 1;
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

    /// WA 0x541170 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_541170(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x541170, 0);
        let mut pc = 0x541170u32;
        loop {
            match pc {
            0x541170 => {
                eax = (eax & !0xFFFF) | (((self.m.r16(esp.wrapping_add(4)) as u32)) & 0xFFFF);
                ecx = (ecx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(8)) as u32)) & 0xFFFF);
                self.m.w16(esi, ((eax & 0xFFFF)) as u16);
                eax = esi;
                self.m.w16(esi.wrapping_add(2), ((ecx & 0xFFFF)) as u16);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x541188);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5411a0(&mut r) { self.gen_bt.push(0x541188); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x541170, 0x541188);
                self.m.w16(esi.wrapping_add(0x708), (0) as u16);
                eax = esi;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5411a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5411a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5411A0, 0);
        let mut pc = 0x5411A0u32;
        loop {
            match pc {
            0x5411A0 => {
                ecx = (ecx & !0xFFFF) | (((self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = (((self.m.r16(eax) as u32)) & 0xFFFF);
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF).wrapping_sub((self.m.r16(eax) as u32))) & 0xFFFF);
                edx = 0;
                fl_a = 0; fl_b = 0;
                let addo = ((1) & 0xFFFF);
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF).wrapping_add(1)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = addo;
                fl_a = (((ecx & 0xFFFF) & (ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                self.m.w16(eax.wrapping_add(0x606), (0) as u16);
                self.m.w16(eax.wrapping_add(0x504), ((ecx & 0xFFFF)) as u16);
                if (fl_a as u16 as i16) <= 0 { pc = 0x5411DC; continue; }
                pc = 0x5411C2;
                continue;
            }
            0x5411C2 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax.wrapping_add(2)) as u32)) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = (((edx & 0xFF)) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_sub((edx & 0xFF))) & 0xFF);
                self.m.w8(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x506), ((ecx & 0xFF)) as u8);
                ecx = (((self.m.r16(eax.wrapping_add(0x504)) as u32) as u16 as i16 as i32) as u32);
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5411C2; continue; }
                pc = 0x5411DC;
                continue;
            }
            0x5411DC => {
                { let v = 0x100; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w16(eax.wrapping_add(0x70A), (0) as u16);
                let addo = 0x404;
                eax = eax.wrapping_add(0x404);
                fl_a = eax; fl_b = addo;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5411F7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5411F7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5411A0, 0x5411F7);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x541200 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_541200(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x541200, 0);
        let mut pc = 0x541200u32;
        loop {
            match pc {
            0x541200 => {
                edx = (((self.m.r16(ecx) as u32) as u16 as i16 as i32) as u32);
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x54122B; continue; }
                pc = 0x541207;
                continue;
            }
            0x541207 => {
                edx = (((self.m.r16(ecx.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x54122B; continue; }
                pc = 0x54120F;
                continue;
            }
            0x54120F => {
                fl_a = (((self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x404)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x54122B; continue; }
                pc = 0x541219;
                continue;
            }
            0x541219 => {
                eax = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(4));
                ecx = self.m.r32(esp.wrapping_add(4));
                self.m.w32(ecx, (eax));
                eax = 1;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x54122B => {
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

    /// WA 0x541230 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_541230(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x541230, 0);
        let mut pc = 0x541230u32;
        loop {
            match pc {
            0x541230 => {
                ecx = self.m.r32(esp.wrapping_add(4));
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = (((self.m.r16(ecx) as u32) as u16 as i16 as i32) as u32);
                fl_a = eax; fl_b = esi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x54129C; continue; }
                pc = 0x54123F;
                continue;
            }
            0x54123F => {
                esi = (((self.m.r16(ecx.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                fl_a = eax; fl_b = esi;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x54129C; continue; }
                pc = 0x541247;
                continue;
            }
            0x541247 => {
                fl_a = (((self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x404)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x54129C; continue; }
                pc = 0x541251;
                continue;
            }
            0x541251 => {
                esi = (self.m.r8(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(4)) as u32);
                fl_c = (((((esi & 0xFFFF)) & 0xFFFF) as u64) >> (16 - 8)) as u32 & 1;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF).wrapping_shl(8 & 31)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                self.m.w16(esp.wrapping_add(4), ((esi & 0xFFFF)) as u16);
                esi = (self.m.r8(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(5)) as u32);
                eax = (eax & !0xFFFF) | (((self.m.r8(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(6)) as u32)) & 0xFFFF);
                fl_c = (((((esi & 0xFFFF)) & 0xFFFF) as u64) >> (16 - 8)) as u32 & 1;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF).wrapping_shl(8 & 31)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                fl_c = (((((eax & 0xFFFF)) & 0xFFFF) as u64) >> (16 - 8)) as u32 & 1;
                eax = (eax & !0xFFFF) | (((eax & 0xFFFF).wrapping_shl(8 & 31)) & 0xFFFF);
                fl_a = (((eax & 0xFFFF)) & 0xFFFF); fl_b = 0;
                self.m.w16(esp.wrapping_add(8), ((eax & 0xFFFF)) as u16);
                self.m.w16(esp.wrapping_add(0xA), (0) as u16);
                eax = self.m.r32(esp.wrapping_add(8));
                self.m.w16(esp.wrapping_add(6), ((esi & 0xFFFF)) as u16);
                ecx = self.m.r32(esp.wrapping_add(4));
                self.m.w32(edx.wrapping_add(4), (eax));
                self.m.w32(edx, (ecx));
                eax = 1;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x54129C => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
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

    /// WA 0x5412b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5412b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5412B0, 0);
        let mut pc = 0x5412B0u32;
        loop {
            match pc {
            0x5412B0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = (((self.m.r16(ecx.wrapping_add(0x606)) as u32) as u16 as i16 as i32) as u32);
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x10));
                if (fl_a as i32) <= 0 { pc = 0x5412EC; continue; }
                pc = 0x5412C4;
                continue;
            }
            0x5412C4 => {
                eax = (self.m.r8(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x608)) as u32);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5412DE; continue; }
                pc = 0x5412D0;
                continue;
            }
            0x5412D0 => {
                ebp = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(4));
                ebp = ebp ^ edi;
                fl_a = ebp; fl_b = 0;
                fl_a = ebp & 0xFFFFFF; fl_b = 0;
                if fl_a == 0 { pc = 0x54133A; continue; }
                pc = 0x5412DE;
                continue;
            }
            0x5412DE => {
                eax = (((self.m.r16(ecx.wrapping_add(0x606)) as u32) as u16 as i16 as i32) as u32);
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5412C4; continue; }
                pc = 0x5412EC;
                continue;
            }
            0x5412EC => {
                eax = (self.m.r16(ecx.wrapping_add(0x504)) as u32);
                fl_a = (((eax & 0xFFFF) & (eax & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x541301; continue; }
                pc = 0x5412F8;
                continue;
            }
            0x5412F8 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x541301 => {
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                self.m.w16(ecx.wrapping_add(0x504), ((eax & 0xFFFF)) as u16);
                edx = (((eax & 0xFFFF) as u16 as i16 as i32) as u32);
                eax = (self.m.r8(edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x506)) as u32);
                self.m.w8(esi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x608), ((eax & 0xFF)) as u8);
                let addo = ((1) & 0xFFFF);
                { let v = ((self.m.r16(ecx.wrapping_add(0x606)) as u32).wrapping_add(1)) as u16; self.m.w16(ecx.wrapping_add(0x606), v); }
                fl_a = (((self.m.r16(ecx.wrapping_add(0x606)) as u32)) & 0xFFFF); fl_b = addo;
                self.m.w32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(4), (edi));
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x404), (1) as u8);
                self.m.w16(ecx.wrapping_add(0x708), (1) as u16);
                pc = 0x54133A;
                continue;
            }
            0x54133A => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x541340 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_541340(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x541340, 0);
        let mut pc = 0x541340u32;
        loop {
            match pc {
            0x541340 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                eax = (((self.m.r16(edi.wrapping_add(0x606)) as u32) as u16 as i16 as i32) as u32);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0;
                fl_a = 0; fl_b = 0;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                ebp = 0x7FFFFFFF;
                self.m.w32(esp.wrapping_add(0x10), (esi));
                self.m.w32(esp.wrapping_add(0xC), (ecx));
                if (fl_a as i32) <= 0 { pc = 0x5413FC; continue; }
                pc = 0x541366;
                continue;
            }
            0x541366 => {
                ebx = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x541370;
                continue;
            }
            0x541370 => {
                ecx = (self.m.r8(edi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x608)) as u32);
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5413C4; continue; }
                pc = 0x54137C;
                continue;
            }
            0x54137C => {
                edx = (self.m.r8(esp.wrapping_add(0x1A)) as u32);
                eax = (self.m.r8(edi.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(6)) as u32);
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                esi = eax;
                eax = (self.m.r8(edi.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(5)) as u32);
                esi = esi ^ edx;
                fl_a = esi; fl_b = 0;
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                edx = ((ebx >> 8) & 0xFF);
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                eax = eax.wrapping_add(eax.wrapping_mul(4));
                esi = eax.wrapping_add(esi.wrapping_mul(2));
                eax = (self.m.r8(edi.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(4)) as u32);
                edx = (ebx & 0xFF);
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                let addo = eax;
                esi = esi.wrapping_add(eax);
                fl_a = esi; fl_b = addo;
                if fl_a == 0 { pc = 0x541407; continue; }
                pc = 0x5413BA;
                continue;
            }
            0x5413BA => {
                fl_a = esi; fl_b = ebp;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5413C4; continue; }
                pc = 0x5413BE;
                continue;
            }
            0x5413BE => {
                ebp = esi;
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                pc = 0x5413C4;
                continue;
            }
            0x5413C4 => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                eax = (((self.m.r16(edi.wrapping_add(0x606)) as u32) as u16 as i16 as i32) as u32);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = eax;
                self.m.w32(esp.wrapping_add(0xC), (ecx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x541370; continue; }
                pc = 0x5413DA;
                continue;
            }
            0x5413DA => {
                esi = self.m.r32(esp.wrapping_add(0x10));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5413FC; continue; }
                pc = 0x5413E2;
                continue;
            }
            0x5413E2 => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                ebp = ebp.wrapping_mul(0x64);
                eax = 0x2AD5802B;
                { let p = (eax as i32 as i64) * (ebp as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (7 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (7 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx, (eax));
                pc = 0x5413FC;
                continue;
            }
            0x5413FC => {
                eax = esi;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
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
            0x541407 => {
                edx = self.m.r32(esp.wrapping_add(0x1C));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(edx, (0));
                eax = ecx;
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

    /// WA 0x541420 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_541420(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x541420, 0);
        let mut pc = 0x541420u32;
        loop {
            match pc {
            0x541420 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (((self.m.r16(edi.wrapping_add(0x606)) as u32) as u16 as i16 as i32) as u32);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0x7FFFFFFF;
                self.m.w32(esp.wrapping_add(0xC), (ecx));
                if (fl_a as i32) <= 0 { pc = 0x5414D1; continue; }
                pc = 0x541440;
                continue;
            }
            0x541440 => {
                ecx = (self.m.r8(edi.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(0x608)) as u32);
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5414A1; continue; }
                pc = 0x54144C;
                continue;
            }
            0x54144C => {
                eax = (self.m.r8(edi.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(6)) as u32);
                edx = (self.m.r16(esp.wrapping_add(0x18)) as u32);
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                esi = eax;
                eax = (self.m.r8(edi.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(5)) as u32);
                esi = esi ^ edx;
                fl_a = esi; fl_b = 0;
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                edx = (self.m.r16(esp.wrapping_add(0x16)) as u32);
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = (self.m.r16(esp.wrapping_add(0x14)) as u32);
                eax = eax.wrapping_add(eax.wrapping_mul(4));
                esi = eax.wrapping_add(esi.wrapping_mul(2));
                eax = (self.m.r8(edi.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(4)) as u32);
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                let addo = eax;
                esi = esi.wrapping_add(eax);
                fl_a = esi; fl_b = addo;
                if fl_a == 0 { pc = 0x5414DA; continue; }
                pc = 0x541497;
                continue;
            }
            0x541497 => {
                fl_a = esi; fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5414A1; continue; }
                pc = 0x54149B;
                continue;
            }
            0x54149B => {
                ebx = esi;
                self.m.w32(esp.wrapping_add(0xC), (ecx));
                pc = 0x5414A1;
                continue;
            }
            0x5414A1 => {
                eax = (((self.m.r16(edi.wrapping_add(0x606)) as u32) as u16 as i16 as i32) as u32);
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = ebp; fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x541440; continue; }
                pc = 0x5414AF;
                continue;
            }
            0x5414AF => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5414D1; continue; }
                pc = 0x5414B7;
                continue;
            }
            0x5414B7 => {
                ebx = ebx.wrapping_mul(0x64);
                eax = 0x2AD5802B;
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (15 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0xF & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = self.m.r32(esp.wrapping_add(0x1C));
                self.m.w32(edx, (eax));
                pc = 0x5414D1;
                continue;
            }
            0x5414D1 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ecx;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5414DA => {
                edx = self.m.r32(esp.wrapping_add(0x1C));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(edx, (0));
                eax = ecx;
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

    /// WA 0x5414f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5414f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5414F0, 0);
        let mut pc = 0x5414F0u32;
        loop {
            match pc {
            0x5414F0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x10));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) >= 0 { pc = 0x541503; continue; }
                pc = 0x5414FF;
                continue;
            }
            0x5414FF => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x541510;
                continue;
            }
            0x541503 => {
                fl_a = esi; fl_b = 0x10000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x541510; continue; }
                pc = 0x54150B;
                continue;
            }
            0x54150B => {
                esi = 0x10000;
                pc = 0x541510;
                continue;
            }
            0x541510 => {
                edi = (((self.m.r16(ebp) as u32) as u16 as i16 as i32) as u32);
                eax = (((self.m.r16(ebp.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                fl_a = edi; fl_b = eax;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x54158D; continue; }
                pc = 0x54151C;
                continue;
            }
            0x54151C => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                ecx = (eax & 0xFF);
                edx = ((eax >> 8) & 0xFF);
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                self.m.w32(esp.wrapping_add(0x10), (edx));
                ecx = ebp.wrapping_add(edi.wrapping_mul(4)).wrapping_add(5);
                pc = 0x541532;
                continue;
            }
            0x541532 => {
                ebx = (ebx & !0xFF) | (((self.m.r8(ecx.wrapping_sub(1)) as u32)) & 0xFF);
                eax = self.m.r32(esp.wrapping_add(0x18));
                edx = (ebx & 0xFF);
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = (((ebx & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF).wrapping_add((ebx & 0xFF))) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = addo;
                ebx = (ebx & !0xFF) | (((self.m.r8(ecx) as u32)) & 0xFF);
                self.m.w8(ecx.wrapping_sub(1), ((eax & 0xFF)) as u8);
                eax = self.m.r32(esp.wrapping_add(0x10));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = (ebx & 0xFF);
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = (((ebx & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF).wrapping_add((ebx & 0xFF))) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = addo;
                ebx = (ebx & !0xFF) | (((self.m.r8(ecx.wrapping_add(1)) as u32)) & 0xFF);
                self.m.w8(ecx, ((eax & 0xFF)) as u8);
                eax = (self.m.r8(esp.wrapping_add(0x1E)) as u32);
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = (ebx & 0xFF);
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = (((ebx & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF).wrapping_add((ebx & 0xFF))) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = addo;
                self.m.w8(ecx.wrapping_add(1), ((eax & 0xFF)) as u8);
                eax = (((self.m.r16(ebp.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                fl_a = edi; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x541532; continue; }
                pc = 0x54158D;
                continue;
            }
            0x54158D => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x5415a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5415a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5415A0, 0);
        let mut pc = 0x5415A0u32;
        loop {
            match pc {
            0x5415A0 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x10));
                eax = (((self.m.r16(ebx.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = (((self.m.r16(ebx) as u32) as u16 as i16 as i32) as u32);
                fl_a = edi; fl_b = eax;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x54160F; continue; }
                pc = 0x5415B4;
                continue;
            }
            0x5415B4 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(0x6AFDC0);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx.wrapping_add(edi.wrapping_mul(4)).wrapping_add(4);
                pc = 0x5415C0;
                continue;
            }
            0x5415C0 => {
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi);
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x24);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5415D4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5415D4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5415A0, 0x5415D4);
                eax = (self.m.r16(esp.wrapping_add(0x1C)) as u32);
                let addo = self.m.r32(esp.wrapping_add(0x20));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x20)));
                fl_a = eax; fl_b = addo;
                ecx = 0xF0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5415E3)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                ecx = self.m.r32(esp.wrapping_add(0x14));
                eax = (edx & 0xFFFF);
                edx = self.m.r32(esp.wrapping_add(0x10));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x28), (eax));
                let tgt = self.m.r32(0x6AFDBC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5415FD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5415FD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5415A0, 0x5415FD);
                self.m.w32(esi, (eax));
                edx = (((self.m.r16(ebx.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                fl_a = edi; fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5415C0; continue; }
                pc = 0x54160D;
                continue;
            }
            0x54160D => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x54160F;
                continue;
            }
            0x54160F => {
                edi = self.m.r32(esp);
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

    /// WA 0x541620 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_541620(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x541620, 0);
        let mut pc = 0x541620u32;
        loop {
            match pc {
            0x541620 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x541645; continue; }
                pc = 0x541626;
                continue;
            }
            0x541626 => {
                pc = 0x541630;
                continue;
            }
            0x541630 => {
                self.m.w32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x2000), (0xFFFFFFFF));
                self.m.w32(ecx.wrapping_add(eax.wrapping_mul(4)), (eax));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x541630; continue; }
                pc = 0x541645;
                continue;
            }
            0x541645 => {
                self.m.w32(ecx.wrapping_add(0x3000), (edx));
                self.m.w32(ecx.wrapping_add(0x3004), (0));
                self.m.w32(ecx.wrapping_add(0x3008), (edx));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x541660 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_541660(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x541660, 0);
        let mut pc = 0x541660u32;
        loop {
            match pc {
            0x541660 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebx.wrapping_add(0x3008));
                let addo = edi;
                edi = edi.wrapping_add(edi);
                fl_a = edi; fl_b = addo;
                esi = eax;
                let addo = edi;
                edi = edi.wrapping_add(edi);
                fl_a = edi; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x541679);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x541679); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x541660, 0x541679);
                eax = self.m.r32(ebx.wrapping_add(0x3000));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x541687);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460b0(&mut r) { self.gen_bt.push(0x541687); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x541660, 0x541687);
                edi = self.m.r32(ebx.wrapping_add(0x3008));
                ecx = ebx.wrapping_add(0x1000);
                let addo = edi;
                edi = edi.wrapping_add(edi);
                fl_a = edi; fl_b = addo;
                let addo = edi;
                edi = edi.wrapping_add(edi);
                fl_a = edi; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54169D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x54169D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x541660, 0x54169D);
                edx = self.m.r32(ebx.wrapping_add(0x3004));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5416AB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460b0(&mut r) { self.gen_bt.push(0x5416AB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x541660, 0x5416AB);
                edi = self.m.r32(ebx.wrapping_add(0x3008));
                let addo = edi;
                edi = edi.wrapping_add(edi);
                fl_a = edi; fl_b = addo;
                let addo = 0x2000;
                ebx = ebx.wrapping_add(0x2000);
                fl_a = ebx; fl_b = addo;
                let addo = edi;
                edi = edi.wrapping_add(edi);
                fl_a = edi; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5416C1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x5416C1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x541660, 0x5416C1);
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

    /// WA 0x5416d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5416d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5416D0, 0);
        let mut pc = 0x5416D0u32;
        loop {
            match pc {
            0x5416D0 => {
                ecx = self.m.r32(esi);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                ebx = self.m.r32(edi.wrapping_add(0x3008));
                eax = self.m.r32(esi.wrapping_add(0xC));
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                let addo = ebx;
                ebx = ebx.wrapping_add(ebx);
                fl_a = ebx; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                let addo = ebx;
                ebx = ebx.wrapping_add(ebx);
                fl_a = ebx; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0xC), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5416F6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5416F6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5416D0, 0x5416F6);
                edx = self.m.r32(esi.wrapping_add(0xC));
                ecx = self.m.r32(esi);
                eax = ebx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(3);
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0xC), (eax));
                ecx = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)));
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_add(0xC), (eax));
                ebx = self.m.r32(edi.wrapping_add(0x3008));
                self.m.w32(edi.wrapping_add(0x3000), (ecx));
                eax = self.m.r32(esi.wrapping_add(0xC));
                edx = self.m.r32(esi);
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                let addo = ebx;
                ebx = ebx.wrapping_add(ebx);
                fl_a = ebx; fl_b = addo;
                let addo = ebx;
                ebx = ebx.wrapping_add(ebx);
                fl_a = ebx; fl_b = addo;
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0xC), (eax));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi.wrapping_add(0x1000);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54173C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x54173C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5416D0, 0x54173C);
                ecx = self.m.r32(esi.wrapping_add(0xC));
                edx = self.m.r32(esi);
                eax = ebx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(3);
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0xC), (eax));
                ecx = self.m.r32(eax.wrapping_add(edx.wrapping_mul(1)));
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_add(0xC), (eax));
                ebx = self.m.r32(edi.wrapping_add(0x3008));
                self.m.w32(edi.wrapping_add(0x3004), (ecx));
                eax = self.m.r32(esi.wrapping_add(0xC));
                ecx = self.m.r32(esi);
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                let addo = ebx;
                ebx = ebx.wrapping_add(ebx);
                fl_a = ebx; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                let addo = ebx;
                ebx = ebx.wrapping_add(ebx);
                fl_a = ebx; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x2000;
                edi = edi.wrapping_add(0x2000);
                fl_a = edi; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0xC), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x541782);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x541782); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5416D0, 0x541782);
                let addo = ebx;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(ebx)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                let addo = 0x24;
                esp = esp.wrapping_add(0x24);
                fl_a = esp; fl_b = addo;
                edi = self.m.r32(esp);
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

    /// WA 0x541790 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_541790(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x541790, 0);
        let mut pc = 0x541790u32;
        loop {
            match pc {
            0x541790 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0xC));
                fl_a = ebp & ebp; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) >= 0 { pc = 0x541806; continue; }
                pc = 0x54179C;
                continue;
            }
            0x54179C => {
                fl_a = self.m.r32(eax.wrapping_add(0x3008)); fl_b = 0x100;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x541851; continue; }
                pc = 0x5417AC;
                continue;
            }
            0x5417AC => {
                ebx = self.m.r32(eax.wrapping_add(0x3004));
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x541851; continue; }
                pc = 0x5417BA;
                continue;
            }
            0x5417BA => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5417F5; continue; }
                pc = 0x5417C0;
                continue;
            }
            0x5417C0 => {
                esi = eax.wrapping_add(0x1000);
                pc = 0x5417D0;
                continue;
            }
            0x5417D0 => {
                ecx = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x2000));
                fl_a = edx; fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5417E7; continue; }
                pc = 0x5417DD;
                continue;
            }
            0x5417DD => {
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                self.m.w32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x2000), (edx));
                pc = 0x5417E7;
                continue;
            }
            0x5417E7 => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(eax.wrapping_add(0x3004));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5417D0; continue; }
                pc = 0x5417F5;
                continue;
            }
            0x5417F5 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax.wrapping_add(0x3004), (0));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x541806 => {
                ebx = self.m.r32(eax.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(0x2000));
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x541851; continue; }
                pc = 0x541811;
                continue;
            }
            0x541811 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0x3004)); fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x541846; continue; }
                pc = 0x54181B;
                continue;
            }
            0x54181B => {
                esi = eax.wrapping_add(0x1000);
                pc = 0x541821;
                continue;
            }
            0x541821 => {
                ecx = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x2000));
                fl_a = edx; fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x541838; continue; }
                pc = 0x54182E;
                continue;
            }
            0x54182E => {
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                self.m.w32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x2000), (edx));
                pc = 0x541838;
                continue;
            }
            0x541838 => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(eax.wrapping_add(0x3004));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x541821; continue; }
                pc = 0x541846;
                continue;
            }
            0x541846 => {
                self.m.w32(eax.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(0x2000), (0));
                pc = 0x541851;
                continue;
            }
            0x541851 => {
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

    /// WA 0x541860 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_541860(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x541860, 0);
        let mut pc = 0x541860u32;
        loop {
            match pc {
            0x541860 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(8));
                fl_a = ebp & ebp; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x54191C; continue; }
                pc = 0x54186D;
                continue;
            }
            0x54186D => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(eax.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(0x2000));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0x3004)); fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5418B5; continue; }
                pc = 0x541881;
                continue;
            }
            0x541881 => {
                esi = eax.wrapping_add(0x1000);
                pc = 0x541890;
                continue;
            }
            0x541890 => {
                ecx = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x2000));
                fl_a = edx; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5418A7; continue; }
                pc = 0x54189D;
                continue;
            }
            0x54189D => {
                let addo = 0xFFFFFFFF;
                edx = edx.wrapping_add(0xFFFFFFFF);
                fl_a = edx; fl_b = addo;
                self.m.w32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x2000), (edx));
                pc = 0x5418A7;
                continue;
            }
            0x5418A7 => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(eax.wrapping_add(0x3004));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x541890; continue; }
                pc = 0x5418B5;
                continue;
            }
            0x5418B5 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0x3004)); fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x541919; continue; }
                pc = 0x5418BF;
                continue;
            }
            0x5418BF => {
                edx = eax.wrapping_add(0x1000);
                pc = 0x5418C5;
                continue;
            }
            0x5418C5 => {
                fl_a = self.m.r32(edx); fl_b = ebp;
                if fl_a == fl_b { pc = 0x5418DE; continue; }
                pc = 0x5418C9;
                continue;
            }
            0x5418C9 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0x3004));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5418C5; continue; }
                pc = 0x5418D7;
                continue;
            }
            0x5418D7 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5418DE => {
                esi = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x1000));
                edx = self.m.r32(eax.wrapping_add(0x3000));
                self.m.w32(eax.wrapping_add(edx.wrapping_mul(4)), (esi));
                let addo = 1;
                { let v = (self.m.r32(eax.wrapping_add(0x3000)).wrapping_add(1)); self.m.w32(eax.wrapping_add(0x3000), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x3000)); fl_b = addo;
                esi = esi | 0xFFFFFFFF;
                fl_a = esi; fl_b = 0;
                let addo = esi;
                { let v = (self.m.r32(eax.wrapping_add(0x3004)).wrapping_add(esi)); self.m.w32(eax.wrapping_add(0x3004), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x3004)); fl_b = addo;
                edx = self.m.r32(eax.wrapping_add(0x3004));
                edx = self.m.r32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x1000));
                self.m.w32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x1000), (edx));
                self.m.w32(eax.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(0x2000), (esi));
                pc = 0x541919;
                continue;
            }
            0x541919 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x54191C;
                continue;
            }
            0x54191C => {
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

    /// WA 0x541920 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_541920(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x541920, 0);
        let mut pc = 0x541920u32;
        loop {
            match pc {
            0x541920 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax.wrapping_mul(8);
                self.m.w32(esi.wrapping_add(4), (eax));
                eax = edi.wrapping_add(3);
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                let addo = 0x20;
                eax = eax.wrapping_add(0x20);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54193B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x54193B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x541920, 0x54193B);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x541946);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x541946); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x541920, 0x541946);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(8), (ebx));
                self.m.w32(esi, (0));
                eax = esi;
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

    /// WA 0x541970 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_541970(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x541970, 0);
        let mut pc = 0x541970u32;
        loop {
            match pc {
            0x541970 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(eax);
                fl_a = esi; fl_b = self.m.r32(eax.wrapping_add(4));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x54197E; continue; }
                pc = 0x541978;
                continue;
            }
            0x541978 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x54197E => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x541995; continue; }
                pc = 0x541984;
                continue;
            }
            0x541984 => {
                edx = self.m.r32(eax.wrapping_add(8));
                pc = 0x541987;
                continue;
            }
            0x541987 => {
                fl_a = self.m.r32(edx); fl_b = edi;
                if fl_a == fl_b { pc = 0x541978; continue; }
                pc = 0x54198B;
                continue;
            }
            0x54198B => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 8;
                edx = edx.wrapping_add(8);
                fl_a = edx; fl_b = addo;
                fl_a = ecx; fl_b = esi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x541987; continue; }
                pc = 0x541995;
                continue;
            }
            0x541995 => {
                ecx = self.m.r32(eax.wrapping_add(8));
                self.m.w32(ecx.wrapping_add(esi.wrapping_mul(8)), (edi));
                edx = self.m.r32(eax);
                ecx = self.m.r32(eax.wrapping_add(8));
                esi = self.m.r32(esp.wrapping_add(8));
                self.m.w32(ecx.wrapping_add(edx.wrapping_mul(8)).wrapping_add(4), (esi));
                let addo = 1;
                { let v = (self.m.r32(eax).wrapping_add(1)); self.m.w32(eax, v); }
                fl_a = self.m.r32(eax); fl_b = addo;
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

    /// WA 0x5419c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5419c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5419C0, 0);
        let mut pc = 0x5419C0u32;
        loop {
            match pc {
            0x5419C0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp);
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5419D4; continue; }
                pc = 0x5419CD;
                continue;
            }
            0x5419CD => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5419D4 => {
                { let v = (self.m.r32(esp.wrapping_add(0x10)) & 0xFFFF); self.m.w32(esp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 0;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5419FA; continue; }
                pc = 0x5419E2;
                continue;
            }
            0x5419E2 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                edx = esi;
                pc = 0x5419F0;
                continue;
            }
            0x5419F0 => {
                let addo = self.m.r32(eax);
                ecx = ecx.wrapping_add(self.m.r32(eax));
                fl_a = ecx; fl_b = addo;
                let addo = 8;
                eax = eax.wrapping_add(8);
                fl_a = eax; fl_b = addo;
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x5419F0; continue; }
                pc = 0x5419FA;
                continue;
            }
            0x5419FA => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x541A2B; continue; }
                pc = 0x541A04;
                continue;
            }
            0x541A04 => {
                ebp = self.m.r32(ebp.wrapping_add(8));
                self.m.w32(esp.wrapping_add(0x14), (ebp));
                let addo = 4;
                ebp = ebp.wrapping_add(4);
                fl_a = ebp; fl_b = addo;
                pc = 0x541A10;
                continue;
            }
            0x541A10 => {
                let addo = self.m.r32(ebp);
                ebx = ebx.wrapping_add(self.m.r32(ebp));
                fl_a = ebx; fl_b = addo;
                eax = ebx;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x541A19)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x541A34; continue; }
                pc = 0x541A21;
                continue;
            }
            0x541A21 => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                let addo = 8;
                ebp = ebp.wrapping_add(8);
                fl_a = ebp; fl_b = addo;
                fl_a = edi; fl_b = esi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x541A10; continue; }
                pc = 0x541A2B;
                continue;
            }
            0x541A2B => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x541A34 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(eax.wrapping_add(edi.wrapping_mul(8)));
                edx = self.m.r32(esp.wrapping_add(0x1C));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(edx, (ecx));
                eax = 1;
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

    /// WA 0x541a50 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_541a50(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x541A50, 0);
        let mut pc = 0x541A50u32;
        loop {
            match pc {
            0x541A50 => {
                eax = self.m.r32(ecx);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x541A59; continue; }
                pc = 0x541A56;
                continue;
            }
            0x541A56 => {
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x541A59 => {
                ecx = self.m.r32(ecx.wrapping_add(8));
                edx = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(8)).wrapping_sub(8));
                eax = self.m.r32(esp.wrapping_add(4));
                self.m.w32(eax, (edx));
                eax = 1;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x541a70 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_541a70(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x541A70, 0);
        let mut pc = 0x541A70u32;
        loop {
            match pc {
            0x541A70 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ecx);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x541A8E; continue; }
                pc = 0x541A79;
                continue;
            }
            0x541A79 => {
                edx = self.m.r32(ecx.wrapping_add(8));
                pc = 0x541A80;
                continue;
            }
            0x541A80 => {
                fl_a = self.m.r32(edx); fl_b = edi;
                if fl_a == fl_b { pc = 0x541A92; continue; }
                pc = 0x541A84;
                continue;
            }
            0x541A84 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 8;
                edx = edx.wrapping_add(8);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = esi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x541A80; continue; }
                pc = 0x541A8E;
                continue;
            }
            0x541A8E => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x541A92 => {
                let addo = 0xFFFFFFFF;
                esi = esi.wrapping_add(0xFFFFFFFF);
                fl_a = esi; fl_b = addo;
                fl_a = eax; fl_b = esi;
                self.m.w32(ecx, (esi));
                edx = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x541AB9; continue; }
                pc = 0x541A9D;
                continue;
            }
            0x541A9D => {
                pc = 0x541AA0;
                continue;
            }
            0x541AA0 => {
                eax = self.m.r32(ecx.wrapping_add(8));
                esi = self.m.r32(eax.wrapping_add(edx.wrapping_mul(8)).wrapping_add(8));
                eax = eax.wrapping_add(edx.wrapping_mul(8));
                self.m.w32(eax, (esi));
                esi = self.m.r32(eax.wrapping_add(0xC));
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                self.m.w32(eax.wrapping_add(4), (esi));
                fl_a = edx; fl_b = self.m.r32(ecx);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x541AA0; continue; }
                pc = 0x541AB9;
                continue;
            }
            0x541AB9 => {
                eax = 1;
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

    /// WA 0x541ac0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_541ac0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x541AC0, 0);
        let mut pc = 0x541AC0u32;
        loop {
            match pc {
            0x541AC0 => {
                ecx = self.m.r32(edi);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                self.m.w32(esi, (ecx));
                if (fl_a as i32) <= 0 { pc = 0x541AE9; continue; }
                pc = 0x541ACA;
                continue;
            }
            0x541ACA => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x541AD0;
                continue;
            }
            0x541AD0 => {
                ecx = self.m.r32(edi.wrapping_add(8));
                ebx = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(8)));
                self.m.w32(edx.wrapping_add(eax.wrapping_mul(8)), (ebx));
                ecx = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(8)).wrapping_add(4));
                self.m.w32(edx.wrapping_add(eax.wrapping_mul(8)).wrapping_add(4), (ecx));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esi);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x541AD0; continue; }
                pc = 0x541AE8;
                continue;
            }
            0x541AE8 => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x541AE9;
                continue;
            }
            0x541AE9 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x541af0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_541af0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x541AF0, 0);
        let mut pc = 0x541AF0u32;
        loop {
            match pc {
            0x541AF0 => {
                eax = self.m.r32(esi.wrapping_add(0xC));
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                edi = ecx;
                ecx = self.m.r32(esi);
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                let addo = edi;
                edi = edi.wrapping_add(edi);
                fl_a = edi; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                let addo = edi;
                edi = edi.wrapping_add(edi);
                fl_a = edi; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0xC), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x541B1D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x541B1D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x541AF0, 0x541B1D);
                edx = self.m.r32(esi.wrapping_add(0xC));
                ecx = self.m.r32(esi);
                eax = edi.wrapping_add(edx.wrapping_mul(1)).wrapping_add(3);
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0xC), (eax));
                edx = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)));
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                self.m.w32(ebx.wrapping_add(0x190), (edx));
                let addo = 4;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(4)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0xC));
                ecx = self.m.r32(esi);
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebx.wrapping_add(0x194);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0xC), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x541B59);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x541B59); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x541AF0, 0x541B59);
                eax = self.m.r32(esi.wrapping_add(0xC));
                ecx = self.m.r32(esi);
                eax = edi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(3);
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0xC), (eax));
                edx = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)));
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                self.m.w32(ebx.wrapping_add(0x324), (edx));
                let addo = 4;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(4)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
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

    /// WA 0x541b80 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_541b80(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x541B80, 0);
        let mut pc = 0x541B80u32;
        loop {
            match pc {
            0x541B80 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x541B92);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460b0(&mut r) { self.gen_bt.push(0x541B92); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x541B80, 0x541B92);
                ebp = self.m.r32(esp.wrapping_add(0x18));
                let addo = ebp;
                ebp = ebp.wrapping_add(ebp);
                fl_a = ebp; fl_b = addo;
                let addo = ebp;
                ebp = ebp.wrapping_add(ebp);
                fl_a = ebp; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x541BA2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x541BA2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x541B80, 0x541BA2);
                ecx = ebx.wrapping_add(0x190);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 4;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x541BB3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x541BB3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x541B80, 0x541BB3);
                edx = ebx.wrapping_add(0x194);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x541BC1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x541BC1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x541B80, 0x541BC1);
                let addo = 0x324;
                ebx = ebx.wrapping_add(0x324);
                fl_a = ebx; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 4;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x541BD2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x541BD2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x541B80, 0x541BD2);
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

    /// WA 0x541be0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_541be0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x541BE0, 0);
        let mut pc = 0x541BE0u32;
        loop {
            match pc {
            0x541BE0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0xC));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0x190)); fl_b = ecx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 1;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x541C22; continue; }
                pc = 0x541BF9;
                continue;
            }
            0x541BF9 => {
                pc = 0x541C00;
                continue;
            }
            0x541C00 => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x541C0E; continue; }
                pc = 0x541C04;
                continue;
            }
            0x541C04 => {
                fl_a = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4))); fl_b = ebp;
                if fl_a != fl_b { pc = 0x541C0E; continue; }
                pc = 0x541C09;
                continue;
            }
            0x541C09 => {
                fl_a = ebx; fl_b = 1;
                ebx = ebx.wrapping_sub(1);
                pc = 0x541C17;
                continue;
            }
            0x541C0E => {
                esi = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)));
                self.m.w32(eax.wrapping_add(edx.wrapping_mul(4)), (esi));
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                pc = 0x541C17;
                continue;
            }
            0x541C17 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0x190));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x541C00; continue; }
                pc = 0x541C22;
                continue;
            }
            0x541C22 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0x324)); fl_b = edi;
                self.m.w32(eax.wrapping_add(0x190), (edx));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x541C69; continue; }
                pc = 0x541C34;
                continue;
            }
            0x541C34 => {
                edx = eax.wrapping_add(0x194);
                ecx = edx;
                pc = 0x541C40;
                continue;
            }
            0x541C40 => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x541C4D; continue; }
                pc = 0x541C44;
                continue;
            }
            0x541C44 => {
                fl_a = self.m.r32(ecx); fl_b = ebp;
                if fl_a != fl_b { pc = 0x541C4D; continue; }
                pc = 0x541C48;
                continue;
            }
            0x541C48 => {
                fl_a = ebx; fl_b = 1;
                ebx = ebx.wrapping_sub(1);
                pc = 0x541C5B;
                continue;
            }
            0x541C4D => {
                ebp = self.m.r32(ecx);
                self.m.w32(edx, (ebp));
                ebp = self.m.r32(esp.wrapping_add(0x14));
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                pc = 0x541C5B;
                continue;
            }
            0x541C5B => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                fl_a = esi; fl_b = self.m.r32(eax.wrapping_add(0x324));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x541C40; continue; }
                pc = 0x541C69;
                continue;
            }
            0x541C69 => {
                fl_a = self.m.r32(eax.wrapping_add(0x190)); fl_b = 0;
                self.m.w32(eax.wrapping_add(0x324), (edi));
                if fl_a != fl_b { pc = 0x541CAB; continue; }
                pc = 0x541C78;
                continue;
            }
            0x541C78 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x541C95; continue; }
                pc = 0x541C7E;
                continue;
            }
            0x541C7E => {
                pc = 0x541C80;
                continue;
            }
            0x541C80 => {
                edx = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x194));
                self.m.w32(eax.wrapping_add(ecx.wrapping_mul(4)), (edx));
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0x324));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x541C80; continue; }
                pc = 0x541C95;
                continue;
            }
            0x541C95 => {
                ecx = self.m.r32(eax.wrapping_add(0x324));
                self.m.w32(eax.wrapping_add(0x190), (ecx));
                self.m.w32(eax.wrapping_add(0x324), (0));
                pc = 0x541CAB;
                continue;
            }
            0x541CAB => {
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

    /// WA 0x541cc0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_541cc0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x541CC0, 0);
        let mut pc = 0x541CC0u32;
        loop {
            match pc {
            0x541CC0 => {
                eax = (self.m.r16(esp.wrapping_add(4)) as u32);
                edx = 0;
                fl_a = 0; fl_b = 0;
                { let n = ((edx as u64) << 32) | eax as u64; let d = self.m.r32(ecx.wrapping_add(0x190)) as u64; if d == 0 { return Err(Gap::Insn(0x541CC7)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0xC));
                eax = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(4)));
                self.m.w32(esi, (eax));
                eax = self.m.r32(ecx.wrapping_add(0x324));
                esi = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(4)));
                self.m.w32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x194), (esi));
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(ecx.wrapping_add(0x190)).wrapping_add(0xFFFFFFFF)); self.m.w32(ecx.wrapping_add(0x190), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x190)); fl_b = addo;
                eax = self.m.r32(ecx.wrapping_add(0x190));
                let addo = 1;
                { let v = (self.m.r32(ecx.wrapping_add(0x324)).wrapping_add(1)); self.m.w32(ecx.wrapping_add(0x324), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x324)); fl_b = addo;
                eax = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(4)));
                self.m.w32(ecx.wrapping_add(edx.wrapping_mul(4)), (eax));
                eax = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x541D08);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541d20(&mut r) { self.gen_bt.push(0x541D08); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x541CC0, 0x541D08);
                eax = 1;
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

    /// WA 0x541d20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_541d20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x541D20, 0);
        let mut pc = 0x541D20u32;
        loop {
            match pc {
            0x541D20 => {
                fl_a = self.m.r32(eax.wrapping_add(0x190)); fl_b = 0;
                if fl_a != fl_b { pc = 0x541D5E; continue; }
                pc = 0x541D29;
                continue;
            }
            0x541D29 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0x324)); fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x541D48; continue; }
                pc = 0x541D33;
                continue;
            }
            0x541D33 => {
                edx = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x194));
                self.m.w32(eax.wrapping_add(ecx.wrapping_mul(4)), (edx));
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0x324));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x541D33; continue; }
                pc = 0x541D48;
                continue;
            }
            0x541D48 => {
                ecx = self.m.r32(eax.wrapping_add(0x324));
                self.m.w32(eax.wrapping_add(0x190), (ecx));
                self.m.w32(eax.wrapping_add(0x324), (0));
                pc = 0x541D5E;
                continue;
            }
            0x541D5E => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x541d60 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_541d60(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x541D60, 0);
        let mut pc = 0x541D60u32;
        loop {
            match pc {
            0x541D60 => {
                edx = self.m.r32(eax.wrapping_add(0x10004));
                fl_a = edx; fl_b = 0x800;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x541DC5; continue; }
                pc = 0x541D6E;
                continue;
            }
            0x541D6E => {
                ecx = self.m.r32(eax);
                let addo = 0xFFFFFFE8;
                ecx = ecx.wrapping_add(0xFFFFFFE8);
                fl_a = ecx; fl_b = addo;
                if (fl_a as i32) < 0 { pc = 0x541DC5; continue; }
                pc = 0x541D75;
                continue;
            }
            0x541D75 => {
                self.m.w32(eax, (ecx));
                ecx = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4);
                self.m.w32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x10008), (ecx));
                edx = self.m.r32(eax.wrapping_add(0x10004));
                ecx = self.m.r32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x10008));
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = ecx & ecx; fl_b = 0;
                self.m.w32(eax.wrapping_add(0x10004), (edx));
                if fl_a == 0 { pc = 0x541DC5; continue; }
                pc = 0x541D9C;
                continue;
            }
            0x541D9C => {
                edx = self.m.r32(esp.wrapping_add(4));
                eax = self.m.r32(esp.wrapping_add(8));
                self.m.w32(ecx.wrapping_add(0xC), (edx));
                edx = (edx & !0xFF) | (((self.m.r8(esp.wrapping_add(0xC)) as u32)) & 0xFF);
                self.m.w32(ecx, (0xD));
                self.m.w32(ecx.wrapping_add(4), (0x1B0000));
                self.m.w32(ecx.wrapping_add(8), (0xFF000000));
                self.m.w32(ecx.wrapping_add(0x10), (eax));
                self.m.w8(ecx.wrapping_add(0x14), ((edx & 0xFF)) as u8);
                pc = 0x541DC5;
                continue;
            }
            0x541DC5 => {
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x541dd0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_541dd0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x541DD0, 0);
        let mut pc = 0x541DD0u32;
        loop {
            match pc {
            0x541DD0 => {
                ecx = self.m.r32(eax.wrapping_add(0x10004));
                edx = edi.wrapping_add(edi.wrapping_mul(2));
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                fl_a = ecx; fl_b = 0x800;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = edx.wrapping_add(0x1C);
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x541E41; continue; }
                pc = 0x541DE9;
                continue;
            }
            0x541DE9 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(eax);
                fl_a = esi; fl_b = ebx;
                esi = esi.wrapping_sub(ebx);
                if (fl_a.wrapping_sub(fl_b) as i32) < 0 { pc = 0x541E40; continue; }
                pc = 0x541DF0;
                continue;
            }
            0x541DF0 => {
                self.m.w32(eax, (esi));
                esi = esi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4);
                self.m.w32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x10008), (esi));
                esi = self.m.r32(eax.wrapping_add(0x10004));
                ecx = self.m.r32(eax.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x10008));
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = ecx & ecx; fl_b = 0;
                self.m.w32(eax.wrapping_add(0x10004), (esi));
                if fl_a == 0 { pc = 0x541E40; continue; }
                pc = 0x541E17;
                continue;
            }
            0x541E17 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(ecx, (8));
                self.m.w32(ecx.wrapping_add(4), (0xE0000));
                self.m.w32(ecx.wrapping_add(8), (edi));
                self.m.w32(ecx.wrapping_add(0xC), (eax));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x10;
                ecx = ecx.wrapping_add(0x10);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x541E3D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x541E3D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x541DD0, 0x541E3D);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x541E40;
                continue;
            }
            0x541E40 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x541E41;
                continue;
            }
            0x541E41 => {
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

    /// WA 0x541e50 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_541e50(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x541E50, 0);
        let mut pc = 0x541E50u32;
        loop {
            match pc {
            0x541E50 => {
                eax = self.m.r32(ecx.wrapping_add(0x10004));
                edx = esi.wrapping_add(esi.wrapping_mul(2));
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = 0x800;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = edx.wrapping_add(0x20);
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x541EC7; continue; }
                pc = 0x541E68;
                continue;
            }
            0x541E68 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ecx);
                fl_a = edi; fl_b = ebx;
                edi = edi.wrapping_sub(ebx);
                if (fl_a.wrapping_sub(fl_b) as i32) < 0 { pc = 0x541EC6; continue; }
                pc = 0x541E6F;
                continue;
            }
            0x541E6F => {
                self.m.w32(ecx, (edi));
                edi = edi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4);
                self.m.w32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x10008), (edi));
                edi = self.m.r32(ecx.wrapping_add(0x10004));
                eax = self.m.r32(ecx.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0x10008));
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(ecx.wrapping_add(0x10004), (edi));
                if fl_a == 0 { pc = 0x541EC6; continue; }
                pc = 0x541E96;
                continue;
            }
            0x541E96 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(eax, (9));
                self.m.w32(eax.wrapping_add(4), (0xE0000));
                self.m.w32(eax.wrapping_add(8), (esi));
                self.m.w32(eax.wrapping_add(0x10), (ecx));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x14;
                eax = eax.wrapping_add(0x14);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x541EC3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x541EC3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x541E50, 0x541EC3);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x541EC6;
                continue;
            }
            0x541EC6 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x541EC7;
                continue;
            }
            0x541EC7 => {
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

    /// WA 0x541ed0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_541ed0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x541ED0, 0);
        let mut pc = 0x541ED0u32;
        loop {
            match pc {
            0x541ED0 => {
                edx = self.m.r32(ecx.wrapping_add(0x10004));
                fl_a = edx; fl_b = 0x800;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x541F3C; continue; }
                pc = 0x541EDE;
                continue;
            }
            0x541EDE => {
                eax = self.m.r32(ecx);
                let addo = 0xFFFFFFE4;
                eax = eax.wrapping_add(0xFFFFFFE4);
                fl_a = eax; fl_b = addo;
                if (fl_a as i32) < 0 { pc = 0x541F3C; continue; }
                pc = 0x541EE5;
                continue;
            }
            0x541EE5 => {
                self.m.w32(ecx, (eax));
                eax = eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4);
                self.m.w32(ecx.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x10008), (eax));
                edx = self.m.r32(ecx.wrapping_add(0x10004));
                eax = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x10008));
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(ecx.wrapping_add(0x10004), (edx));
                if fl_a == 0 { pc = 0x541F3C; continue; }
                pc = 0x541F0C;
                continue;
            }
            0x541F0C => {
                ecx = self.m.r32(esp.wrapping_add(4));
                edx = self.m.r32(esp.wrapping_add(8));
                self.m.w32(eax.wrapping_add(4), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0xC));
                self.m.w32(eax.wrapping_add(0x10), (edx));
                edx = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(eax, (0xB));
                self.m.w32(eax.wrapping_add(0x18), (0));
                self.m.w32(eax.wrapping_add(8), (edx));
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                pc = 0x541F3C;
                continue;
            }
            0x541F3C => {
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x541f40 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_541f40(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x541F40, 0);
        let mut pc = 0x541F40u32;
        loop {
            match pc {
            0x541F40 => {
                eax = self.m.r32(ecx.wrapping_add(0x10004));
                fl_a = eax; fl_b = 0x800;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x10));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x1C));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x541FD1; continue; }
                pc = 0x541F5C;
                continue;
            }
            0x541F5C => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(ecx);
                let addo = 0xFFFFFFE0;
                ebp = ebp.wrapping_add(0xFFFFFFE0);
                fl_a = ebp; fl_b = addo;
                if (fl_a as i32) < 0 { pc = 0x541FD0; continue; }
                pc = 0x541F64;
                continue;
            }
            0x541F64 => {
                self.m.w32(ecx, (ebp));
                ebp = ecx.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(4);
                self.m.w32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x10008), (ebp));
                ebp = self.m.r32(ecx.wrapping_add(0x10004));
                eax = self.m.r32(ecx.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(0x10008));
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(ecx.wrapping_add(0x10004), (ebp));
                if fl_a == 0 { pc = 0x541FD0; continue; }
                pc = 0x541F8B;
                continue;
            }
            0x541F8B => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(eax.wrapping_add(4), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x18));
                ecx = ecx & 0xFFFF0000;
                fl_a = ecx; fl_b = 0;
                ebx = ebx & 0xFFFF0000;
                fl_a = ebx; fl_b = 0;
                edi = edi & 0xFFFF0000;
                fl_a = edi; fl_b = 0;
                esi = esi & 0xFFFF0000;
                fl_a = esi; fl_b = 0;
                edx = edx & 0xFFFF0000;
                fl_a = edx; fl_b = 0;
                self.m.w32(eax.wrapping_add(0x1C), (edx));
                edx = self.m.r32(esp.wrapping_add(0x28));
                self.m.w32(eax, (0));
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                self.m.w32(eax.wrapping_add(0x10), (ebx));
                self.m.w32(eax.wrapping_add(0x14), (edi));
                self.m.w32(eax.wrapping_add(0x18), (esi));
                self.m.w32(eax.wrapping_add(8), (edx));
                pc = 0x541FD0;
                continue;
            }
            0x541FD0 => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x541FD1;
                continue;
            }
            0x541FD1 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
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

    /// WA 0x541fe0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_541fe0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x541FE0, 0);
        let mut pc = 0x541FE0u32;
        loop {
            match pc {
            0x541FE0 => {
                edx = self.m.r32(ecx.wrapping_add(0x10004));
                fl_a = edx; fl_b = 0x800;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x10));
                esi = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x542051; continue; }
                pc = 0x541FF6;
                continue;
            }
            0x541FF6 => {
                eax = self.m.r32(ecx);
                let addo = 0xFFFFFFE8;
                eax = eax.wrapping_add(0xFFFFFFE8);
                fl_a = eax; fl_b = addo;
                if (fl_a as i32) < 0 { pc = 0x542051; continue; }
                pc = 0x541FFD;
                continue;
            }
            0x541FFD => {
                self.m.w32(ecx, (eax));
                eax = eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4);
                self.m.w32(ecx.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x10008), (eax));
                edx = self.m.r32(ecx.wrapping_add(0x10004));
                eax = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x10008));
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(ecx.wrapping_add(0x10004), (edx));
                if fl_a == 0 { pc = 0x542051; continue; }
                pc = 0x542024;
                continue;
            }
            0x542024 => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                edx = self.m.r32(esp.wrapping_add(0x14));
                edi = edi & 0xFFFF0000;
                fl_a = edi; fl_b = 0;
                self.m.w32(eax.wrapping_add(4), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x18));
                esi = esi & 0xFFFF0000;
                fl_a = esi; fl_b = 0;
                self.m.w32(eax, (4));
                self.m.w32(eax.wrapping_add(8), (edi));
                self.m.w32(eax.wrapping_add(0xC), (esi));
                self.m.w32(eax.wrapping_add(0x10), (edx));
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                pc = 0x542051;
                continue;
            }
            0x542051 => {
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

    /// WA 0x542060 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_542060(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x542060, 0);
        let mut pc = 0x542060u32;
        loop {
            match pc {
            0x542060 => {
                edx = self.m.r32(ecx.wrapping_add(0x10004));
                fl_a = edx; fl_b = 0x800;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x10));
                esi = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5420D1; continue; }
                pc = 0x542076;
                continue;
            }
            0x542076 => {
                eax = self.m.r32(ecx);
                let addo = 0xFFFFFFE8;
                eax = eax.wrapping_add(0xFFFFFFE8);
                fl_a = eax; fl_b = addo;
                if (fl_a as i32) < 0 { pc = 0x5420D1; continue; }
                pc = 0x54207D;
                continue;
            }
            0x54207D => {
                self.m.w32(ecx, (eax));
                eax = eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4);
                self.m.w32(ecx.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x10008), (eax));
                edx = self.m.r32(ecx.wrapping_add(0x10004));
                eax = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x10008));
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(ecx.wrapping_add(0x10004), (edx));
                if fl_a == 0 { pc = 0x5420D1; continue; }
                pc = 0x5420A4;
                continue;
            }
            0x5420A4 => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                edx = self.m.r32(esp.wrapping_add(0x14));
                edi = edi & 0xFFFF0000;
                fl_a = edi; fl_b = 0;
                self.m.w32(eax.wrapping_add(4), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x18));
                esi = esi & 0xFFFF0000;
                fl_a = esi; fl_b = 0;
                self.m.w32(eax, (5));
                self.m.w32(eax.wrapping_add(8), (edi));
                self.m.w32(eax.wrapping_add(0xC), (esi));
                self.m.w32(eax.wrapping_add(0x10), (edx));
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                pc = 0x5420D1;
                continue;
            }
            0x5420D1 => {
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

    /// WA 0x5420e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5420e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5420E0, 0);
        let mut pc = 0x5420E0u32;
        loop {
            match pc {
            0x5420E0 => {
                eax = self.m.r32(ecx.wrapping_add(0x10004));
                fl_a = eax; fl_b = 0x800;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x10));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54216B; continue; }
                pc = 0x5420F7;
                continue;
            }
            0x5420F7 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ecx);
                let addo = 0xFFFFFFDC;
                ebx = ebx.wrapping_add(0xFFFFFFDC);
                fl_a = ebx; fl_b = addo;
                if (fl_a as i32) < 0 { pc = 0x54216A; continue; }
                pc = 0x5420FF;
                continue;
            }
            0x5420FF => {
                self.m.w32(ecx, (ebx));
                ebx = ebx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4);
                self.m.w32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x10008), (ebx));
                ebx = self.m.r32(ecx.wrapping_add(0x10004));
                eax = self.m.r32(ecx.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0x10008));
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(ecx.wrapping_add(0x10004), (ebx));
                if fl_a == 0 { pc = 0x54216A; continue; }
                pc = 0x542126;
                continue;
            }
            0x542126 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edi = edi & 0xFFFF0000;
                fl_a = edi; fl_b = 0;
                esi = esi & 0xFFFF0000;
                fl_a = esi; fl_b = 0;
                edx = edx & 0xFFFF0000;
                fl_a = edx; fl_b = 0;
                self.m.w32(eax.wrapping_add(0x18), (edx));
                edx = self.m.r32(esp.wrapping_add(0x1C));
                self.m.w32(eax.wrapping_add(4), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(eax.wrapping_add(8), (edx));
                edx = self.m.r32(esp.wrapping_add(0x24));
                self.m.w32(eax, (6));
                self.m.w32(eax.wrapping_add(0xC), (edi));
                self.m.w32(eax.wrapping_add(0x10), (esi));
                self.m.w32(eax.wrapping_add(0x14), (0));
                self.m.w32(eax.wrapping_add(0x1C), (ecx));
                self.m.w32(eax.wrapping_add(0x20), (edx));
                pc = 0x54216A;
                continue;
            }
            0x54216A => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x54216B;
                continue;
            }
            0x54216B => {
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

    /// WA 0x542170 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_542170(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x542170, 0);
        let mut pc = 0x542170u32;
        loop {
            match pc {
            0x542170 => {
                eax = self.m.r32(ecx.wrapping_add(0x10004));
                fl_a = eax; fl_b = 0x800;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0xC));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5421FB; continue; }
                pc = 0x542182;
                continue;
            }
            0x542182 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ecx);
                let addo = 0xFFFFFFD8;
                edi = edi.wrapping_add(0xFFFFFFD8);
                fl_a = edi; fl_b = addo;
                if (fl_a as i32) < 0 { pc = 0x5421FA; continue; }
                pc = 0x54218A;
                continue;
            }
            0x54218A => {
                self.m.w32(ecx, (edi));
                edi = edi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4);
                self.m.w32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x10008), (edi));
                edi = self.m.r32(ecx.wrapping_add(0x10004));
                eax = self.m.r32(ecx.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0x10008));
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(ecx.wrapping_add(0x10004), (edi));
                if fl_a == 0 { pc = 0x5421FA; continue; }
                pc = 0x5421B1;
                continue;
            }
            0x5421B1 => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                esi = esi & 0xFFFF0000;
                fl_a = esi; fl_b = 0;
                edx = edx & 0xFFFF0000;
                fl_a = edx; fl_b = 0;
                self.m.w32(eax.wrapping_add(0xC), (edx));
                edx = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(eax.wrapping_add(4), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x18));
                self.m.w32(eax.wrapping_add(0x10), (edx));
                edx = self.m.r32(esp.wrapping_add(0x1C));
                self.m.w32(eax.wrapping_add(0x18), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(eax.wrapping_add(0x1C), (edx));
                edx = self.m.r32(esp.wrapping_add(0x24));
                self.m.w32(eax, (1));
                self.m.w32(eax.wrapping_add(8), (esi));
                self.m.w32(eax.wrapping_add(0x14), (0));
                self.m.w32(eax.wrapping_add(0x20), (ecx));
                self.m.w32(eax.wrapping_add(0x24), (edx));
                pc = 0x5421FA;
                continue;
            }
            0x5421FA => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5421FB;
                continue;
            }
            0x5421FB => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x20);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x542200 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_542200(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x542200, 0);
        let mut pc = 0x542200u32;
        loop {
            match pc {
            0x542200 => {
                eax = self.m.r32(ecx.wrapping_add(0x10004));
                fl_a = eax; fl_b = 0x800;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0xC));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54228F; continue; }
                pc = 0x542212;
                continue;
            }
            0x542212 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ecx);
                let addo = 0xFFFFFFCC;
                edi = edi.wrapping_add(0xFFFFFFCC);
                fl_a = edi; fl_b = addo;
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi; fl_b = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x54228D; continue; }
                pc = 0x54221F;
                continue;
            }
            0x54221F => {
                self.m.w32(ecx, (edi));
                edi = edi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4);
                self.m.w32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x10008), (edi));
                edi = self.m.r32(ecx.wrapping_add(0x10004));
                eax = self.m.r32(ecx.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0x10008));
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = eax; fl_b = ebx;
                self.m.w32(ecx.wrapping_add(0x10004), (edi));
                if fl_a == fl_b { pc = 0x54228D; continue; }
                pc = 0x542246;
                continue;
            }
            0x542246 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                esi = esi & 0xFFFF0000;
                fl_a = esi; fl_b = 0;
                edx = edx & 0xFFFF0000;
                fl_a = edx; fl_b = 0;
                self.m.w32(eax.wrapping_add(4), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                self.m.w32(eax.wrapping_add(0x10), (edx));
                edx = self.m.r32(esp.wrapping_add(0x18));
                self.m.w32(eax.wrapping_add(0x1C), (edx));
                edx = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(eax.wrapping_add(0x28), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x24));
                self.m.w32(eax, (2));
                self.m.w32(eax.wrapping_add(0xC), (esi));
                self.m.w32(eax.wrapping_add(0x14), (ebx));
                self.m.w32(eax.wrapping_add(8), (ebx));
                self.m.w32(eax.wrapping_add(0x20), (ebx));
                self.m.w32(eax.wrapping_add(0x24), (ebx));
                self.m.w32(eax.wrapping_add(0x2C), (edx));
                self.m.w32(eax.wrapping_add(0x30), (ecx));
                pc = 0x54228D;
                continue;
            }
            0x54228D => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x54228F;
                continue;
            }
            0x54228F => {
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

    /// WA 0x5422a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5422a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5422A0, 0);
        let mut pc = 0x5422A0u32;
        loop {
            match pc {
            0x5422A0 => {
                edx = self.m.r32(ecx.wrapping_add(0x10004));
                fl_a = edx; fl_b = 0x800;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0xC));
                esi = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54231F; continue; }
                pc = 0x5422B6;
                continue;
            }
            0x5422B6 => {
                eax = self.m.r32(ecx);
                let addo = 0xFFFFFFDC;
                eax = eax.wrapping_add(0xFFFFFFDC);
                fl_a = eax; fl_b = addo;
                if (fl_a as i32) < 0 { pc = 0x54231F; continue; }
                pc = 0x5422BD;
                continue;
            }
            0x5422BD => {
                self.m.w32(ecx, (eax));
                eax = eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4);
                self.m.w32(ecx.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x10008), (eax));
                edx = self.m.r32(ecx.wrapping_add(0x10004));
                eax = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x10008));
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(ecx.wrapping_add(0x10004), (edx));
                if fl_a == 0 { pc = 0x54231F; continue; }
                pc = 0x5422E4;
                continue;
            }
            0x5422E4 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edi = edi & 0xFFFF0000;
                fl_a = edi; fl_b = 0;
                esi = esi & 0xFFFF0000;
                fl_a = esi; fl_b = 0;
                self.m.w32(eax, (0xE));
                self.m.w32(eax.wrapping_add(4), (0x180000));
                self.m.w32(eax.wrapping_add(0xC), (edi));
                self.m.w32(eax.wrapping_add(0x10), (esi));
                self.m.w32(eax.wrapping_add(0x14), (0));
                self.m.w32(eax.wrapping_add(0x1C), (ecx));
                self.m.w32(eax.wrapping_add(8), (0));
                self.m.w32(eax.wrapping_add(0x20), (1));
                pc = 0x54231F;
                continue;
            }
            0x54231F => {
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

    /// WA 0x542330 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_542330(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x542330, 0);
        let mut pc = 0x542330u32;
        loop {
            match pc {
            0x542330 => {
                eax = self.m.r32(esp.wrapping_add(4));
                ecx = self.m.r32(eax);
                edx = self.m.r32(esp.wrapping_add(8));
                eax = self.m.r32(edx);
                ecx = self.m.r32(ecx.wrapping_add(4));
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(4));
                ecx = ecx.wrapping_sub(self.m.r32(eax.wrapping_add(4)));
                eax = ecx;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x542350 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_542350(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x542350, 0);
        let mut pc = 0x542350u32;
        loop {
            match pc {
            0x542350 => {
                fl_a = esp; fl_b = 0x1C;
                esp = esp.wrapping_sub(0x1C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x28));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi.wrapping_add(0x10004));
                { let v = 0x542330; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi.wrapping_add(0x10008);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x542377);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d7890(&mut r) { self.gen_bt.push(0x542377); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x542350, 0x542377);
                ebx = self.m.r32(esi.wrapping_add(0x10004));
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = ebx; fl_b = 1;
                ebx = ebx.wrapping_sub(1);
                self.m.w32(esp.wrapping_add(0x24), (ebx));
                if (fl_a.wrapping_sub(fl_b) as i32) < 0 { pc = 0x542ABC; continue; }
                pc = 0x54238D;
                continue;
            }
            0x54238D => {
                esi = esi.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0x10008);
                self.m.w32(esp.wrapping_add(0x28), (esi));
                pc = 0x542398;
                continue;
            }
            0x542398 => {
                esi = self.m.r32(esi);
                eax = self.m.r32(esi);
                fl_a = eax; fl_b = 0xE;
                if fl_a > fl_b { pc = 0x542A9E; continue; }
                pc = 0x5423A5;
                continue;
            }
            0x5423A5 => {
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x542AC8));
                continue;
            }
            0x5423AC => {
                edi = self.m.r32(esp.wrapping_add(0x34));
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0x1C));
                eax = esp.wrapping_add(0x34);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x10));
                ecx = esp.wrapping_add(0x1C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0xC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5423D2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542ba0(&mut r) { self.gen_bt.push(0x5423D2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x542350, 0x5423D2);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x542AA2; continue; }
                pc = 0x5423DA;
                continue;
            }
            0x5423DA => {
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0x1C));
                eax = esp.wrapping_add(0x24);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x18));
                ecx = esp.wrapping_add(0x24);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5423FC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542ba0(&mut r) { self.gen_bt.push(0x5423FC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x542350, 0x5423FC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x542AA2; continue; }
                pc = 0x542404;
                continue;
            }
            0x542404 => {
                edx = 0x80000000;
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = edx;
                if fl_a != fl_b { pc = 0x542416; continue; }
                pc = 0x54240E;
                continue;
            }
            0x54240E => {
                edi = edx;
                self.m.w32(esp.wrapping_add(0x14), (edi));
                pc = 0x54241A;
                continue;
            }
            0x542416 => {
                edi = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x54241A;
                continue;
            }
            0x54241A => {
                fl_a = self.m.r32(esi.wrapping_add(0x10)); fl_b = edx;
                if fl_a != fl_b { pc = 0x542425; continue; }
                pc = 0x54241F;
                continue;
            }
            0x54241F => {
                self.m.w32(esp.wrapping_add(0x30), (edx));
                pc = 0x542429;
                continue;
            }
            0x542425 => {
                edx = self.m.r32(esp.wrapping_add(0x30));
                pc = 0x542429;
                continue;
            }
            0x542429 => {
                eax = 0x7FFF0000;
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = eax;
                if fl_a != fl_b { pc = 0x54243E; continue; }
                pc = 0x542433;
                continue;
            }
            0x542433 => {
                ecx = 0x7FFFFFFF;
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                pc = 0x542442;
                continue;
            }
            0x54243E => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x542442;
                continue;
            }
            0x542442 => {
                fl_a = self.m.r32(esi.wrapping_add(0x18)); fl_b = eax;
                if fl_a != fl_b { pc = 0x542452; continue; }
                pc = 0x542447;
                continue;
            }
            0x542447 => {
                eax = 0x7FFFFFFF;
                self.m.w32(esp.wrapping_add(0x20), (eax));
                pc = 0x542456;
                continue;
            }
            0x542452 => {
                eax = self.m.r32(esp.wrapping_add(0x20));
                pc = 0x542456;
                continue;
            }
            0x542456 => {
                esi = self.m.r32(esi.wrapping_add(8));
                ebx = self.m.r32(ebp);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebx.wrapping_add(0x48));
                fl_c = (((edi as i32) >> (16 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (0x10 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x542474);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x542474); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x542350, 0x542474);
                pc = 0x542A9E;
                continue;
            }
            0x542479 => {
                ecx = self.m.r32(esi.wrapping_add(0x14));
                edx = self.m.r32(esi.wrapping_add(0x10));
                eax = self.m.r32(ebp);
                eax = self.m.r32(eax.wrapping_add(0x4C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0xC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x542493);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x542493); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x542350, 0x542493);
                pc = 0x542A9E;
                continue;
            }
            0x542498 => {
                eax = self.m.r32(esi.wrapping_add(0xC));
                edi = self.m.r32(esp.wrapping_add(0x34));
                ecx = esp.wrapping_add(0x30);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(8));
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5424B1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542b10(&mut r) { self.gen_bt.push(0x5424B1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x542350, 0x5424B1);
                ecx = self.m.r32(esi.wrapping_add(0x14));
                edx = self.m.r32(esi.wrapping_add(0x10));
                pc = 0x5424B7;
                continue;
            }
            0x5424B7 => {
                eax = self.m.r32(ebp);
                eax = self.m.r32(eax.wrapping_add(0x4C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x34));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5424CD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5424CD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x542350, 0x5424CD);
                pc = 0x542A9E;
                continue;
            }
            0x5424D2 => {
                eax = self.m.r32(esi.wrapping_add(8));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x542564; continue; }
                pc = 0x5424DD;
                continue;
            }
            0x5424DD => {
                fl_a = (((eax & 0xFF) & 4) & 0xFF); fl_b = 0;
                edi = 0x542C70;
                if fl_a != 0 { pc = 0x5424EB; continue; }
                pc = 0x5424E6;
                continue;
            }
            0x5424E6 => {
                edi = 0x542BA0;
                pc = 0x5424EB;
                continue;
            }
            0x5424EB => {
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x14));
                edx = esp.wrapping_add(0x34);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0x10));
                eax = esp.wrapping_add(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0xC));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x44));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54250C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54250C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x542350, 0x54250C);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x542AA2; continue; }
                pc = 0x542514;
                continue;
            }
            0x542514 => {
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x18));
                edx = esp.wrapping_add(0x24);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0x10));
                eax = esp.wrapping_add(0x24);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0xC));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x44));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x542535);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x542535); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x542350, 0x542535);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x542AA2; continue; }
                pc = 0x54253D;
                continue;
            }
            0x54253D => {
                fl_a = (((self.m.r8(esi.wrapping_add(8)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x54254B; continue; }
                pc = 0x542543;
                continue;
            }
            0x542543 => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                pc = 0x54254B;
                continue;
            }
            0x54254B => {
                fl_a = (((self.m.r8(esi.wrapping_add(8)) as u32) & 2) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x542559; continue; }
                pc = 0x542551;
                continue;
            }
            0x542551 => {
                edx = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(esp.wrapping_add(0x30), (edx));
                pc = 0x542559;
                continue;
            }
            0x542559 => {
                ecx = self.m.r32(esi.wrapping_add(0x20));
                edx = self.m.r32(esi.wrapping_add(0x1C));
                pc = 0x5424B7;
                continue;
            }
            0x542564 => {
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x14));
                edx = esp.wrapping_add(0x34);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0x10));
                eax = esp.wrapping_add(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0xC));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x44));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x542588);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542ba0(&mut r) { self.gen_bt.push(0x542588); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x542350, 0x542588);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x542AA2; continue; }
                pc = 0x542590;
                continue;
            }
            0x542590 => {
                eax = self.m.r32(esi.wrapping_add(0x20));
                ecx = self.m.r32(esi.wrapping_add(0x1C));
                edx = self.m.r32(ebp);
                edx = self.m.r32(edx.wrapping_add(0x4C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x34));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x542A98;
                continue;
            }
            0x5425AB => {
                ecx = self.m.r32(esi.wrapping_add(0xC));
                edx = self.m.r32(esi.wrapping_add(8));
                eax = self.m.r32(ebp);
                eax = self.m.r32(eax.wrapping_add(0x30));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x10;
                esi = esi.wrapping_add(0x10);
                fl_a = esi; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5425C1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5425C1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x542350, 0x5425C1);
                pc = 0x542A9E;
                continue;
            }
            0x5425C6 => {
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x18));
                edx = esp.wrapping_add(0x34);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0x14));
                eax = esp.wrapping_add(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x44));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5425EA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542ba0(&mut r) { self.gen_bt.push(0x5425EA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x542350, 0x5425EA);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x542AA2; continue; }
                pc = 0x5425F2;
                continue;
            }
            0x5425F2 => {
                ebx = 1;
                fl_a = self.m.r32(esi.wrapping_add(8)); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x542A9E; continue; }
                pc = 0x542600;
                continue;
            }
            0x542600 => {
                edi = esi.wrapping_add(0x20);
                pc = 0x542603;
                continue;
            }
            0x542603 => {
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(edi.wrapping_add(4));
                edx = esp.wrapping_add(0x24);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(edi);
                eax = esp.wrapping_add(0x24);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi.wrapping_sub(4));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x44));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x542626);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542ba0(&mut r) { self.gen_bt.push(0x542626); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x542350, 0x542626);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x542A9E; continue; }
                pc = 0x54262E;
                continue;
            }
            0x54262E => {
                eax = self.m.r32(esi.wrapping_add(0xC));
                ecx = self.m.r32(esp.wrapping_add(0x20));
                edx = self.m.r32(ebp);
                edx = self.m.r32(edx.wrapping_add(0x38));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x20));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x38));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x20));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x542650);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x542650); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x542350, 0x542650);
                eax = self.m.r32(esp.wrapping_add(0x1C));
                ecx = self.m.r32(esp.wrapping_add(0x20));
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                self.m.w32(esp.wrapping_add(0x30), (ecx));
                let addo = 0xC;
                edi = edi.wrapping_add(0xC);
                fl_a = edi; fl_b = addo;
                fl_a = ebx; fl_b = self.m.r32(esi.wrapping_add(8));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x542603; continue; }
                pc = 0x54266B;
                continue;
            }
            0x54266B => {
                pc = 0x542A9E;
                continue;
            }
            0x542670 => {
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0x1C));
                eax = esp.wrapping_add(0x34);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x18));
                ecx = esp.wrapping_add(0x1C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x4C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x542694);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542ba0(&mut r) { self.gen_bt.push(0x542694); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x542350, 0x542694);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x542AA2; continue; }
                pc = 0x54269C;
                continue;
            }
            0x54269C => {
                ebx = 1;
                fl_a = self.m.r32(esi.wrapping_add(8)); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x542A9E; continue; }
                pc = 0x5426AA;
                continue;
            }
            0x5426AA => {
                edi = esi.wrapping_add(0x24);
                pc = 0x5426B0;
                continue;
            }
            0x5426B0 => {
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(edi.wrapping_add(4));
                eax = esp.wrapping_add(0x24);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi);
                ecx = esp.wrapping_add(0x24);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(edi.wrapping_sub(4));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x4C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5426D3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542ba0(&mut r) { self.gen_bt.push(0x5426D3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x542350, 0x5426D3);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x542A9E; continue; }
                pc = 0x5426DB;
                continue;
            }
            0x5426DB => {
                eax = self.m.r32(esi.wrapping_add(0x10));
                ecx = self.m.r32(esi.wrapping_add(0xC));
                edx = self.m.r32(ebp);
                edx = self.m.r32(edx.wrapping_add(0x34));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x24));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x24));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x3C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x24));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x542701);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x542701); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x542350, 0x542701);
                eax = self.m.r32(esp.wrapping_add(0x1C));
                ecx = self.m.r32(esp.wrapping_add(0x20));
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                self.m.w32(esp.wrapping_add(0x30), (ecx));
                let addo = 0xC;
                edi = edi.wrapping_add(0xC);
                fl_a = edi; fl_b = addo;
                fl_a = ebx; fl_b = self.m.r32(esi.wrapping_add(8));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5426B0; continue; }
                pc = 0x54271C;
                continue;
            }
            0x54271C => {
                pc = 0x542A9E;
                continue;
            }
            0x542721 => {
                ecx = self.m.r32(esi.wrapping_add(8));
                edi = self.m.r32(esp.wrapping_add(0x34));
                edx = esp.wrapping_add(0x30);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0xC));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54273A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542b10(&mut r) { self.gen_bt.push(0x54273A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x542350, 0x54273A);
                ecx = self.m.r32(esi.wrapping_add(8));
                eax = self.m.r32(esp.wrapping_add(0x14));
                ecx = ecx & 0xFFFF;
                fl_a = ecx; fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                ecx = self.m.r32(esp.wrapping_add(0x30));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                edx = self.m.r32(esi.wrapping_add(0xC));
                edx = edx & 0xFFFF;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = self.m.r32(ebp);
                self.m.w32(esp.wrapping_add(0x30), (ecx));
                edi = self.m.r32(esi.wrapping_add(0x1C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esi.wrapping_add(0x18));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esi.wrapping_add(0x14));
                esi = self.m.r32(esi.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x3C));
                ecx = ebp;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54277C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54277C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x542350, 0x54277C);
                pc = 0x542A9E;
                continue;
            }
            0x542781 => {
                fl_a = self.m.r32(esi.wrapping_add(8)); fl_b = 0;
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x14));
                edx = esp.wrapping_add(0x34);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0x10));
                eax = esp.wrapping_add(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0xC));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x44));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x54281C; continue; }
                pc = 0x5427A6;
                continue;
            }
            0x5427A6 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5427AB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542ba0(&mut r) { self.gen_bt.push(0x5427AB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x542350, 0x5427AB);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x542AA2; continue; }
                pc = 0x5427B3;
                continue;
            }
            0x5427B3 => {
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x18));
                edx = esp.wrapping_add(0x24);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0x10));
                eax = esp.wrapping_add(0x24);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0xC));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x44));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5427D7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542ba0(&mut r) { self.gen_bt.push(0x5427D7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x542350, 0x5427D7);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x542AA2; continue; }
                pc = 0x5427DF;
                continue;
            }
            0x5427DF => {
                fl_a = (((self.m.r8(esi.wrapping_add(8)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5427ED; continue; }
                pc = 0x5427E5;
                continue;
            }
            0x5427E5 => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                pc = 0x5427ED;
                continue;
            }
            0x5427ED => {
                fl_a = (((self.m.r8(esi.wrapping_add(8)) as u32) & 2) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5427FB; continue; }
                pc = 0x5427F3;
                continue;
            }
            0x5427F3 => {
                edx = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(esp.wrapping_add(0x30), (edx));
                pc = 0x5427FB;
                continue;
            }
            0x5427FB => {
                ecx = self.m.r32(esi.wrapping_add(0x20));
                edx = self.m.r32(esi.wrapping_add(0x1C));
                eax = self.m.r32(ebp);
                eax = self.m.r32(eax.wrapping_add(0x58));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x34));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x542817);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x542817); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x542350, 0x542817);
                pc = 0x542A9E;
                continue;
            }
            0x54281C => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x542821);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542ba0(&mut r) { self.gen_bt.push(0x542821); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x542350, 0x542821);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x542AA2; continue; }
                pc = 0x542829;
                continue;
            }
            0x542829 => {
                eax = self.m.r32(esi.wrapping_add(0x20));
                ecx = self.m.r32(esi.wrapping_add(0x1C));
                edx = self.m.r32(ebp);
                edx = self.m.r32(edx.wrapping_add(0x58));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x34));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x542A98;
                continue;
            }
            0x542844 => {
                ecx = self.m.r32(esi.wrapping_add(0x24));
                edx = self.m.r32(esi.wrapping_add(0x20));
                eax = self.m.r32(ebp);
                eax = self.m.r32(eax.wrapping_add(0x50));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x1C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0x18));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0xC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54286E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54286E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x542350, 0x54286E);
                pc = 0x542A9E;
                continue;
            }
            0x542873 => {
                fl_a = self.m.r32(esi.wrapping_add(8)); fl_b = 0;
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x14));
                edx = esp.wrapping_add(0x34);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0x10));
                eax = esp.wrapping_add(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0xC));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x44));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x542922; continue; }
                pc = 0x54289C;
                continue;
            }
            0x54289C => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5428A1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542ba0(&mut r) { self.gen_bt.push(0x5428A1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x542350, 0x5428A1);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x542AA2; continue; }
                pc = 0x5428A9;
                continue;
            }
            0x5428A9 => {
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x18));
                edx = esp.wrapping_add(0x24);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0x10));
                eax = esp.wrapping_add(0x24);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0xC));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x44));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5428CD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542ba0(&mut r) { self.gen_bt.push(0x5428CD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x542350, 0x5428CD);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x542AA2; continue; }
                pc = 0x5428D5;
                continue;
            }
            0x5428D5 => {
                fl_a = (((self.m.r8(esi.wrapping_add(8)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5428E3; continue; }
                pc = 0x5428DB;
                continue;
            }
            0x5428DB => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                pc = 0x5428E3;
                continue;
            }
            0x5428E3 => {
                fl_a = (((self.m.r8(esi.wrapping_add(8)) as u32) & 2) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5428F1; continue; }
                pc = 0x5428E9;
                continue;
            }
            0x5428E9 => {
                edx = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(esp.wrapping_add(0x30), (edx));
                pc = 0x5428F1;
                continue;
            }
            0x5428F1 => {
                ecx = self.m.r32(esi.wrapping_add(0x30));
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(ebp);
                eax = self.m.r32(eax.wrapping_add(0x50));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x28));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0x24));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x20));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0x1C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x44));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x2C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54291D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54291D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x542350, 0x54291D);
                pc = 0x542A9E;
                continue;
            }
            0x542922 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x542927);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542ba0(&mut r) { self.gen_bt.push(0x542927); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x542350, 0x542927);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x542AA2; continue; }
                pc = 0x54292F;
                continue;
            }
            0x54292F => {
                eax = self.m.r32(esi.wrapping_add(0x30));
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ebp);
                edx = self.m.r32(edx.wrapping_add(0x50));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x28));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x24));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x20));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x1C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x44));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54295B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54295B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x542350, 0x54295B);
                pc = 0x542A9E;
                continue;
            }
            0x542960 => {
                eax = esp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x10));
                ecx = esp.wrapping_add(0x34);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0xC));
                edx = esp.wrapping_add(0x1C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x48));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x542984);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542ba0(&mut r) { self.gen_bt.push(0x542984); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x542350, 0x542984);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x542AA2; continue; }
                pc = 0x54298C;
                continue;
            }
            0x54298C => {
                ecx = self.m.r32(esi.wrapping_add(0x20));
                edx = self.m.r32(esi.wrapping_add(0x1C));
                eax = self.m.r32(ebp);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x18));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x38));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x20));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax.wrapping_add(0x54));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5429AC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5429AC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x542350, 0x5429AC);
                pc = 0x542A9E;
                continue;
            }
            0x5429B1 => {
                eax = esp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0xC));
                ecx = esp.wrapping_add(0x34);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(8));
                edx = esp.wrapping_add(0x1C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x48));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5429D3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542ba0(&mut r) { self.gen_bt.push(0x5429D3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x542350, 0x5429D3);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x542AA2; continue; }
                pc = 0x5429DB;
                continue;
            }
            0x5429DB => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x14)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5429E5; continue; }
                pc = 0x5429E1;
                continue;
            }
            0x5429E1 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5429EC;
                continue;
            }
            0x5429E5 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                pc = 0x5429EC;
                continue;
            }
            0x5429EC => {
                ecx = self.m.r32(esi.wrapping_add(0x10));
                edx = self.m.r32(ebp);
                edx = self.m.r32(edx.wrapping_add(0x2C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x34));
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x542A03);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x542A03); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x542350, 0x542A03);
                pc = 0x542A9E;
                continue;
            }
            0x542A08 => {
                eax = esp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x18));
                ecx = esp.wrapping_add(0x34);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x14));
                edx = esp.wrapping_add(0x1C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x48));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x542A2C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542ba0(&mut r) { self.gen_bt.push(0x542A2C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x542350, 0x542A2C);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x542AA2; continue; }
                pc = 0x542A30;
                continue;
            }
            0x542A30 => {
                ecx = self.m.r32(esi.wrapping_add(0xC));
                edx = self.m.r32(esi.wrapping_add(8));
                eax = self.m.r32(ebp);
                eax = self.m.r32(eax.wrapping_add(0x40));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x34));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x1C));
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x542A52);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x542A52); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x542350, 0x542A52);
                pc = 0x542A9E;
                continue;
            }
            0x542A54 => {
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x18));
                edx = esp.wrapping_add(0x34);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0x14));
                eax = esp.wrapping_add(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x44));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x542A78);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542ba0(&mut r) { self.gen_bt.push(0x542A78); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x542350, 0x542A78);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x542AA2; continue; }
                pc = 0x542A7C;
                continue;
            }
            0x542A7C => {
                eax = self.m.r32(esi.wrapping_add(0xC));
                ecx = self.m.r32(esi.wrapping_add(8));
                edx = self.m.r32(ebp);
                edx = self.m.r32(edx.wrapping_add(0x44));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x34));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                pc = 0x542A98;
                continue;
            }
            0x542A98 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x542A9E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x542A9E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x542350, 0x542A9E);
                pc = 0x542A9E;
                continue;
            }
            0x542A9E => {
                ebx = self.m.r32(esp.wrapping_add(0x24));
                pc = 0x542AA2;
                continue;
            }
            0x542AA2 => {
                esi = self.m.r32(esp.wrapping_add(0x28));
                fl_a = ebx; fl_b = 1;
                ebx = ebx.wrapping_sub(1);
                fl_a = esi; fl_b = 4;
                esi = esi.wrapping_sub(4);
                fl_a = ebx & ebx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x24), (ebx));
                self.m.w32(esp.wrapping_add(0x28), (esi));
                if (fl_a as i32) >= 0 { pc = 0x542398; continue; }
                pc = 0x542ABC;
                continue;
            }
            0x542ABC => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x1C;
                esp = esp.wrapping_add(0x1C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x542b10 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_542b10(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x542B10, 0);
        let mut pc = 0x542B10u32;
        loop {
            match pc {
            0x542B10 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(edi);
                ecx = ecx & 0xFFFF0000;
                fl_a = ecx; fl_b = 0;
                eax = eax & 0xFFFF0000;
                fl_a = eax; fl_b = 0;
                edx = ecx;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x542B3C; continue; }
                pc = 0x542B2D;
                continue;
            }
            0x542B2D => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x542B49; continue; }
                pc = 0x542B31;
                continue;
            }
            0x542B31 => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x542B49; continue; }
                pc = 0x542B35;
                continue;
            }
            0x542B35 => {
                ecx = 0x80000000;
                pc = 0x542B49;
                continue;
            }
            0x542B3C => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x542B49; continue; }
                pc = 0x542B40;
                continue;
            }
            0x542B40 => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x542B49; continue; }
                pc = 0x542B44;
                continue;
            }
            0x542B44 => {
                ecx = 0x7FFFFFFF;
                pc = 0x542B49;
                continue;
            }
            0x542B49 => {
                eax = self.m.r32(esp.wrapping_add(0xC));
                self.m.w32(eax, (ecx));
                eax = self.m.r32(edi.wrapping_add(4));
                esi = esi & 0xFFFF0000;
                fl_a = esi; fl_b = 0;
                edx = esi;
                eax = eax & 0xFFFF0000;
                fl_a = eax; fl_b = 0;
                ecx = edx;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x542B7B; continue; }
                pc = 0x542B67;
                continue;
            }
            0x542B67 => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x542B8F; continue; }
                pc = 0x542B6B;
                continue;
            }
            0x542B6B => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x542B8F; continue; }
                pc = 0x542B6F;
                continue;
            }
            0x542B6F => {
                eax = 0x80000000;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebx, (eax));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x542B7B => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x542B8F; continue; }
                pc = 0x542B7F;
                continue;
            }
            0x542B7F => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x542B8F; continue; }
                pc = 0x542B83;
                continue;
            }
            0x542B83 => {
                eax = 0x7FFFFFFF;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebx, (eax));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x542B8F => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebx, (ecx));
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

    /// WA 0x542ba0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_542ba0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x542BA0, 0);
        let mut pc = 0x542BA0u32;
        loop {
            match pc {
            0x542BA0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(8));
                edx = self.m.r32(ecx);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = eax & 0xFFFF0000;
                fl_a = eax; fl_b = 0;
                edx = edx & 0xFFFF0000;
                fl_a = edx; fl_b = 0;
                esi = eax;
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                fl_a = eax & eax; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) >= 0 { pc = 0x542BD1; continue; }
                pc = 0x542BC2;
                continue;
            }
            0x542BC2 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x542BDE; continue; }
                pc = 0x542BC6;
                continue;
            }
            0x542BC6 => {
                fl_a = esi & esi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x542BDE; continue; }
                pc = 0x542BCA;
                continue;
            }
            0x542BCA => {
                esi = 0x80000000;
                pc = 0x542BDE;
                continue;
            }
            0x542BD1 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x542BDE; continue; }
                pc = 0x542BD5;
                continue;
            }
            0x542BD5 => {
                fl_a = esi & esi; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x542BDE; continue; }
                pc = 0x542BD9;
                continue;
            }
            0x542BD9 => {
                esi = 0x7FFFFFFF;
                pc = 0x542BDE;
                continue;
            }
            0x542BDE => {
                eax = self.m.r32(ebp.wrapping_add(0xC));
                ecx = self.m.r32(ecx.wrapping_add(4));
                eax = eax & 0xFFFF0000;
                fl_a = eax; fl_b = 0;
                ecx = ecx & 0xFFFF0000;
                fl_a = ecx; fl_b = 0;
                edx = eax;
                fl_a = edx; fl_b = ecx;
                edx = edx.wrapping_sub(ecx);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x542C06; continue; }
                pc = 0x542BF7;
                continue;
            }
            0x542BF7 => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x542C13; continue; }
                pc = 0x542BFB;
                continue;
            }
            0x542BFB => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x542C13; continue; }
                pc = 0x542BFF;
                continue;
            }
            0x542BFF => {
                ebx = 0x80000000;
                pc = 0x542C15;
                continue;
            }
            0x542C06 => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x542C13; continue; }
                pc = 0x542C0A;
                continue;
            }
            0x542C0A => {
                fl_a = edx & edx; fl_b = 0;
                ebx = 0x7FFFFFFF;
                if (fl_a as i32) < 0 { pc = 0x542C15; continue; }
                pc = 0x542C13;
                continue;
            }
            0x542C13 => {
                ebx = edx;
                pc = 0x542C15;
                continue;
            }
            0x542C15 => {
                eax = self.m.r32(ebp.wrapping_add(0x10));
                let addo = 0x1000000;
                eax = eax.wrapping_add(0x1000000);
                fl_a = eax; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x542C2C; continue; }
                pc = 0x542C21;
                continue;
            }
            0x542C21 => {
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
            0x542C2C => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1000000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x542C37);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x542C37); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x542BA0, 0x542C37);
                edi = self.m.r32(ebp.wrapping_add(0x1C));
                ecx = eax;
                eax = esi;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                self.m.w32(edi, (ecx));
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                self.m.w32(ecx, (eax));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = ebx;
                { let p = (eax as i32 as i64) * (self.m.r32(edi) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(ebp.wrapping_add(0x18));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(edx, (eax));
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

    /// WA 0x542c70 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_542c70(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x542C70, 0);
        let mut pc = 0x542C70u32;
        loop {
            match pc {
            0x542C70 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0x10));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x1000000;
                eax = eax.wrapping_add(0x1000000);
                fl_a = eax; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                if (fl_a as i32) > 0 { pc = 0x542C93; continue; }
                pc = 0x542C88;
                continue;
            }
            0x542C88 => {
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
            0x542C93 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1000000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x542C9E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x542C9E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x542C70, 0x542C9E);
                ebx = self.m.r32(ebp.wrapping_add(0x1C));
                ecx = eax;
                self.m.w32(ebx, (ecx));
                eax = self.m.r32(esi);
                edi = self.m.r32(esi.wrapping_add(8));
                eax = eax & 0xFFFF0000;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(ebp.wrapping_add(8));
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                ecx = edx;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x542CD6; continue; }
                pc = 0x542CC7;
                continue;
            }
            0x542CC7 => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x542CE3; continue; }
                pc = 0x542CCB;
                continue;
            }
            0x542CCB => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x542CE3; continue; }
                pc = 0x542CCF;
                continue;
            }
            0x542CCF => {
                ecx = 0x80000000;
                pc = 0x542CE3;
                continue;
            }
            0x542CD6 => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x542CE3; continue; }
                pc = 0x542CDA;
                continue;
            }
            0x542CDA => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x542CE3; continue; }
                pc = 0x542CDE;
                continue;
            }
            0x542CDE => {
                ecx = 0x7FFFFFFF;
                pc = 0x542CE3;
                continue;
            }
            0x542CE3 => {
                eax = self.m.r32(ebp.wrapping_add(0x14));
                self.m.w32(eax, (ecx));
                ecx = self.m.r32(esi.wrapping_add(0xC));
                eax = self.m.r32(esi.wrapping_add(4));
                eax = eax & 0xFFFF0000;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                { let p = (eax as i32 as i64) * (self.m.r32(ebx) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(ebp.wrapping_add(0xC));
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                ecx = edx;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x542D2B; continue; }
                pc = 0x542D0B;
                continue;
            }
            0x542D0B => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x542D38; continue; }
                pc = 0x542D0F;
                continue;
            }
            0x542D0F => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x542D38; continue; }
                pc = 0x542D13;
                continue;
            }
            0x542D13 => {
                edx = self.m.r32(ebp.wrapping_add(0x18));
                ecx = 0x80000000;
                self.m.w32(edx, (ecx));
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
            0x542D2B => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x542D38; continue; }
                pc = 0x542D2F;
                continue;
            }
            0x542D2F => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x542D38; continue; }
                pc = 0x542D33;
                continue;
            }
            0x542D33 => {
                ecx = 0x7FFFFFFF;
                pc = 0x542D38;
                continue;
            }
            0x542D38 => {
                edx = self.m.r32(ebp.wrapping_add(0x18));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(edx, (ecx));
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

    /// WA 0x542d50 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_542d50(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x542D50, 0);
        let mut pc = 0x542D50u32;
        loop {
            match pc {
            0x542D50 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0xC));
                let addo = 0x1000000;
                eax = eax.wrapping_add(0x1000000);
                fl_a = eax; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                if (fl_a as i32) <= 0 { pc = 0x542E50; continue; }
                pc = 0x542D66;
                continue;
            }
            0x542D66 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1000000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x542D71);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x542D71); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x542D50, 0x542D71);
                ebx = eax;
                eax = self.m.r32(edi);
                eax = eax & 0xFFFF0000;
                fl_a = eax; fl_b = 0;
                ecx = esi;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_a = esi & esi; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x542D91; continue; }
                pc = 0x542D82;
                continue;
            }
            0x542D82 => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x542D9E; continue; }
                pc = 0x542D86;
                continue;
            }
            0x542D86 => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x542D9E; continue; }
                pc = 0x542D8A;
                continue;
            }
            0x542D8A => {
                ecx = 0x80000000;
                pc = 0x542D9E;
                continue;
            }
            0x542D91 => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x542D9E; continue; }
                pc = 0x542D95;
                continue;
            }
            0x542D95 => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x542D9E; continue; }
                pc = 0x542D99;
                continue;
            }
            0x542D99 => {
                ecx = 0x7FFFFFFF;
                pc = 0x542D9E;
                continue;
            }
            0x542D9E => {
                esi = self.m.r32(edi.wrapping_add(8));
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                fl_a = ecx & ecx; fl_b = 0;
                edx = eax.wrapping_add(ecx.wrapping_mul(1));
                if (fl_a as i32) >= 0 { pc = 0x542DC6; continue; }
                pc = 0x542DB5;
                continue;
            }
            0x542DB5 => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x542DC4; continue; }
                pc = 0x542DB9;
                continue;
            }
            0x542DB9 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x542DC4; continue; }
                pc = 0x542DBD;
                continue;
            }
            0x542DBD => {
                eax = 0x80000000;
                pc = 0x542DD7;
                continue;
            }
            0x542DC4 => {
                fl_a = ecx & ecx; fl_b = 0;
                pc = 0x542DC6;
                continue;
            }
            0x542DC6 => {
                if (fl_a as i32) <= 0 { pc = 0x542DD5; continue; }
                pc = 0x542DC8;
                continue;
            }
            0x542DC8 => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x542DD5; continue; }
                pc = 0x542DCC;
                continue;
            }
            0x542DCC => {
                fl_a = edx & edx; fl_b = 0;
                eax = 0x7FFFFFFF;
                if (fl_a as i32) < 0 { pc = 0x542DD7; continue; }
                pc = 0x542DD5;
                continue;
            }
            0x542DD5 => {
                eax = edx;
                pc = 0x542DD7;
                continue;
            }
            0x542DD7 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(ecx, (eax));
                eax = self.m.r32(edi.wrapping_add(4));
                eax = eax & 0xFFFF0000;
                fl_a = eax; fl_b = 0;
                ecx = ebp;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_a = ebp & ebp; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x542DFC; continue; }
                pc = 0x542DED;
                continue;
            }
            0x542DED => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x542E09; continue; }
                pc = 0x542DF1;
                continue;
            }
            0x542DF1 => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x542E09; continue; }
                pc = 0x542DF5;
                continue;
            }
            0x542DF5 => {
                ecx = 0x80000000;
                pc = 0x542E09;
                continue;
            }
            0x542DFC => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x542E09; continue; }
                pc = 0x542E00;
                continue;
            }
            0x542E00 => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x542E09; continue; }
                pc = 0x542E04;
                continue;
            }
            0x542E04 => {
                ecx = 0x7FFFFFFF;
                pc = 0x542E09;
                continue;
            }
            0x542E09 => {
                esi = self.m.r32(edi.wrapping_add(0xC));
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                fl_a = ecx & ecx; fl_b = 0;
                edx = eax.wrapping_add(ecx.wrapping_mul(1));
                if (fl_a as i32) >= 0 { pc = 0x542E3B; continue; }
                pc = 0x542E20;
                continue;
            }
            0x542E20 => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x542E39; continue; }
                pc = 0x542E24;
                continue;
            }
            0x542E24 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x542E39; continue; }
                pc = 0x542E28;
                continue;
            }
            0x542E28 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                edx = 0x80000000;
                self.m.w32(eax, (edx));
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
            0x542E39 => {
                fl_a = ecx & ecx; fl_b = 0;
                pc = 0x542E3B;
                continue;
            }
            0x542E3B => {
                if (fl_a as i32) <= 0 { pc = 0x542E4A; continue; }
                pc = 0x542E3D;
                continue;
            }
            0x542E3D => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x542E4A; continue; }
                pc = 0x542E41;
                continue;
            }
            0x542E41 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x542E4A; continue; }
                pc = 0x542E45;
                continue;
            }
            0x542E45 => {
                edx = 0x7FFFFFFF;
                pc = 0x542E4A;
                continue;
            }
            0x542E4A => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                self.m.w32(eax, (edx));
                pc = 0x542E50;
                continue;
            }
            0x542E50 => {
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

    /// WA 0x542e60 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_542e60(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x542E60, 0);
        let mut pc = 0x542E60u32;
        loop {
            match pc {
            0x542E60 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x10));
                ecx = ecx & 0xFFFF0000;
                fl_a = ecx; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(eax.wrapping_add(4));
                ebx = 0x10000;
                fl_a = ebx; fl_b = ebp;
                ebx = ebx.wrapping_sub(ebp);
                eax = ecx;
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0xC), (eax));
                eax = self.m.r32(esi);
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ebp as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(esp.wrapping_add(0xC));
                ebp = edx.wrapping_add(eax.wrapping_mul(1));
                edi = edi & 0xFFFF0000;
                fl_a = edi; fl_b = 0;
                eax = edi;
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                ebx = eax;
                eax = self.m.r32(esi.wrapping_add(4));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (self.m.r32(esp.wrapping_add(0x14)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = eax;
                ebx = ebx.wrapping_add(eax);
                fl_a = ebx; fl_b = addo;
                eax = ecx;
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x3333;
                self.m.w32(esi, (ebp));
                self.m.w32(esi.wrapping_add(4), (ebx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x542ED5; continue; }
                pc = 0x542ED3;
                continue;
            }
            0x542ED3 => {
                self.m.w32(esi, (ecx));
                pc = 0x542ED5;
                continue;
            }
            0x542ED5 => {
                eax = edi;
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x3333;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x542EE8; continue; }
                pc = 0x542EE5;
                continue;
            }
            0x542EE5 => {
                self.m.w32(esi.wrapping_add(4), (edi));
                pc = 0x542EE8;
                continue;
            }
            0x542EE8 => {
                fl_a = self.m.r32(esi); fl_b = ecx;
                if fl_a != fl_b { pc = 0x542EFD; continue; }
                pc = 0x542EEC;
                continue;
            }
            0x542EEC => {
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = edi;
                if fl_a != fl_b { pc = 0x542EFD; continue; }
                pc = 0x542EF1;
                continue;
            }
            0x542EF1 => {
                eax = 1;
                edi = self.m.r32(esp);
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
            0x542EFD => {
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
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x542f10 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_542f10(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x542F10, 0);
        let mut pc = 0x542F10u32;
        loop {
            match pc {
            0x542F10 => {
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                ecx = eax;
                eax = self.m.r32(esp.wrapping_add(0x10));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(esp.wrapping_add(0x14));
                fl_c = (((ecx as i32) >> (1 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (1 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x20));
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                fl_a = edi; fl_b = ecx;
                edi = edi.wrapping_sub(ecx);
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                eax = self.m.r32(ebx);
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x542F4D; continue; }
                pc = 0x542F49;
                continue;
            }
            0x542F49 => {
                self.m.w32(ebx, (edx));
                pc = 0x542F53;
                continue;
            }
            0x542F4D => {
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x542F53; continue; }
                pc = 0x542F51;
                continue;
            }
            0x542F51 => {
                self.m.w32(ebx, (edi));
                pc = 0x542F53;
                continue;
            }
            0x542F53 => {
                eax = self.m.r32(ebx.wrapping_add(4));
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x542F63; continue; }
                pc = 0x542F5A;
                continue;
            }
            0x542F5A => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebx.wrapping_add(4), (ecx));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x542F63 => {
                fl_a = eax; fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x542F6A; continue; }
                pc = 0x542F67;
                continue;
            }
            0x542F67 => {
                self.m.w32(ebx.wrapping_add(4), (esi));
                pc = 0x542F6A;
                continue;
            }
            0x542F6A => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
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

    /// WA 0x542f70 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_542f70(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x542F70, 0);
        let mut pc = 0x542F70u32;
        loop {
            match pc {
            0x542F70 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                ecx = eax;
                eax = self.m.r32(esp.wrapping_add(8));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x10));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x1C));
                fl_c = (((ecx as i32) >> (1 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (1 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(edi);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx.wrapping_sub(0x80000000);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = edx; fl_b = esi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x542FA8; continue; }
                pc = 0x542F9E;
                continue;
            }
            0x542F9E => {
                self.m.w32(esp.wrapping_add(0x20), (0x80000000));
                pc = 0x542FB0;
                continue;
            }
            0x542FA8 => {
                esi = edx;
                fl_a = esi; fl_b = ecx;
                esi = esi.wrapping_sub(ecx);
                self.m.w32(esp.wrapping_add(0x20), (esi));
                pc = 0x542FB0;
                continue;
            }
            0x542FB0 => {
                esi = 0x7FFFFFFF;
                fl_a = esi; fl_b = ecx;
                esi = esi.wrapping_sub(ecx);
                fl_a = edx; fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x542FC5; continue; }
                pc = 0x542FBB;
                continue;
            }
            0x542FBB => {
                self.m.w32(esp.wrapping_add(0x18), (0x7FFFFFFF));
                pc = 0x542FCB;
                continue;
            }
            0x542FC5 => {
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x18), (edx));
                pc = 0x542FCB;
                continue;
            }
            0x542FCB => {
                ecx = self.m.r32(edi.wrapping_add(4));
                edx = eax.wrapping_sub(0x80000000);
                fl_a = ecx; fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x542FE2; continue; }
                pc = 0x542FD8;
                continue;
            }
            0x542FD8 => {
                self.m.w32(esp.wrapping_add(0x14), (0x80000000));
                pc = 0x542FEA;
                continue;
            }
            0x542FE2 => {
                edx = ecx;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                self.m.w32(esp.wrapping_add(0x14), (edx));
                pc = 0x542FEA;
                continue;
            }
            0x542FEA => {
                edx = 0x7FFFFFFF;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                fl_a = ecx; fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x542FFF; continue; }
                pc = 0x542FF5;
                continue;
            }
            0x542FF5 => {
                self.m.w32(esp.wrapping_add(0xC), (0x7FFFFFFF));
                pc = 0x543005;
                continue;
            }
            0x542FFF => {
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0xC), (ecx));
                pc = 0x543005;
                continue;
            }
            0x543005 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x20));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x20)));
                ecx = ebp;
                fl_a = ecx; fl_b = ebx;
                ecx = ecx.wrapping_sub(ebx);
                fl_a = ecx; fl_b = eax;
                esi = 0x10000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x543023; continue; }
                pc = 0x54301A;
                continue;
            }
            0x54301A => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x543021);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x543021); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x542F70, 0x543021);
                esi = eax;
                pc = 0x543023;
                continue;
            }
            0x543023 => {
                eax = self.m.r32(esp.wrapping_add(0xC));
                ecx = self.m.r32(esp.wrapping_add(0x24));
                edx = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x14));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x14)));
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                fl_a = ecx; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54304A; continue; }
                pc = 0x543039;
                continue;
            }
            0x543039 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x543040);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x543040); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x542F70, 0x543040);
                fl_a = esi; fl_b = eax;
                edx = self.m.r32(esp.wrapping_add(0x1C));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54304A; continue; }
                pc = 0x543048;
                continue;
            }
            0x543048 => {
                esi = eax;
                pc = 0x54304A;
                continue;
            }
            0x54304A => {
                fl_a = esi; fl_b = 0x10000;
                if fl_a == fl_b { pc = 0x5430A5; continue; }
                pc = 0x543052;
                continue;
            }
            0x543052 => {
                ecx = self.m.r32(edi);
                eax = ebx;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                ebx = eax;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = ebp;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                ebp = eax;
                eax = self.m.r32(esp.wrapping_add(0x1C));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = ecx;
                ebx = ebx.wrapping_add(ecx);
                fl_a = ebx; fl_b = addo;
                let addo = ecx;
                ebp = ebp.wrapping_add(ecx);
                fl_a = ebp; fl_b = addo;
                ecx = self.m.r32(edi.wrapping_add(4));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                eax = self.m.r32(esp.wrapping_add(0x24));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(esp.wrapping_add(0x1C));
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                pc = 0x5430A9;
                continue;
            }
            0x5430A5 => {
                eax = self.m.r32(esp.wrapping_add(0x24));
                pc = 0x5430A9;
                continue;
            }
            0x5430A9 => {
                ecx = self.m.r32(esp.wrapping_add(0x20));
                fl_a = ebx; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5430B7; continue; }
                pc = 0x5430B1;
                continue;
            }
            0x5430B1 => {
                fl_a = ebx; fl_b = ecx;
                ebx = ebx.wrapping_sub(ecx);
                let addo = ebx;
                { let v = (self.m.r32(edi).wrapping_add(ebx)); self.m.w32(edi, v); }
                fl_a = self.m.r32(edi); fl_b = addo;
                pc = 0x5430C3;
                continue;
            }
            0x5430B7 => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                fl_a = ebp; fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5430C3; continue; }
                pc = 0x5430BF;
                continue;
            }
            0x5430BF => {
                fl_a = ebp; fl_b = ecx;
                ebp = ebp.wrapping_sub(ecx);
                let addo = ebp;
                { let v = (self.m.r32(edi).wrapping_add(ebp)); self.m.w32(edi, v); }
                fl_a = self.m.r32(edi); fl_b = addo;
                pc = 0x5430C3;
                continue;
            }
            0x5430C3 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                fl_a = edx; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5430D7; continue; }
                pc = 0x5430CB;
                continue;
            }
            0x5430CB => {
                fl_a = edx; fl_b = ecx;
                edx = edx.wrapping_sub(ecx);
                let addo = edx;
                { let v = (self.m.r32(edi.wrapping_add(4)).wrapping_add(edx)); self.m.w32(edi.wrapping_add(4), v); }
                fl_a = self.m.r32(edi.wrapping_add(4)); fl_b = addo;
                esi = self.m.r32(esp);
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
            0x5430D7 => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5430E4; continue; }
                pc = 0x5430DF;
                continue;
            }
            0x5430DF => {
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                let addo = eax;
                { let v = (self.m.r32(edi.wrapping_add(4)).wrapping_add(eax)); self.m.w32(edi.wrapping_add(4), v); }
                fl_a = self.m.r32(edi.wrapping_add(4)); fl_b = addo;
                pc = 0x5430E4;
                continue;
            }
            0x5430E4 => {
                esi = self.m.r32(esp);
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
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5430f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5430f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5430F0, 0);
        let mut pc = 0x5430F0u32;
        loop {
            match pc {
            0x5430F0 => {
                ecx = self.m.r32(eax);
                fl_a = self.m.r32(esp.wrapping_add(4)); fl_b = ecx;
                { let v = (self.m.r32(esp.wrapping_add(4)).wrapping_sub(ecx)); self.m.w32(esp.wrapping_add(4), v); }
                fl_a = esp; fl_b = 0x18;
                esp = esp.wrapping_sub(0x18);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x28));
                fl_a = ebp; fl_b = self.m.r32(eax.wrapping_add(4));
                ebp = ebp.wrapping_sub(self.m.r32(eax.wrapping_add(4)));
                eax = self.m.r32(esp.wrapping_add(0x2C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x543117);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db610(&mut r) { self.gen_bt.push(0x543117); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5430F0, 0x543117);
                ecx = eax;
                eax = self.m.r32(esp.wrapping_add(0x38));
                esi = edx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x543129);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db650(&mut r) { self.gen_bt.push(0x543129); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5430F0, 0x543129);
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x54313D; continue; }
                pc = 0x54312D;
                continue;
            }
            0x54312D => {
                if (fl_a as i32) > 0 { pc = 0x543136; continue; }
                pc = 0x54312F;
                continue;
            }
            0x54312F => {
                fl_a = eax; fl_b = 0x7FFFFFFF;
                if fl_a <= fl_b { pc = 0x54313D; continue; }
                pc = 0x543136;
                continue;
            }
            0x543136 => {
                ebx = 0x7FFFFFFF;
                pc = 0x543154;
                continue;
            }
            0x54313D => {
                fl_a = edx; fl_b = 0xFFFFFFFF;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x543152; continue; }
                pc = 0x543142;
                continue;
            }
            0x543142 => {
                if (fl_a as i32) < (fl_b as i32) { pc = 0x54314B; continue; }
                pc = 0x543144;
                continue;
            }
            0x543144 => {
                fl_a = eax; fl_b = 0x80000001;
                if fl_a >= fl_b { pc = 0x543152; continue; }
                pc = 0x54314B;
                continue;
            }
            0x54314B => {
                ebx = 0x80000001;
                pc = 0x543154;
                continue;
            }
            0x543152 => {
                ebx = eax;
                pc = 0x543154;
                continue;
            }
            0x543154 => {
                eax = ebx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = eax;
                ecx = ecx ^ edx;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                eax = 0xDDB3;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x543175);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db610(&mut r) { self.gen_bt.push(0x543175); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5430F0, 0x543175);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x543183);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db650(&mut r) { self.gen_bt.push(0x543183); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5430F0, 0x543183);
                esi = eax;
                edi = edx;
                eax = ebp;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x543193);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db610(&mut r) { self.gen_bt.push(0x543193); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5430F0, 0x543193);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5431A1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db650(&mut r) { self.gen_bt.push(0x5431A1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5430F0, 0x5431A1);
                self.m.w32(esp.wrapping_add(0x10), (eax));
                self.m.w32(esp.wrapping_add(0x14), (edx));
                eax = ebx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(esp.wrapping_add(0x2C));
                ebx = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((ebx as i32) >> (1 - 1)) as u32) & 1;
                ebx = (((ebx as i32) >> (1 & 31)) as u32);
                fl_a = ebx; fl_b = 0;
                eax = ebx.wrapping_add(edx.wrapping_mul(1));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = eax;
                self.m.w32(esp.wrapping_add(0x34), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5431D0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db610(&mut r) { self.gen_bt.push(0x5431D0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5430F0, 0x5431D0);
                self.m.w32(esp.wrapping_add(0x18), (eax));
                eax = self.m.r32(esp.wrapping_add(0x24));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x2C), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5431E5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db610(&mut r) { self.gen_bt.push(0x5431E5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5430F0, 0x5431E5);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5431F3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db650(&mut r) { self.gen_bt.push(0x5431F3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5430F0, 0x5431F3);
                let addo = self.m.r32(esp.wrapping_add(0x10));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x10)));
                fl_a = eax; fl_b = addo;
                ecx = self.m.r32(esp.wrapping_add(0x18));
                edx = edx.wrapping_add(self.m.r32(esp.wrapping_add(0x14))).wrapping_add((fl_a < fl_b) as u32);
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                edx = edx.wrapping_add(edi).wrapping_add((fl_a < fl_b) as u32);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x24));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x543210);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db650(&mut r) { self.gen_bt.push(0x543210); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5430F0, 0x543210);
                ebp = eax;
                fl_a = ebp; fl_b = 0x10000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54321F; continue; }
                pc = 0x54321A;
                continue;
            }
            0x54321A => {
                ebp = 0x10000;
                pc = 0x54321F;
                continue;
            }
            0x54321F => {
                eax = ebx;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x2C));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x2C)));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54322F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db610(&mut r) { self.gen_bt.push(0x54322F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5430F0, 0x54322F);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54323D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db650(&mut r) { self.gen_bt.push(0x54323D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5430F0, 0x54323D);
                let addo = self.m.r32(esp.wrapping_add(0x10));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x10)));
                fl_a = eax; fl_b = addo;
                edx = edx.wrapping_add(self.m.r32(esp.wrapping_add(0x14))).wrapping_add((fl_a < fl_b) as u32);
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                edx = edx.wrapping_add(edi).wrapping_add((fl_a < fl_b) as u32);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x20));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x20));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54325A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db650(&mut r) { self.gen_bt.push(0x54325A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5430F0, 0x54325A);
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x543266; continue; }
                pc = 0x543261;
                continue;
            }
            0x543261 => {
                eax = 0x10000;
                pc = 0x543266;
                continue;
            }
            0x543266 => {
                fl_a = ebp; fl_b = eax;
                ecx = ebp;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x54326E; continue; }
                pc = 0x54326C;
                continue;
            }
            0x54326C => {
                ecx = eax;
                pc = 0x54326E;
                continue;
            }
            0x54326E => {
                edx = self.m.r32(esp.wrapping_add(0x3C));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                self.m.w32(edx, (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x38));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ecx, (eax));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x1C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x543290 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_543290(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x543290, 0);
        let mut pc = 0x543290u32;
        loop {
            match pc {
            0x543290 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5432A0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5432A0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x543290, 0x5432A0);
                eax = (self.m.r8(esi.wrapping_add(edi.wrapping_mul(1))) as u32);
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                edx = ebx.wrapping_sub(1);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = edx;
                self.m.w8(esi.wrapping_add(edi.wrapping_mul(1)), (0) as u8);
                if fl_a >= fl_b { pc = 0x5432C4; continue; }
                pc = 0x5432B4;
                continue;
            }
            0x5432B4 => {
                edi = (self.m.r8(eax.wrapping_add(esi.wrapping_mul(1))) as u32);
                ecx = eax.wrapping_add(esi.wrapping_mul(1));
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = edx;
                self.m.w8(ecx, (0) as u8);
                if fl_a < fl_b { pc = 0x5432B4; continue; }
                pc = 0x5432C4;
                continue;
            }
            0x5432C4 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = edx;
                ecx = (ecx & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | (((ecx & 0xFF)) & 0xFF);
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

    /// WA 0x5432e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5432e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5432E0, 0);
        let mut pc = 0x5432E0u32;
        loop {
            match pc {
            0x5432E0 => {
                fl_a = esp; fl_b = 0x5E0;
                esp = esp.wrapping_sub(0x5E0);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x5E8));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x5F0));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                eax = self.m.r32(ebx);
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0xFFFFFFFE;
                if fl_a != fl_b { pc = 0x5451D9; continue; }
                pc = 0x54330C;
                continue;
            }
            0x54330C => {
                fl_a = self.m.r32(ebx.wrapping_add(0x18)); fl_b = 0;
                if fl_a == fl_b { pc = 0x543362; continue; }
                pc = 0x543312;
                continue;
            }
            0x543312 => {
                fl_a = edi; fl_b = 0x400;
                if fl_a != fl_b { pc = 0x5451D9; continue; }
                pc = 0x54331E;
                continue;
            }
            0x54331E => {
                fl_a = self.m.r32(eax.wrapping_add(0x2C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x54334E; continue; }
                pc = 0x543324;
                continue;
            }
            0x543324 => {
                edx = self.m.r32(eax.wrapping_add(0x354));
                eax = self.m.r32(edx.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x543335);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x543335); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5432E0, 0x543335);
                ecx = self.m.r32(ebx);
                edx = self.m.r32(ecx.wrapping_add(0x358));
                eax = self.m.r32(edx.wrapping_add(8));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54334B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x54334B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5432E0, 0x54334B);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x54334E;
                continue;
            }
            0x54334E => {
                self.m.w32(ebx.wrapping_add(0x18), (0));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x5E0;
                esp = esp.wrapping_add(0x5E0);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x543362 => {
                fl_a = edi; fl_b = 0x22F;
                if fl_a < fl_b { pc = 0x54341D; continue; }
                pc = 0x54336E;
                continue;
            }
            0x54336E => {
                eax = 0x22F;
                ecx = 0x667C18;
                edx = ebp;
                pc = 0x543380;
                continue;
            }
            0x543380 => {
                esi = self.m.r32(edx);
                fl_a = esi; fl_b = self.m.r32(ecx);
                if fl_a != fl_b { pc = 0x543398; continue; }
                pc = 0x543386;
                continue;
            }
            0x543386 => {
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = 4;
                if fl_a >= fl_b { pc = 0x543380; continue; }
                pc = 0x543394;
                continue;
            }
            0x543394 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5433F5; continue; }
                pc = 0x543398;
                continue;
            }
            0x543398 => {
                ebp = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x5433E7; continue; }
                pc = 0x5433A2;
                continue;
            }
            0x5433A2 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5433F5; continue; }
                pc = 0x5433AF;
                continue;
            }
            0x5433AF => {
                ebp = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x5433E7; continue; }
                pc = 0x5433B9;
                continue;
            }
            0x5433B9 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5433F5; continue; }
                pc = 0x5433C6;
                continue;
            }
            0x5433C6 => {
                ebp = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x5433E7; continue; }
                pc = 0x5433D0;
                continue;
            }
            0x5433D0 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5433F5; continue; }
                pc = 0x5433DD;
                continue;
            }
            0x5433DD => {
                ecx = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = ecx;
                esi = esi.wrapping_sub(ecx);
                if fl_a == fl_b { pc = 0x5433F5; continue; }
                pc = 0x5433E7;
                continue;
            }
            0x5433E7 => {
                fl_a = esi & esi; fl_b = 0;
                eax = 1;
                if (fl_a as i32) > 0 { pc = 0x5433F7; continue; }
                pc = 0x5433F0;
                continue;
            }
            0x5433F0 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5433F7;
                continue;
            }
            0x5433F5 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5433F7;
                continue;
            }
            0x5433F7 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x543416; continue; }
                pc = 0x5433FB;
                continue;
            }
            0x5433FB => {
                self.m.w32(ebx.wrapping_add(4), (5));
                self.m.w32(ebx.wrapping_add(0x24), (0));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x5E0;
                esp = esp.wrapping_add(0x5E0);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x543416 => {
                ebp = self.m.r32(esp.wrapping_add(0x5F8));
                pc = 0x54341D;
                continue;
            }
            0x54341D => {
                fl_a = edi; fl_b = 0x1DF;
                if fl_a < fl_b { pc = 0x5434BB; continue; }
                pc = 0x543429;
                continue;
            }
            0x543429 => {
                eax = 0x1DF;
                ecx = 0x667E48;
                edx = ebp;
                pc = 0x543435;
                continue;
            }
            0x543435 => {
                esi = self.m.r32(edx);
                fl_a = esi; fl_b = self.m.r32(ecx);
                if fl_a != fl_b { pc = 0x54344D; continue; }
                pc = 0x54343B;
                continue;
            }
            0x54343B => {
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = 4;
                if fl_a >= fl_b { pc = 0x543435; continue; }
                pc = 0x543449;
                continue;
            }
            0x543449 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5434AA; continue; }
                pc = 0x54344D;
                continue;
            }
            0x54344D => {
                esi = (self.m.r8(edx) as u32);
                ebp = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x54349C; continue; }
                pc = 0x543457;
                continue;
            }
            0x543457 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5434AA; continue; }
                pc = 0x543464;
                continue;
            }
            0x543464 => {
                esi = (self.m.r8(edx) as u32);
                ebp = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x54349C; continue; }
                pc = 0x54346E;
                continue;
            }
            0x54346E => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5434AA; continue; }
                pc = 0x54347B;
                continue;
            }
            0x54347B => {
                esi = (self.m.r8(edx) as u32);
                ebp = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x54349C; continue; }
                pc = 0x543485;
                continue;
            }
            0x543485 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5434AA; continue; }
                pc = 0x543492;
                continue;
            }
            0x543492 => {
                esi = (self.m.r8(edx) as u32);
                edx = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5434AA; continue; }
                pc = 0x54349C;
                continue;
            }
            0x54349C => {
                fl_a = esi & esi; fl_b = 0;
                eax = 1;
                if (fl_a as i32) > 0 { pc = 0x5434AC; continue; }
                pc = 0x5434A5;
                continue;
            }
            0x5434A5 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5434AC;
                continue;
            }
            0x5434AA => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5434AC;
                continue;
            }
            0x5434AC => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5433FB; continue; }
                pc = 0x5434B4;
                continue;
            }
            0x5434B4 => {
                ebp = self.m.r32(esp.wrapping_add(0x5F8));
                pc = 0x5434BB;
                continue;
            }
            0x5434BB => {
                fl_a = edi; fl_b = 0x1D7;
                if fl_a < fl_b { pc = 0x543559; continue; }
                pc = 0x5434C7;
                continue;
            }
            0x5434C7 => {
                eax = 0x1D7;
                ecx = 0x668028;
                edx = ebp;
                pc = 0x5434D3;
                continue;
            }
            0x5434D3 => {
                esi = self.m.r32(edx);
                fl_a = esi; fl_b = self.m.r32(ecx);
                if fl_a != fl_b { pc = 0x5434EB; continue; }
                pc = 0x5434D9;
                continue;
            }
            0x5434D9 => {
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = 4;
                if fl_a >= fl_b { pc = 0x5434D3; continue; }
                pc = 0x5434E7;
                continue;
            }
            0x5434E7 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x543548; continue; }
                pc = 0x5434EB;
                continue;
            }
            0x5434EB => {
                ebp = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x54353A; continue; }
                pc = 0x5434F5;
                continue;
            }
            0x5434F5 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x543548; continue; }
                pc = 0x543502;
                continue;
            }
            0x543502 => {
                ebp = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x54353A; continue; }
                pc = 0x54350C;
                continue;
            }
            0x54350C => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x543548; continue; }
                pc = 0x543519;
                continue;
            }
            0x543519 => {
                ebp = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x54353A; continue; }
                pc = 0x543523;
                continue;
            }
            0x543523 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x543548; continue; }
                pc = 0x543530;
                continue;
            }
            0x543530 => {
                eax = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                if fl_a == fl_b { pc = 0x543548; continue; }
                pc = 0x54353A;
                continue;
            }
            0x54353A => {
                fl_a = esi & esi; fl_b = 0;
                eax = 1;
                if (fl_a as i32) > 0 { pc = 0x54354A; continue; }
                pc = 0x543543;
                continue;
            }
            0x543543 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x54354A;
                continue;
            }
            0x543548 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x54354A;
                continue;
            }
            0x54354A => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5433FB; continue; }
                pc = 0x543552;
                continue;
            }
            0x543552 => {
                ebp = self.m.r32(esp.wrapping_add(0x5F8));
                pc = 0x543559;
                continue;
            }
            0x543559 => {
                fl_a = edi; fl_b = 0x15F;
                if fl_a < fl_b { pc = 0x543687; continue; }
                pc = 0x543565;
                continue;
            }
            0x543565 => {
                eax = 0x15F;
                ecx = 0x668200;
                edx = ebp;
                pc = 0x543571;
                continue;
            }
            0x543571 => {
                esi = self.m.r32(edx);
                fl_a = esi; fl_b = self.m.r32(ecx);
                if fl_a != fl_b { pc = 0x543589; continue; }
                pc = 0x543577;
                continue;
            }
            0x543577 => {
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = 4;
                if fl_a >= fl_b { pc = 0x543571; continue; }
                pc = 0x543585;
                continue;
            }
            0x543585 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5435E6; continue; }
                pc = 0x543589;
                continue;
            }
            0x543589 => {
                esi = (self.m.r8(edx) as u32);
                ebp = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x5435D8; continue; }
                pc = 0x543593;
                continue;
            }
            0x543593 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5435E6; continue; }
                pc = 0x5435A0;
                continue;
            }
            0x5435A0 => {
                esi = (self.m.r8(edx) as u32);
                ebp = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x5435D8; continue; }
                pc = 0x5435AA;
                continue;
            }
            0x5435AA => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5435E6; continue; }
                pc = 0x5435B7;
                continue;
            }
            0x5435B7 => {
                esi = (self.m.r8(edx) as u32);
                ebp = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x5435D8; continue; }
                pc = 0x5435C1;
                continue;
            }
            0x5435C1 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5435E6; continue; }
                pc = 0x5435CE;
                continue;
            }
            0x5435CE => {
                esi = (self.m.r8(edx) as u32);
                ecx = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ecx;
                esi = esi.wrapping_sub(ecx);
                if fl_a == fl_b { pc = 0x5435E6; continue; }
                pc = 0x5435D8;
                continue;
            }
            0x5435D8 => {
                fl_a = esi & esi; fl_b = 0;
                eax = 1;
                if (fl_a as i32) > 0 { pc = 0x5435E8; continue; }
                pc = 0x5435E1;
                continue;
            }
            0x5435E1 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5435E8;
                continue;
            }
            0x5435E6 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5435E8;
                continue;
            }
            0x5435E8 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5433FB; continue; }
                pc = 0x5435F0;
                continue;
            }
            0x5435F0 => {
                edx = self.m.r32(esp.wrapping_add(0x5F8));
                eax = 0x15F;
                ecx = 0x668360;
                pc = 0x543601;
                continue;
            }
            0x543601 => {
                esi = self.m.r32(edx);
                fl_a = esi; fl_b = self.m.r32(ecx);
                if fl_a != fl_b { pc = 0x543619; continue; }
                pc = 0x543607;
                continue;
            }
            0x543607 => {
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = 4;
                if fl_a >= fl_b { pc = 0x543601; continue; }
                pc = 0x543615;
                continue;
            }
            0x543615 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x543676; continue; }
                pc = 0x543619;
                continue;
            }
            0x543619 => {
                ebp = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x543668; continue; }
                pc = 0x543623;
                continue;
            }
            0x543623 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x543676; continue; }
                pc = 0x543630;
                continue;
            }
            0x543630 => {
                ebp = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x543668; continue; }
                pc = 0x54363A;
                continue;
            }
            0x54363A => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x543676; continue; }
                pc = 0x543647;
                continue;
            }
            0x543647 => {
                ebp = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x543668; continue; }
                pc = 0x543651;
                continue;
            }
            0x543651 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x543676; continue; }
                pc = 0x54365E;
                continue;
            }
            0x54365E => {
                eax = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                if fl_a == fl_b { pc = 0x543676; continue; }
                pc = 0x543668;
                continue;
            }
            0x543668 => {
                fl_a = esi & esi; fl_b = 0;
                eax = 1;
                if (fl_a as i32) > 0 { pc = 0x543678; continue; }
                pc = 0x543671;
                continue;
            }
            0x543671 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x543678;
                continue;
            }
            0x543676 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x543678;
                continue;
            }
            0x543678 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5433FB; continue; }
                pc = 0x543680;
                continue;
            }
            0x543680 => {
                ebp = self.m.r32(esp.wrapping_add(0x5F8));
                pc = 0x543687;
                continue;
            }
            0x543687 => {
                fl_a = edi; fl_b = 0x177;
                if fl_a < fl_b { pc = 0x543739; continue; }
                pc = 0x543693;
                continue;
            }
            0x543693 => {
                eax = 0x177;
                ecx = 0x6684C0;
                edx = ebp;
                pc = 0x5436A0;
                continue;
            }
            0x5436A0 => {
                esi = self.m.r32(edx);
                fl_a = esi; fl_b = self.m.r32(ecx);
                if fl_a != fl_b { pc = 0x5436B8; continue; }
                pc = 0x5436A6;
                continue;
            }
            0x5436A6 => {
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = 4;
                if fl_a >= fl_b { pc = 0x5436A0; continue; }
                pc = 0x5436B4;
                continue;
            }
            0x5436B4 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x543715; continue; }
                pc = 0x5436B8;
                continue;
            }
            0x5436B8 => {
                esi = (self.m.r8(edx) as u32);
                ebp = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x543707; continue; }
                pc = 0x5436C2;
                continue;
            }
            0x5436C2 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x543715; continue; }
                pc = 0x5436CF;
                continue;
            }
            0x5436CF => {
                esi = (self.m.r8(edx) as u32);
                ebp = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x543707; continue; }
                pc = 0x5436D9;
                continue;
            }
            0x5436D9 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x543715; continue; }
                pc = 0x5436E6;
                continue;
            }
            0x5436E6 => {
                esi = (self.m.r8(edx) as u32);
                ebp = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x543707; continue; }
                pc = 0x5436F0;
                continue;
            }
            0x5436F0 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x543715; continue; }
                pc = 0x5436FD;
                continue;
            }
            0x5436FD => {
                esi = (self.m.r8(edx) as u32);
                ecx = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ecx;
                esi = esi.wrapping_sub(ecx);
                if fl_a == fl_b { pc = 0x543715; continue; }
                pc = 0x543707;
                continue;
            }
            0x543707 => {
                fl_a = esi & esi; fl_b = 0;
                eax = 1;
                if (fl_a as i32) > 0 { pc = 0x543717; continue; }
                pc = 0x543710;
                continue;
            }
            0x543710 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x543717;
                continue;
            }
            0x543715 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x543717;
                continue;
            }
            0x543717 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x543732; continue; }
                pc = 0x54371B;
                continue;
            }
            0x54371B => {
                self.m.w32(ebx.wrapping_add(8), (3));
                self.m.w32(ebx.wrapping_add(0x14), (eax));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x5E0;
                esp = esp.wrapping_add(0x5E0);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x543732 => {
                ebp = self.m.r32(esp.wrapping_add(0x5F8));
                pc = 0x543739;
                continue;
            }
            0x543739 => {
                fl_a = edi; fl_b = 0x153;
                if fl_a < fl_b { pc = 0x5437EA; continue; }
                pc = 0x543745;
                continue;
            }
            0x543745 => {
                eax = 0x153;
                ecx = 0x668638;
                edx = ebp;
                pc = 0x543751;
                continue;
            }
            0x543751 => {
                esi = self.m.r32(edx);
                fl_a = esi; fl_b = self.m.r32(ecx);
                if fl_a != fl_b { pc = 0x543769; continue; }
                pc = 0x543757;
                continue;
            }
            0x543757 => {
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = 4;
                if fl_a >= fl_b { pc = 0x543751; continue; }
                pc = 0x543765;
                continue;
            }
            0x543765 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5437C6; continue; }
                pc = 0x543769;
                continue;
            }
            0x543769 => {
                ebp = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x5437B8; continue; }
                pc = 0x543773;
                continue;
            }
            0x543773 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5437C6; continue; }
                pc = 0x543780;
                continue;
            }
            0x543780 => {
                ebp = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x5437B8; continue; }
                pc = 0x54378A;
                continue;
            }
            0x54378A => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5437C6; continue; }
                pc = 0x543797;
                continue;
            }
            0x543797 => {
                ebp = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x5437B8; continue; }
                pc = 0x5437A1;
                continue;
            }
            0x5437A1 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5437C6; continue; }
                pc = 0x5437AE;
                continue;
            }
            0x5437AE => {
                eax = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                if fl_a == fl_b { pc = 0x5437C6; continue; }
                pc = 0x5437B8;
                continue;
            }
            0x5437B8 => {
                fl_a = esi & esi; fl_b = 0;
                eax = 1;
                if (fl_a as i32) > 0 { pc = 0x5437C8; continue; }
                pc = 0x5437C1;
                continue;
            }
            0x5437C1 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5437C8;
                continue;
            }
            0x5437C6 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5437C8;
                continue;
            }
            0x5437C8 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5437E3; continue; }
                pc = 0x5437CC;
                continue;
            }
            0x5437CC => {
                self.m.w32(ebx.wrapping_add(8), (2));
                self.m.w32(ebx.wrapping_add(0x14), (eax));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x5E0;
                esp = esp.wrapping_add(0x5E0);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5437E3 => {
                ebp = self.m.r32(esp.wrapping_add(0x5F8));
                pc = 0x5437EA;
                continue;
            }
            0x5437EA => {
                fl_a = edi; fl_b = 0x1A7;
                if fl_a < fl_b { pc = 0x54395F; continue; }
                pc = 0x5437F6;
                continue;
            }
            0x5437F6 => {
                eax = 0xAE;
                ecx = 0x668790;
                edx = ebp;
                pc = 0x543802;
                continue;
            }
            0x543802 => {
                esi = self.m.r32(edx);
                fl_a = esi; fl_b = self.m.r32(ecx);
                if fl_a != fl_b { pc = 0x54381A; continue; }
                pc = 0x543808;
                continue;
            }
            0x543808 => {
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = 4;
                if fl_a >= fl_b { pc = 0x543802; continue; }
                pc = 0x543816;
                continue;
            }
            0x543816 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x543877; continue; }
                pc = 0x54381A;
                continue;
            }
            0x54381A => {
                esi = (self.m.r8(edx) as u32);
                ebp = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x543869; continue; }
                pc = 0x543824;
                continue;
            }
            0x543824 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x543877; continue; }
                pc = 0x543831;
                continue;
            }
            0x543831 => {
                esi = (self.m.r8(edx) as u32);
                ebp = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x543869; continue; }
                pc = 0x54383B;
                continue;
            }
            0x54383B => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x543877; continue; }
                pc = 0x543848;
                continue;
            }
            0x543848 => {
                esi = (self.m.r8(edx) as u32);
                ebp = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x543869; continue; }
                pc = 0x543852;
                continue;
            }
            0x543852 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x543877; continue; }
                pc = 0x54385F;
                continue;
            }
            0x54385F => {
                esi = (self.m.r8(edx) as u32);
                ecx = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ecx;
                esi = esi.wrapping_sub(ecx);
                if fl_a == fl_b { pc = 0x543877; continue; }
                pc = 0x543869;
                continue;
            }
            0x543869 => {
                fl_a = esi & esi; fl_b = 0;
                eax = 1;
                if (fl_a as i32) > 0 { pc = 0x543879; continue; }
                pc = 0x543872;
                continue;
            }
            0x543872 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x543879;
                continue;
            }
            0x543877 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x543879;
                continue;
            }
            0x543879 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x543958; continue; }
                pc = 0x543881;
                continue;
            }
            0x543881 => {
                edx = self.m.r32(esp.wrapping_add(0x5F8));
                eax = 0xF8;
                ecx = 0x668840;
                let addo = 0xAF;
                edx = edx.wrapping_add(0xAF);
                fl_a = edx; fl_b = addo;
                pc = 0x543898;
                continue;
            }
            0x543898 => {
                esi = self.m.r32(edx);
                fl_a = esi; fl_b = self.m.r32(ecx);
                if fl_a != fl_b { pc = 0x5438B0; continue; }
                pc = 0x54389E;
                continue;
            }
            0x54389E => {
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = 4;
                if fl_a >= fl_b { pc = 0x543898; continue; }
                pc = 0x5438AC;
                continue;
            }
            0x5438AC => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54390D; continue; }
                pc = 0x5438B0;
                continue;
            }
            0x5438B0 => {
                ebp = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x5438FF; continue; }
                pc = 0x5438BA;
                continue;
            }
            0x5438BA => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54390D; continue; }
                pc = 0x5438C7;
                continue;
            }
            0x5438C7 => {
                ebp = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x5438FF; continue; }
                pc = 0x5438D1;
                continue;
            }
            0x5438D1 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54390D; continue; }
                pc = 0x5438DE;
                continue;
            }
            0x5438DE => {
                ebp = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x5438FF; continue; }
                pc = 0x5438E8;
                continue;
            }
            0x5438E8 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54390D; continue; }
                pc = 0x5438F5;
                continue;
            }
            0x5438F5 => {
                eax = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                if fl_a == fl_b { pc = 0x54390D; continue; }
                pc = 0x5438FF;
                continue;
            }
            0x5438FF => {
                fl_a = esi & esi; fl_b = 0;
                eax = 1;
                if (fl_a as i32) > 0 { pc = 0x54390F; continue; }
                pc = 0x543908;
                continue;
            }
            0x543908 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x54390F;
                continue;
            }
            0x54390D => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x54390F;
                continue;
            }
            0x54390F => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = ecx;
                if fl_a != fl_b { pc = 0x543958; continue; }
                pc = 0x543915;
                continue;
            }
            0x543915 => {
                edx = self.m.r32(esp.wrapping_add(0x5F8));
                eax = (eax & !0xFF) | (((self.m.r8(edx.wrapping_add(0xAE)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x75) & 0xFF);
                if fl_a != fl_b { pc = 0x54392B; continue; }
                pc = 0x543926;
                continue;
            }
            0x543926 => {
                self.m.w32(ebx.wrapping_add(0x14), (ecx));
                pc = 0x54393A;
                continue;
            }
            0x54392B => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0xEB) & 0xFF);
                if fl_a != fl_b { pc = 0x5451D9; continue; }
                pc = 0x543933;
                continue;
            }
            0x543933 => {
                self.m.w32(ebx.wrapping_add(0x14), (0xFFFFFFFF));
                pc = 0x54393A;
                continue;
            }
            0x54393A => {
                self.m.w32(ebx.wrapping_add(8), (2));
                self.m.w32(ebx.wrapping_add(4), (5));
                self.m.w32(ebx.wrapping_add(0x24), (ecx));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x5E0;
                esp = esp.wrapping_add(0x5E0);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x543958 => {
                ebp = self.m.r32(esp.wrapping_add(0x5F8));
                pc = 0x54395F;
                continue;
            }
            0x54395F => {
                fl_a = edi; fl_b = 0x127;
                if fl_a < fl_b { pc = 0x543C30; continue; }
                pc = 0x54396B;
                continue;
            }
            0x54396B => {
                fl_a = self.m.r32(ebp.wrapping_add(0x11F)); fl_b = 0x10010318;
                if fl_a != fl_b { pc = 0x543C30; continue; }
                pc = 0x54397B;
                continue;
            }
            0x54397B => {
                fl_a = self.m.r32(ebp.wrapping_add(0x123)); fl_b = 0x40100C;
                if fl_a != fl_b { pc = 0x543C30; continue; }
                pc = 0x54398B;
                continue;
            }
            0x54398B => {
                eax = 0x91;
                ecx = 0x668940;
                edx = ebp;
                pc = 0x543997;
                continue;
            }
            0x543997 => {
                esi = self.m.r32(edx);
                fl_a = esi; fl_b = self.m.r32(ecx);
                if fl_a != fl_b { pc = 0x5439AF; continue; }
                pc = 0x54399D;
                continue;
            }
            0x54399D => {
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = 4;
                if fl_a >= fl_b { pc = 0x543997; continue; }
                pc = 0x5439AB;
                continue;
            }
            0x5439AB => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x543A0C; continue; }
                pc = 0x5439AF;
                continue;
            }
            0x5439AF => {
                esi = (self.m.r8(edx) as u32);
                ebp = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x5439FE; continue; }
                pc = 0x5439B9;
                continue;
            }
            0x5439B9 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x543A0C; continue; }
                pc = 0x5439C6;
                continue;
            }
            0x5439C6 => {
                esi = (self.m.r8(edx) as u32);
                ebp = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x5439FE; continue; }
                pc = 0x5439D0;
                continue;
            }
            0x5439D0 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x543A0C; continue; }
                pc = 0x5439DD;
                continue;
            }
            0x5439DD => {
                esi = (self.m.r8(edx) as u32);
                ebp = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x5439FE; continue; }
                pc = 0x5439E7;
                continue;
            }
            0x5439E7 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x543A0C; continue; }
                pc = 0x5439F4;
                continue;
            }
            0x5439F4 => {
                esi = (self.m.r8(edx) as u32);
                eax = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                if fl_a == fl_b { pc = 0x543A0C; continue; }
                pc = 0x5439FE;
                continue;
            }
            0x5439FE => {
                fl_a = esi & esi; fl_b = 0;
                eax = 1;
                if (fl_a as i32) > 0 { pc = 0x543A0E; continue; }
                pc = 0x543A07;
                continue;
            }
            0x543A07 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x543A0E;
                continue;
            }
            0x543A0C => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x543A0E;
                continue;
            }
            0x543A0E => {
                fl_a = eax & eax; fl_b = 0;
                ebp = self.m.r32(esp.wrapping_add(0x5F8));
                if fl_a != 0 { pc = 0x543C30; continue; }
                pc = 0x543A1D;
                continue;
            }
            0x543A1D => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x91)) as u32)) & 0xFF); fl_b = ((3) & 0xFF);
                if fl_a < fl_b { pc = 0x543C30; continue; }
                pc = 0x543A2A;
                continue;
            }
            0x543A2A => {
                fl_a = (((self.m.r16(ebp.wrapping_add(0x92)) as u32)) & 0xFFFF); fl_b = ((0xE1FF) & 0xFFFF);
                if fl_a != fl_b { pc = 0x543C30; continue; }
                pc = 0x543A39;
                continue;
            }
            0x543A39 => {
                { let v = 0x127; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x91;
                eax = ebp;
                esi = esp.wrapping_add(0x34);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x543A4E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_543290(&mut r) { self.gen_bt.push(0x543A4E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5432E0, 0x543A4E);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5451D9; continue; }
                pc = 0x543A56;
                continue;
            }
            0x543A56 => {
                edx = 0x197E;
                ecx = ecx | 0xFFFFFFFF;
                fl_a = ecx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                pc = 0x543A62;
                continue;
            }
            0x543A62 => {
                eax = 0x94;
                self.m.w32(esp.wrapping_add(0x20), (eax));
                pc = 0x543A70;
                continue;
            }
            0x543A70 => {
                esi = esp.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x31);
                eax = (self.m.r8(esi.wrapping_sub(1)) as u32);
                edi = eax.wrapping_sub(1);
                fl_a = edi; fl_b = 0x45;
                if fl_a > fl_b { pc = 0x543BEC; continue; }
                pc = 0x543A84;
                continue;
            }
            0x543A84 => {
                edi = (((self.m.r8(esi) as u32) as u8 as i8 as i32) as u32);
                esi = (((self.m.r8(esi.wrapping_add(1)) as u32) as u8 as i8 as i32) as u32);
                self.m.w32(esp.wrapping_add(0x24), (esi));
                esi = self.m.r32(ebx);
                self.m.w32(esp.wrapping_add(0x18), (edi));
                edi = edx.wrapping_add(eax.wrapping_mul(1));
                ebx = self.m.r32(esi.wrapping_add(edi.wrapping_mul(4)).wrapping_sub(0x11C));
                edi = esi.wrapping_add(edi.wrapping_mul(4)).wrapping_sub(0x11C);
                self.m.w32(esp.wrapping_add(0x28), (edi));
                edi = edx.wrapping_add(eax.wrapping_mul(1));
                eax = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x197E);
                let addo = edi;
                edi = edi.wrapping_add(edi);
                fl_a = edi; fl_b = addo;
                let addo = edi;
                edi = edi.wrapping_add(edi);
                fl_a = edi; fl_b = addo;
                esi = self.m.r32(edi.wrapping_add(esi.wrapping_mul(1)));
                self.m.w32(esp.wrapping_add(0x2C), (esi));
                esi = ecx;
                edx = eax.wrapping_add(eax.wrapping_mul(2));
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                eax = edx.wrapping_add(0x7E63);
                let addo = 0x81B7;
                edx = edx.wrapping_add(0x81B7);
                fl_a = edx; fl_b = addo;
                ecx = (ecx & !0xFF) | (((eax & 0xFF)) & 0xFF);
                esi = esi.rotate_left((ecx & 0xFF) & 31);
                fl_a = esi; fl_b = 0;
                ecx = (self.m.r8(esp.wrapping_add(0x18)) as u32);
                ebp = (ebx & 0xFF);
                fl_a = ebp; fl_b = ecx;
                ebp = ebp.wrapping_sub(ecx);
                let addo = ebp;
                esi = esi.wrapping_add(ebp);
                fl_a = esi; fl_b = addo;
                ebp = self.m.r32(esp.wrapping_add(0x18));
                fl_c = (ebp >> (8 - 1)) & 1;
                ebp = (ebp >> (8 & 31));
                fl_a = ebp; fl_b = 0;
                fl_c = (ebx >> (8 - 1)) & 1;
                ebx = (ebx >> (8 & 31));
                fl_a = ebx; fl_b = 0;
                ecx = (ecx & !0xFF) | (((eax & 0xFF)) & 0xFF);
                esi = esi.rotate_right((ecx & 0xFF) & 31);
                fl_a = esi; fl_b = 0;
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                ecx = (ecx & !0xFF) | (((eax & 0xFF)) & 0xFF);
                self.m.w32(esp.wrapping_add(0x14), (ebp));
                ebp = (self.m.r8(esp.wrapping_add(0x14)) as u32);
                esi = esi.rotate_left((ecx & 0xFF) & 31);
                fl_a = esi; fl_b = 0;
                fl_c = (self.m.r32(esp.wrapping_add(0x14)) >> (8 - 1)) & 1;
                { let v = ((self.m.r32(esp.wrapping_add(0x14)) >> (8 & 31))); self.m.w32(esp.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 0;
                ecx = (ebx & 0xFF);
                fl_a = ecx; fl_b = ebp;
                ecx = ecx.wrapping_sub(ebp);
                let addo = ecx;
                esi = esi.wrapping_add(ecx);
                fl_a = esi; fl_b = addo;
                ebp = (self.m.r8(esp.wrapping_add(0x14)) as u32);
                ecx = (ecx & !0xFF) | (((eax & 0xFF)) & 0xFF);
                esi = esi.rotate_right((ecx & 0xFF) & 31);
                fl_a = esi; fl_b = 0;
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                fl_c = (ebx >> (8 - 1)) & 1;
                ebx = (ebx >> (8 & 31));
                fl_a = ebx; fl_b = 0;
                ecx = (ecx & !0xFF) | (((eax & 0xFF)) & 0xFF);
                esi = esi.rotate_left((ecx & 0xFF) & 31);
                fl_a = esi; fl_b = 0;
                ecx = (ebx & 0xFF);
                fl_a = ecx; fl_b = ebp;
                ecx = ecx.wrapping_sub(ebp);
                let addo = ecx;
                esi = esi.wrapping_add(ecx);
                fl_a = esi; fl_b = addo;
                ecx = (ecx & !0xFF) | (((eax & 0xFF)) & 0xFF);
                esi = esi.rotate_right((ecx & 0xFF) & 31);
                fl_a = esi; fl_b = 0;
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                ecx = (ecx & !0xFF) | (((eax & 0xFF)) & 0xFF);
                fl_c = (ebx >> (8 - 1)) & 1;
                ebx = (ebx >> (8 & 31));
                fl_a = ebx; fl_b = 0;
                esi = esi.rotate_left((ecx & 0xFF) & 31);
                fl_a = esi; fl_b = 0;
                ecx = self.m.r32(esp.wrapping_add(0x14));
                fl_c = (ecx >> (8 - 1)) & 1;
                ecx = (ecx >> (8 & 31));
                fl_a = ecx; fl_b = 0;
                ecx = (ecx & 0xFF);
                ebx = (ebx & 0xFF);
                fl_a = ebx; fl_b = ecx;
                ebx = ebx.wrapping_sub(ecx);
                let addo = ebx;
                esi = esi.wrapping_add(ebx);
                fl_a = esi; fl_b = addo;
                ebx = self.m.r32(esp.wrapping_add(0x2C));
                ecx = (ecx & !0xFF) | (((eax & 0xFF)) & 0xFF);
                eax = self.m.r32(esp.wrapping_add(0x24));
                esi = esi.rotate_right((ecx & 0xFF) & 31);
                fl_a = esi; fl_b = 0;
                ecx = (ecx & !0xFF) | (((edx & 0xFF)) & 0xFF);
                ebp = (ebx & 0xFF);
                esi = esi.rotate_left((ecx & 0xFF) & 31);
                fl_a = esi; fl_b = 0;
                ecx = (eax & 0xFF);
                fl_a = ebp; fl_b = ecx;
                ebp = ebp.wrapping_sub(ecx);
                ecx = (ecx & !0xFF) | (((edx & 0xFF)) & 0xFF);
                let addo = ebp;
                esi = esi.wrapping_add(ebp);
                fl_a = esi; fl_b = addo;
                esi = esi.rotate_right((ecx & 0xFF) & 31);
                fl_a = esi; fl_b = 0;
                let addo = 3;
                edx = edx.wrapping_add(3);
                fl_a = edx; fl_b = addo;
                ecx = (ecx & !0xFF) | (((edx & 0xFF)) & 0xFF);
                fl_c = (ebx >> (8 - 1)) & 1;
                ebx = (ebx >> (8 & 31));
                fl_a = ebx; fl_b = 0;
                fl_c = (eax >> (8 - 1)) & 1;
                eax = (eax >> (8 & 31));
                fl_a = eax; fl_b = 0;
                esi = esi.rotate_left((ecx & 0xFF) & 31);
                fl_a = esi; fl_b = 0;
                ecx = (ebx & 0xFF);
                ebp = (eax & 0xFF);
                fl_a = ecx; fl_b = ebp;
                ecx = ecx.wrapping_sub(ebp);
                let addo = ecx;
                esi = esi.wrapping_add(ecx);
                fl_a = esi; fl_b = addo;
                ecx = (ecx & !0xFF) | (((edx & 0xFF)) & 0xFF);
                esi = esi.rotate_right((ecx & 0xFF) & 31);
                fl_a = esi; fl_b = 0;
                let addo = 3;
                edx = edx.wrapping_add(3);
                fl_a = edx; fl_b = addo;
                fl_c = (eax >> (8 - 1)) & 1;
                eax = (eax >> (8 & 31));
                fl_a = eax; fl_b = 0;
                fl_c = (ebx >> (8 - 1)) & 1;
                ebx = (ebx >> (8 & 31));
                fl_a = ebx; fl_b = 0;
                ecx = (ecx & !0xFF) | (((edx & 0xFF)) & 0xFF);
                esi = esi.rotate_left((ecx & 0xFF) & 31);
                fl_a = esi; fl_b = 0;
                ebp = (eax & 0xFF);
                ecx = (ebx & 0xFF);
                fl_a = ecx; fl_b = ebp;
                ecx = ecx.wrapping_sub(ebp);
                let addo = ecx;
                esi = esi.wrapping_add(ecx);
                fl_a = esi; fl_b = addo;
                ecx = (ecx & !0xFF) | (((edx & 0xFF)) & 0xFF);
                esi = esi.rotate_right((ecx & 0xFF) & 31);
                fl_a = esi; fl_b = 0;
                let addo = 3;
                edx = edx.wrapping_add(3);
                fl_a = edx; fl_b = addo;
                fl_c = (eax >> (8 - 1)) & 1;
                eax = (eax >> (8 & 31));
                fl_a = eax; fl_b = 0;
                ecx = (ecx & !0xFF) | (((edx & 0xFF)) & 0xFF);
                esi = esi.rotate_left((ecx & 0xFF) & 31);
                fl_a = esi; fl_b = 0;
                fl_c = (ebx >> (8 - 1)) & 1;
                ebx = (ebx >> (8 & 31));
                fl_a = ebx; fl_b = 0;
                eax = (eax & 0xFF);
                ecx = (ebx & 0xFF);
                ebx = self.m.r32(esp.wrapping_add(0x5F4));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = self.m.r32(esp.wrapping_add(0x28));
                let addo = ecx;
                esi = esi.wrapping_add(ecx);
                fl_a = esi; fl_b = addo;
                ecx = (ecx & !0xFF) | (((edx & 0xFF)) & 0xFF);
                edx = self.m.r32(esp.wrapping_add(0x18));
                self.m.w32(eax, (edx));
                edx = self.m.r32(ebx);
                eax = self.m.r32(esp.wrapping_add(0x24));
                self.m.w32(edi.wrapping_add(edx.wrapping_mul(1)), (eax));
                eax = self.m.r32(esp.wrapping_add(0x20));
                edx = self.m.r32(esp.wrapping_add(0x1C));
                esi = esi.rotate_right((ecx & 0xFF) & 31);
                fl_a = esi; fl_b = 0;
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x11C;
                self.m.w32(esp.wrapping_add(0x20), (eax));
                ecx = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x543A70; continue; }
                pc = 0x543BEC;
                continue;
            }
            0x543BEC => {
                let addo = 0x8E;
                edx = edx.wrapping_add(0x8E);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = 0x1CD2;
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x543A62; continue; }
                pc = 0x543C02;
                continue;
            }
            0x543C02 => {
                edx = self.m.r32(ebx);
                let addo = 0x1A00;
                edx = edx.wrapping_add(0x1A00);
                fl_a = edx; fl_b = addo;
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                self.m.w8(edx.wrapping_sub(1), ((ecx & 0xFF)) as u8);
                pc = 0x543C10;
                continue;
            }
            0x543C10 => {
                fl_c = (ecx >> (3 - 1)) & 1;
                ecx = (ecx >> (3 & 31));
                fl_a = ecx; fl_b = 0;
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                ebx = (ebx & !0xFF) | (((ecx & 0xFF)) & 0xFF);
                ebx = (ebx & !0xFF) | (((ebx & 0xFF) & 0xE0) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = eax; fl_b = 0xFFFFFFF7;
                self.m.w8(eax.wrapping_add(edx.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                if (fl_a as i32) > (fl_b as i32) { pc = 0x543C10; continue; }
                pc = 0x543C23;
                continue;
            }
            0x543C23 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x5E0;
                esp = esp.wrapping_add(0x5E0);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x543C30 => {
                fl_a = edi; fl_b = 0x21D;
                if fl_a < fl_b { pc = 0x543E0B; continue; }
                pc = 0x543C3C;
                continue;
            }
            0x543C3C => {
                eax = 0x129;
                ecx = 0x6689D8;
                edx = ebp;
                pc = 0x543C48;
                continue;
            }
            0x543C48 => {
                esi = self.m.r32(edx);
                fl_a = esi; fl_b = self.m.r32(ecx);
                if fl_a != fl_b { pc = 0x543C60; continue; }
                pc = 0x543C4E;
                continue;
            }
            0x543C4E => {
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = 4;
                if fl_a >= fl_b { pc = 0x543C48; continue; }
                pc = 0x543C5C;
                continue;
            }
            0x543C5C => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x543CBD; continue; }
                pc = 0x543C60;
                continue;
            }
            0x543C60 => {
                ebp = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x543CAF; continue; }
                pc = 0x543C6A;
                continue;
            }
            0x543C6A => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x543CBD; continue; }
                pc = 0x543C77;
                continue;
            }
            0x543C77 => {
                ebp = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x543CAF; continue; }
                pc = 0x543C81;
                continue;
            }
            0x543C81 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x543CBD; continue; }
                pc = 0x543C8E;
                continue;
            }
            0x543C8E => {
                ebp = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x543CAF; continue; }
                pc = 0x543C98;
                continue;
            }
            0x543C98 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x543CBD; continue; }
                pc = 0x543CA5;
                continue;
            }
            0x543CA5 => {
                ecx = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = ecx;
                esi = esi.wrapping_sub(ecx);
                if fl_a == fl_b { pc = 0x543CBD; continue; }
                pc = 0x543CAF;
                continue;
            }
            0x543CAF => {
                fl_a = esi & esi; fl_b = 0;
                eax = 1;
                if (fl_a as i32) > 0 { pc = 0x543CBF; continue; }
                pc = 0x543CB8;
                continue;
            }
            0x543CB8 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x543CBF;
                continue;
            }
            0x543CBD => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x543CBF;
                continue;
            }
            0x543CBF => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x543E04; continue; }
                pc = 0x543CC7;
                continue;
            }
            0x543CC7 => {
                edx = self.m.r32(esp.wrapping_add(0x5F8));
                eax = 0xF3;
                ecx = 0x668B08;
                let addo = 0x12A;
                edx = edx.wrapping_add(0x12A);
                fl_a = edx; fl_b = addo;
                pc = 0x543CE0;
                continue;
            }
            0x543CE0 => {
                esi = self.m.r32(edx);
                fl_a = esi; fl_b = self.m.r32(ecx);
                if fl_a != fl_b { pc = 0x543CF8; continue; }
                pc = 0x543CE6;
                continue;
            }
            0x543CE6 => {
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = 4;
                if fl_a >= fl_b { pc = 0x543CE0; continue; }
                pc = 0x543CF4;
                continue;
            }
            0x543CF4 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x543D55; continue; }
                pc = 0x543CF8;
                continue;
            }
            0x543CF8 => {
                esi = (self.m.r8(edx) as u32);
                ebp = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x543D47; continue; }
                pc = 0x543D02;
                continue;
            }
            0x543D02 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x543D55; continue; }
                pc = 0x543D0F;
                continue;
            }
            0x543D0F => {
                esi = (self.m.r8(edx) as u32);
                ebp = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x543D47; continue; }
                pc = 0x543D19;
                continue;
            }
            0x543D19 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x543D55; continue; }
                pc = 0x543D26;
                continue;
            }
            0x543D26 => {
                esi = (self.m.r8(edx) as u32);
                ebp = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x543D47; continue; }
                pc = 0x543D30;
                continue;
            }
            0x543D30 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x543D55; continue; }
                pc = 0x543D3D;
                continue;
            }
            0x543D3D => {
                esi = (self.m.r8(edx) as u32);
                edx = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x543D55; continue; }
                pc = 0x543D47;
                continue;
            }
            0x543D47 => {
                fl_a = esi & esi; fl_b = 0;
                eax = 1;
                if (fl_a as i32) > 0 { pc = 0x543D57; continue; }
                pc = 0x543D50;
                continue;
            }
            0x543D50 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x543D57;
                continue;
            }
            0x543D55 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x543D57;
                continue;
            }
            0x543D57 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = ecx;
                if fl_a != fl_b { pc = 0x543E04; continue; }
                pc = 0x543D61;
                continue;
            }
            0x543D61 => {
                eax = self.m.r32(esp.wrapping_add(0x5F8));
                eax = (eax & !0xFF) | (((self.m.r8(eax.wrapping_add(0x129)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x75) & 0xFF);
                if fl_a != fl_b { pc = 0x543D77; continue; }
                pc = 0x543D72;
                continue;
            }
            0x543D72 => {
                self.m.w32(ebx.wrapping_add(0x14), (ecx));
                pc = 0x543D86;
                continue;
            }
            0x543D77 => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0xEB) & 0xFF);
                if fl_a != fl_b { pc = 0x5451D9; continue; }
                pc = 0x543D7F;
                continue;
            }
            0x543D7F => {
                self.m.w32(ebx.wrapping_add(0x14), (0xFFFFFFFF));
                pc = 0x543D86;
                continue;
            }
            0x543D86 => {
                self.m.w32(ebx.wrapping_add(4), (5));
                self.m.w32(ebx.wrapping_add(0x24), (ecx));
                pc = 0x543D90;
                continue;
            }
            0x543D90 => {
                self.m.w32(ebx.wrapping_add(8), (2));
                pc = 0x543D97;
                continue;
            }
            0x543D97 => {
                { let v = 0x4F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x543D9E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x543D9E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5432E0, 0x543D9E);
                ecx = self.m.r32(ebx);
                ecx = self.m.r32(ecx.wrapping_add(0x510));
                { let v = 0x4E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ecx.wrapping_add(0x77A0), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x543DB3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x543DB3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5432E0, 0x543DB3);
                edx = self.m.r32(ebx);
                ecx = self.m.r32(edx.wrapping_add(0x510));
                self.m.w32(ecx.wrapping_add(0x77A4), (eax));
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(0x510));
                self.m.w32(eax.wrapping_add(0x77D0), (4));
                pc = 0x543DD3;
                continue;
            }
            0x543DD3 => {
                ecx = self.m.r32(ebx);
                edx = self.m.r32(ecx.wrapping_add(0x510));
                self.m.w32(edx.wrapping_add(0x77D4), (0xC));
                eax = self.m.r32(ebx);
                ecx = self.m.r32(eax.wrapping_add(0x510));
                self.m.w32(ecx.wrapping_add(0x77D8), (0x64));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x5E0;
                esp = esp.wrapping_add(0x5E0);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x543E04 => {
                ebp = self.m.r32(esp.wrapping_add(0x5F8));
                pc = 0x543E0B;
                continue;
            }
            0x543E0B => {
                fl_a = edi; fl_b = 0x20F;
                if fl_a < fl_b { pc = 0x543F92; continue; }
                pc = 0x543E17;
                continue;
            }
            0x543E17 => {
                eax = 0x129;
                ecx = 0x668C00;
                edx = ebp;
                pc = 0x543E23;
                continue;
            }
            0x543E23 => {
                esi = self.m.r32(edx);
                fl_a = esi; fl_b = self.m.r32(ecx);
                if fl_a != fl_b { pc = 0x543E3B; continue; }
                pc = 0x543E29;
                continue;
            }
            0x543E29 => {
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = 4;
                if fl_a >= fl_b { pc = 0x543E23; continue; }
                pc = 0x543E37;
                continue;
            }
            0x543E37 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x543E98; continue; }
                pc = 0x543E3B;
                continue;
            }
            0x543E3B => {
                ebp = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x543E8A; continue; }
                pc = 0x543E45;
                continue;
            }
            0x543E45 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x543E98; continue; }
                pc = 0x543E52;
                continue;
            }
            0x543E52 => {
                ebp = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x543E8A; continue; }
                pc = 0x543E5C;
                continue;
            }
            0x543E5C => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x543E98; continue; }
                pc = 0x543E69;
                continue;
            }
            0x543E69 => {
                ebp = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x543E8A; continue; }
                pc = 0x543E73;
                continue;
            }
            0x543E73 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x543E98; continue; }
                pc = 0x543E80;
                continue;
            }
            0x543E80 => {
                eax = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                if fl_a == fl_b { pc = 0x543E98; continue; }
                pc = 0x543E8A;
                continue;
            }
            0x543E8A => {
                fl_a = esi & esi; fl_b = 0;
                eax = 1;
                if (fl_a as i32) > 0 { pc = 0x543E9A; continue; }
                pc = 0x543E93;
                continue;
            }
            0x543E93 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x543E9A;
                continue;
            }
            0x543E98 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x543E9A;
                continue;
            }
            0x543E9A => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x543F8B; continue; }
                pc = 0x543EA2;
                continue;
            }
            0x543EA2 => {
                edx = self.m.r32(esp.wrapping_add(0x5F8));
                eax = 0xE5;
                ecx = 0x668D30;
                let addo = 0x12A;
                edx = edx.wrapping_add(0x12A);
                fl_a = edx; fl_b = addo;
                pc = 0x543EC0;
                continue;
            }
            0x543EC0 => {
                esi = self.m.r32(edx);
                fl_a = esi; fl_b = self.m.r32(ecx);
                if fl_a != fl_b { pc = 0x543ED8; continue; }
                pc = 0x543EC6;
                continue;
            }
            0x543EC6 => {
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = 4;
                if fl_a >= fl_b { pc = 0x543EC0; continue; }
                pc = 0x543ED4;
                continue;
            }
            0x543ED4 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x543F37; continue; }
                pc = 0x543ED8;
                continue;
            }
            0x543ED8 => {
                esi = (self.m.r8(edx) as u32);
                ebp = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x543F27; continue; }
                pc = 0x543EE2;
                continue;
            }
            0x543EE2 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x543F37; continue; }
                pc = 0x543EEF;
                continue;
            }
            0x543EEF => {
                esi = (self.m.r8(edx) as u32);
                ebp = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x543F27; continue; }
                pc = 0x543EF9;
                continue;
            }
            0x543EF9 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x543F37; continue; }
                pc = 0x543F06;
                continue;
            }
            0x543F06 => {
                esi = (self.m.r8(edx) as u32);
                ebp = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x543F27; continue; }
                pc = 0x543F10;
                continue;
            }
            0x543F10 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x543F37; continue; }
                pc = 0x543F1D;
                continue;
            }
            0x543F1D => {
                esi = (self.m.r8(edx) as u32);
                ecx = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ecx;
                esi = esi.wrapping_sub(ecx);
                if fl_a == fl_b { pc = 0x543F37; continue; }
                pc = 0x543F27;
                continue;
            }
            0x543F27 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi; fl_b = ecx;
                eax = 1;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x543F3B; continue; }
                pc = 0x543F32;
                continue;
            }
            0x543F32 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x543F3B;
                continue;
            }
            0x543F37 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x543F3B;
                continue;
            }
            0x543F3B => {
                fl_a = eax; fl_b = ecx;
                if fl_a != fl_b { pc = 0x543F8B; continue; }
                pc = 0x543F3F;
                continue;
            }
            0x543F3F => {
                edx = self.m.r32(esp.wrapping_add(0x5F8));
                eax = (eax & !0xFF) | (((self.m.r8(edx.wrapping_add(0x129)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x75) & 0xFF);
                if fl_a != fl_b { pc = 0x543F55; continue; }
                pc = 0x543F50;
                continue;
            }
            0x543F50 => {
                self.m.w32(ebx.wrapping_add(0x14), (ecx));
                pc = 0x543F64;
                continue;
            }
            0x543F55 => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0xEB) & 0xFF);
                if fl_a != fl_b { pc = 0x5451D9; continue; }
                pc = 0x543F5D;
                continue;
            }
            0x543F5D => {
                self.m.w32(ebx.wrapping_add(0x14), (0xFFFFFFFF));
                pc = 0x543F64;
                continue;
            }
            0x543F64 => {
                self.m.w32(ebx.wrapping_add(4), (5));
                pc = 0x543F6B;
                continue;
            }
            0x543F6B => {
                eax = 2;
                self.m.w32(ebx.wrapping_add(0x24), (ecx));
                self.m.w32(ebx.wrapping_add(8), (eax));
                self.m.w32(ebx.wrapping_add(0xC), (eax));
                self.m.w32(ebx.wrapping_add(0x18), (1));
                self.m.w32(ebx.wrapping_add(0x1C), (ecx));
                self.m.w32(ebx.wrapping_add(0x20), (ecx));
                pc = 0x543D97;
                continue;
            }
            0x543F8B => {
                ebp = self.m.r32(esp.wrapping_add(0x5F8));
                pc = 0x543F92;
                continue;
            }
            0x543F92 => {
                fl_a = edi; fl_b = 0x207;
                if fl_a < fl_b { pc = 0x544155; continue; }
                pc = 0x543F9E;
                continue;
            }
            0x543F9E => {
                eax = 0x129;
                ecx = 0x668E18;
                edx = ebp;
                pc = 0x543FB0;
                continue;
            }
            0x543FB0 => {
                esi = self.m.r32(edx);
                fl_a = esi; fl_b = self.m.r32(ecx);
                if fl_a != fl_b { pc = 0x543FC8; continue; }
                pc = 0x543FB6;
                continue;
            }
            0x543FB6 => {
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = 4;
                if fl_a >= fl_b { pc = 0x543FB0; continue; }
                pc = 0x543FC4;
                continue;
            }
            0x543FC4 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x544025; continue; }
                pc = 0x543FC8;
                continue;
            }
            0x543FC8 => {
                ebp = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x544017; continue; }
                pc = 0x543FD2;
                continue;
            }
            0x543FD2 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x544025; continue; }
                pc = 0x543FDF;
                continue;
            }
            0x543FDF => {
                ebp = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x544017; continue; }
                pc = 0x543FE9;
                continue;
            }
            0x543FE9 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x544025; continue; }
                pc = 0x543FF6;
                continue;
            }
            0x543FF6 => {
                ebp = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x544017; continue; }
                pc = 0x544000;
                continue;
            }
            0x544000 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x544025; continue; }
                pc = 0x54400D;
                continue;
            }
            0x54400D => {
                eax = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                if fl_a == fl_b { pc = 0x544025; continue; }
                pc = 0x544017;
                continue;
            }
            0x544017 => {
                fl_a = esi & esi; fl_b = 0;
                eax = 1;
                if (fl_a as i32) > 0 { pc = 0x544027; continue; }
                pc = 0x544020;
                continue;
            }
            0x544020 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x544027;
                continue;
            }
            0x544025 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x544027;
                continue;
            }
            0x544027 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x54414E; continue; }
                pc = 0x54402F;
                continue;
            }
            0x54402F => {
                edx = self.m.r32(esp.wrapping_add(0x5F8));
                eax = 0xDD;
                ecx = 0x668F48;
                let addo = 0x12A;
                edx = edx.wrapping_add(0x12A);
                fl_a = edx; fl_b = addo;
                pc = 0x544046;
                continue;
            }
            0x544046 => {
                esi = self.m.r32(edx);
                fl_a = esi; fl_b = self.m.r32(ecx);
                if fl_a != fl_b { pc = 0x54405E; continue; }
                pc = 0x54404C;
                continue;
            }
            0x54404C => {
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = 4;
                if fl_a >= fl_b { pc = 0x544046; continue; }
                pc = 0x54405A;
                continue;
            }
            0x54405A => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5440BD; continue; }
                pc = 0x54405E;
                continue;
            }
            0x54405E => {
                esi = (self.m.r8(edx) as u32);
                ebp = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x5440AD; continue; }
                pc = 0x544068;
                continue;
            }
            0x544068 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5440BD; continue; }
                pc = 0x544075;
                continue;
            }
            0x544075 => {
                esi = (self.m.r8(edx) as u32);
                ebp = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x5440AD; continue; }
                pc = 0x54407F;
                continue;
            }
            0x54407F => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5440BD; continue; }
                pc = 0x54408C;
                continue;
            }
            0x54408C => {
                esi = (self.m.r8(edx) as u32);
                ebp = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x5440AD; continue; }
                pc = 0x544096;
                continue;
            }
            0x544096 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5440BD; continue; }
                pc = 0x5440A3;
                continue;
            }
            0x5440A3 => {
                esi = (self.m.r8(edx) as u32);
                ecx = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ecx;
                esi = esi.wrapping_sub(ecx);
                if fl_a == fl_b { pc = 0x5440BD; continue; }
                pc = 0x5440AD;
                continue;
            }
            0x5440AD => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi; fl_b = ecx;
                eax = 1;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5440C1; continue; }
                pc = 0x5440B8;
                continue;
            }
            0x5440B8 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5440C1;
                continue;
            }
            0x5440BD => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5440C1;
                continue;
            }
            0x5440C1 => {
                fl_a = eax; fl_b = ecx;
                if fl_a != fl_b { pc = 0x54414E; continue; }
                pc = 0x5440C9;
                continue;
            }
            0x5440C9 => {
                edx = self.m.r32(esp.wrapping_add(0x5F8));
                eax = (eax & !0xFF) | (((self.m.r8(edx.wrapping_add(0x129)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x75) & 0xFF);
                if fl_a != fl_b { pc = 0x5440DF; continue; }
                pc = 0x5440DA;
                continue;
            }
            0x5440DA => {
                self.m.w32(ebx.wrapping_add(0x14), (ecx));
                pc = 0x5440EE;
                continue;
            }
            0x5440DF => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0xEB) & 0xFF);
                if fl_a != fl_b { pc = 0x5451D9; continue; }
                pc = 0x5440E7;
                continue;
            }
            0x5440E7 => {
                self.m.w32(ebx.wrapping_add(0x14), (0xFFFFFFFF));
                pc = 0x5440EE;
                continue;
            }
            0x5440EE => {
                eax = 2;
                esi = 4;
                { let v = 0x4F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebx.wrapping_add(8), (eax));
                self.m.w32(ebx.wrapping_add(4), (esi));
                self.m.w32(ebx.wrapping_add(0x24), (ecx));
                self.m.w32(ebx.wrapping_add(0xC), (eax));
                self.m.w32(ebx.wrapping_add(0x18), (1));
                self.m.w32(ebx.wrapping_add(0x1C), (ecx));
                self.m.w32(ebx.wrapping_add(0x20), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x544118);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x544118); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5432E0, 0x544118);
                ecx = self.m.r32(ebx);
                ecx = self.m.r32(ecx.wrapping_add(0x510));
                { let v = 0x4E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ecx.wrapping_add(0x77A0), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54412D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x54412D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5432E0, 0x54412D);
                edx = self.m.r32(ebx);
                ecx = self.m.r32(edx.wrapping_add(0x510));
                self.m.w32(ecx.wrapping_add(0x77A4), (eax));
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(0x510));
                self.m.w32(eax.wrapping_add(0x77D0), (esi));
                pc = 0x543DD3;
                continue;
            }
            0x54414E => {
                ebp = self.m.r32(esp.wrapping_add(0x5F8));
                pc = 0x544155;
                continue;
            }
            0x544155 => {
                fl_a = edi; fl_b = 0x1E7;
                if fl_a < fl_b { pc = 0x544209; continue; }
                pc = 0x544161;
                continue;
            }
            0x544161 => {
                eax = 0x1E7;
                ecx = 0x669028;
                edx = ebp;
                pc = 0x544170;
                continue;
            }
            0x544170 => {
                esi = self.m.r32(edx);
                fl_a = esi; fl_b = self.m.r32(ecx);
                if fl_a != fl_b { pc = 0x544188; continue; }
                pc = 0x544176;
                continue;
            }
            0x544176 => {
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = 4;
                if fl_a >= fl_b { pc = 0x544170; continue; }
                pc = 0x544184;
                continue;
            }
            0x544184 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5441E7; continue; }
                pc = 0x544188;
                continue;
            }
            0x544188 => {
                ebp = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x5441D7; continue; }
                pc = 0x544192;
                continue;
            }
            0x544192 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5441E7; continue; }
                pc = 0x54419F;
                continue;
            }
            0x54419F => {
                ebp = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x5441D7; continue; }
                pc = 0x5441A9;
                continue;
            }
            0x5441A9 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5441E7; continue; }
                pc = 0x5441B6;
                continue;
            }
            0x5441B6 => {
                ebp = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x5441D7; continue; }
                pc = 0x5441C0;
                continue;
            }
            0x5441C0 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5441E7; continue; }
                pc = 0x5441CD;
                continue;
            }
            0x5441CD => {
                eax = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                if fl_a == fl_b { pc = 0x5441E7; continue; }
                pc = 0x5441D7;
                continue;
            }
            0x5441D7 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi; fl_b = ecx;
                eax = 1;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5441EB; continue; }
                pc = 0x5441E2;
                continue;
            }
            0x5441E2 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5441EB;
                continue;
            }
            0x5441E7 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5441EB;
                continue;
            }
            0x5441EB => {
                fl_a = eax; fl_b = ecx;
                if fl_a != fl_b { pc = 0x544202; continue; }
                pc = 0x5441EF;
                continue;
            }
            0x5441EF => {
                self.m.w32(ebx.wrapping_add(4), (3));
                self.m.w32(ebx.wrapping_add(0x14), (0xFFFFFFFF));
                pc = 0x543F6B;
                continue;
            }
            0x544202 => {
                ebp = self.m.r32(esp.wrapping_add(0x5F8));
                pc = 0x544209;
                continue;
            }
            0x544209 => {
                fl_a = edi; fl_b = 0x123;
                if fl_a < fl_b { pc = 0x5451D9; continue; }
                pc = 0x544215;
                continue;
            }
            0x544215 => {
                edi = self.m.r32(ebp.wrapping_add(0x11F));
                fl_a = edi; fl_b = 0x402606;
                if fl_a != fl_b { pc = 0x544746; continue; }
                pc = 0x544227;
                continue;
            }
            0x544227 => {
                eax = 0xFA;
                ecx = 0x669210;
                edx = ebp;
                pc = 0x544233;
                continue;
            }
            0x544233 => {
                esi = self.m.r32(edx);
                fl_a = esi; fl_b = self.m.r32(ecx);
                if fl_a != fl_b { pc = 0x54424B; continue; }
                pc = 0x544239;
                continue;
            }
            0x544239 => {
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = 4;
                if fl_a >= fl_b { pc = 0x544233; continue; }
                pc = 0x544247;
                continue;
            }
            0x544247 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5442AA; continue; }
                pc = 0x54424B;
                continue;
            }
            0x54424B => {
                esi = (self.m.r8(edx) as u32);
                ebp = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x54429A; continue; }
                pc = 0x544255;
                continue;
            }
            0x544255 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5442AA; continue; }
                pc = 0x544262;
                continue;
            }
            0x544262 => {
                esi = (self.m.r8(edx) as u32);
                ebp = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x54429A; continue; }
                pc = 0x54426C;
                continue;
            }
            0x54426C => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5442AA; continue; }
                pc = 0x544279;
                continue;
            }
            0x544279 => {
                esi = (self.m.r8(edx) as u32);
                ebp = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x54429A; continue; }
                pc = 0x544283;
                continue;
            }
            0x544283 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5442AA; continue; }
                pc = 0x544290;
                continue;
            }
            0x544290 => {
                esi = (self.m.r8(edx) as u32);
                edx = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5442AA; continue; }
                pc = 0x54429A;
                continue;
            }
            0x54429A => {
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi; fl_b = ebp;
                eax = 1;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5442AE; continue; }
                pc = 0x5442A5;
                continue;
            }
            0x5442A5 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5442AE;
                continue;
            }
            0x5442AA => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebp = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5442AE;
                continue;
            }
            0x5442AE => {
                fl_a = eax; fl_b = ebp;
                if fl_a != fl_b { pc = 0x5442CB; continue; }
                pc = 0x5442B2;
                continue;
            }
            0x5442B2 => {
                eax = 2;
                self.m.w32(ebx.wrapping_add(8), (eax));
                self.m.w32(ebx.wrapping_add(0x14), (ebp));
                self.m.w32(ebx.wrapping_add(0xC), (eax));
                self.m.w32(ebx.wrapping_add(0x1C), (ebp));
                self.m.w32(ebx.wrapping_add(0x20), (ebp));
                pc = 0x543D97;
                continue;
            }
            0x5442CB => {
                edx = self.m.r32(esp.wrapping_add(0x5F8));
                eax = 0x11F;
                ecx = 0x669310;
                pc = 0x5442E0;
                continue;
            }
            0x5442E0 => {
                esi = self.m.r32(edx);
                fl_a = esi; fl_b = self.m.r32(ecx);
                if fl_a != fl_b { pc = 0x5442F8; continue; }
                pc = 0x5442E6;
                continue;
            }
            0x5442E6 => {
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = 4;
                if fl_a >= fl_b { pc = 0x5442E0; continue; }
                pc = 0x5442F4;
                continue;
            }
            0x5442F4 => {
                fl_a = eax; fl_b = ebp;
                if fl_a == fl_b { pc = 0x544355; continue; }
                pc = 0x5442F8;
                continue;
            }
            0x5442F8 => {
                ebp = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x544347; continue; }
                pc = 0x544302;
                continue;
            }
            0x544302 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x544355; continue; }
                pc = 0x54430F;
                continue;
            }
            0x54430F => {
                ebp = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x544347; continue; }
                pc = 0x544319;
                continue;
            }
            0x544319 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x544355; continue; }
                pc = 0x544326;
                continue;
            }
            0x544326 => {
                ebp = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x544347; continue; }
                pc = 0x544330;
                continue;
            }
            0x544330 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x544355; continue; }
                pc = 0x54433D;
                continue;
            }
            0x54433D => {
                eax = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                if fl_a == fl_b { pc = 0x544355; continue; }
                pc = 0x544347;
                continue;
            }
            0x544347 => {
                fl_a = esi & esi; fl_b = 0;
                eax = 1;
                if (fl_a as i32) > 0 { pc = 0x544357; continue; }
                pc = 0x544350;
                continue;
            }
            0x544350 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x544357;
                continue;
            }
            0x544355 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x544357;
                continue;
            }
            0x544357 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = esi;
                if fl_a != fl_b { pc = 0x54436F; continue; }
                pc = 0x54435D;
                continue;
            }
            0x54435D => {
                self.m.w32(ebx.wrapping_add(0x14), (esi));
                self.m.w32(ebx.wrapping_add(0xC), (1));
                self.m.w32(ebx.wrapping_add(0x1C), (esi));
                pc = 0x543D90;
                continue;
            }
            0x54436F => {
                edx = self.m.r32(esp.wrapping_add(0x5F8));
                eax = 0x114;
                ecx = 0x669430;
                pc = 0x544380;
                continue;
            }
            0x544380 => {
                ebp = self.m.r32(edx);
                fl_a = ebp; fl_b = self.m.r32(ecx);
                if fl_a != fl_b { pc = 0x544398; continue; }
                pc = 0x544386;
                continue;
            }
            0x544386 => {
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = 4;
                if fl_a >= fl_b { pc = 0x544380; continue; }
                pc = 0x544394;
                continue;
            }
            0x544394 => {
                fl_a = eax; fl_b = esi;
                if fl_a == fl_b { pc = 0x5443F5; continue; }
                pc = 0x544398;
                continue;
            }
            0x544398 => {
                esi = (self.m.r8(edx) as u32);
                ebp = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x5443E7; continue; }
                pc = 0x5443A2;
                continue;
            }
            0x5443A2 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5443F5; continue; }
                pc = 0x5443AF;
                continue;
            }
            0x5443AF => {
                esi = (self.m.r8(edx) as u32);
                ebp = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x5443E7; continue; }
                pc = 0x5443B9;
                continue;
            }
            0x5443B9 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5443F5; continue; }
                pc = 0x5443C6;
                continue;
            }
            0x5443C6 => {
                esi = (self.m.r8(edx) as u32);
                ebp = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x5443E7; continue; }
                pc = 0x5443D0;
                continue;
            }
            0x5443D0 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5443F5; continue; }
                pc = 0x5443DD;
                continue;
            }
            0x5443DD => {
                esi = (self.m.r8(edx) as u32);
                edx = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5443F5; continue; }
                pc = 0x5443E7;
                continue;
            }
            0x5443E7 => {
                fl_a = esi & esi; fl_b = 0;
                eax = 1;
                if (fl_a as i32) > 0 { pc = 0x5443F7; continue; }
                pc = 0x5443F0;
                continue;
            }
            0x5443F0 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5443F7;
                continue;
            }
            0x5443F5 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5443F7;
                continue;
            }
            0x5443F7 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x544424; continue; }
                pc = 0x5443FB;
                continue;
            }
            0x5443FB => {
                self.m.w32(ebx.wrapping_add(4), (3));
                pc = 0x544402;
                continue;
            }
            0x544402 => {
                self.m.w32(ebx.wrapping_add(8), (1));
                pc = 0x544409;
                continue;
            }
            0x544409 => {
                self.m.w32(ebx.wrapping_add(0x24), (0));
                self.m.w32(ebx.wrapping_add(0x14), (0xFFFFFFFF));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x5E0;
                esp = esp.wrapping_add(0x5E0);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x544424 => {
                edx = self.m.r32(esp.wrapping_add(0x5F8));
                eax = 0x41;
                ecx = 0x669548;
                pc = 0x544435;
                continue;
            }
            0x544435 => {
                esi = self.m.r32(edx);
                fl_a = esi; fl_b = self.m.r32(ecx);
                if fl_a != fl_b { pc = 0x54444D; continue; }
                pc = 0x54443B;
                continue;
            }
            0x54443B => {
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = 4;
                if fl_a >= fl_b { pc = 0x544435; continue; }
                pc = 0x544449;
                continue;
            }
            0x544449 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5444AA; continue; }
                pc = 0x54444D;
                continue;
            }
            0x54444D => {
                ebp = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x54449C; continue; }
                pc = 0x544457;
                continue;
            }
            0x544457 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5444AA; continue; }
                pc = 0x544464;
                continue;
            }
            0x544464 => {
                ebp = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x54449C; continue; }
                pc = 0x54446E;
                continue;
            }
            0x54446E => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5444AA; continue; }
                pc = 0x54447B;
                continue;
            }
            0x54447B => {
                ebp = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x54449C; continue; }
                pc = 0x544485;
                continue;
            }
            0x544485 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5444AA; continue; }
                pc = 0x544492;
                continue;
            }
            0x544492 => {
                eax = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                if fl_a == fl_b { pc = 0x5444AA; continue; }
                pc = 0x54449C;
                continue;
            }
            0x54449C => {
                fl_a = esi & esi; fl_b = 0;
                eax = 1;
                if (fl_a as i32) > 0 { pc = 0x5444AC; continue; }
                pc = 0x5444A5;
                continue;
            }
            0x5444A5 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5444AC;
                continue;
            }
            0x5444AA => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5444AC;
                continue;
            }
            0x5444AC => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x544577; continue; }
                pc = 0x5444B4;
                continue;
            }
            0x5444B4 => {
                edx = self.m.r32(esp.wrapping_add(0x5F8));
                eax = (eax & !0xFF) | (((self.m.r8(edx.wrapping_add(0x41)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x27) & 0xFF);
                if fl_a == fl_b { pc = 0x5444CA; continue; }
                pc = 0x5444C2;
                continue;
            }
            0x5444C2 => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x39) & 0xFF);
                if fl_a != fl_b { pc = 0x54457E; continue; }
                pc = 0x5444CA;
                continue;
            }
            0x5444CA => {
                eax = 0xDC;
                ecx = 0x669590;
                let addo = 0x42;
                edx = edx.wrapping_add(0x42);
                fl_a = edx; fl_b = addo;
                pc = 0x5444D7;
                continue;
            }
            0x5444D7 => {
                esi = self.m.r32(edx);
                fl_a = esi; fl_b = self.m.r32(ecx);
                if fl_a != fl_b { pc = 0x5444EF; continue; }
                pc = 0x5444DD;
                continue;
            }
            0x5444DD => {
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = 4;
                if fl_a >= fl_b { pc = 0x5444D7; continue; }
                pc = 0x5444EB;
                continue;
            }
            0x5444EB => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54454C; continue; }
                pc = 0x5444EF;
                continue;
            }
            0x5444EF => {
                esi = (self.m.r8(edx) as u32);
                ebp = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x54453E; continue; }
                pc = 0x5444F9;
                continue;
            }
            0x5444F9 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54454C; continue; }
                pc = 0x544506;
                continue;
            }
            0x544506 => {
                esi = (self.m.r8(edx) as u32);
                ebp = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x54453E; continue; }
                pc = 0x544510;
                continue;
            }
            0x544510 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54454C; continue; }
                pc = 0x54451D;
                continue;
            }
            0x54451D => {
                esi = (self.m.r8(edx) as u32);
                ebp = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x54453E; continue; }
                pc = 0x544527;
                continue;
            }
            0x544527 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54454C; continue; }
                pc = 0x544534;
                continue;
            }
            0x544534 => {
                esi = (self.m.r8(edx) as u32);
                ecx = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ecx;
                esi = esi.wrapping_sub(ecx);
                if fl_a == fl_b { pc = 0x54454C; continue; }
                pc = 0x54453E;
                continue;
            }
            0x54453E => {
                fl_a = esi & esi; fl_b = 0;
                eax = 1;
                if (fl_a as i32) > 0 { pc = 0x54454E; continue; }
                pc = 0x544547;
                continue;
            }
            0x544547 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x54454E;
                continue;
            }
            0x54454C => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x54454E;
                continue;
            }
            0x54454E => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x544577; continue; }
                pc = 0x544552;
                continue;
            }
            0x544552 => {
                self.m.w32(ebx.wrapping_add(4), (3));
                self.m.w32(ebx.wrapping_add(0x24), (eax));
                self.m.w32(ebx.wrapping_add(8), (2));
                self.m.w32(ebx.wrapping_add(0x14), (0xFFFFFFFF));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x5E0;
                esp = esp.wrapping_add(0x5E0);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x544577 => {
                edx = self.m.r32(esp.wrapping_add(0x5F8));
                pc = 0x54457E;
                continue;
            }
            0x54457E => {
                eax = 0x100;
                ecx = 0x669670;
                pc = 0x544588;
                continue;
            }
            0x544588 => {
                esi = self.m.r32(edx);
                fl_a = esi; fl_b = self.m.r32(ecx);
                if fl_a != fl_b { pc = 0x5445A0; continue; }
                pc = 0x54458E;
                continue;
            }
            0x54458E => {
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = 4;
                if fl_a >= fl_b { pc = 0x544588; continue; }
                pc = 0x54459C;
                continue;
            }
            0x54459C => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5445FD; continue; }
                pc = 0x5445A0;
                continue;
            }
            0x5445A0 => {
                ebp = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x5445EF; continue; }
                pc = 0x5445AA;
                continue;
            }
            0x5445AA => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5445FD; continue; }
                pc = 0x5445B7;
                continue;
            }
            0x5445B7 => {
                ebp = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x5445EF; continue; }
                pc = 0x5445C1;
                continue;
            }
            0x5445C1 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5445FD; continue; }
                pc = 0x5445CE;
                continue;
            }
            0x5445CE => {
                ebp = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x5445EF; continue; }
                pc = 0x5445D8;
                continue;
            }
            0x5445D8 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5445FD; continue; }
                pc = 0x5445E5;
                continue;
            }
            0x5445E5 => {
                eax = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                if fl_a == fl_b { pc = 0x5445FD; continue; }
                pc = 0x5445EF;
                continue;
            }
            0x5445EF => {
                fl_a = esi & esi; fl_b = 0;
                eax = 1;
                if (fl_a as i32) > 0 { pc = 0x5445FF; continue; }
                pc = 0x5445F8;
                continue;
            }
            0x5445F8 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5445FF;
                continue;
            }
            0x5445FD => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5445FF;
                continue;
            }
            0x5445FF => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5443FB; continue; }
                pc = 0x544607;
                continue;
            }
            0x544607 => {
                edx = self.m.r32(esp.wrapping_add(0x5F8));
                eax = 0x1A;
                ecx = 0x669774;
                pc = 0x544618;
                continue;
            }
            0x544618 => {
                esi = self.m.r32(edx);
                fl_a = esi; fl_b = self.m.r32(ecx);
                if fl_a != fl_b { pc = 0x544630; continue; }
                pc = 0x54461E;
                continue;
            }
            0x54461E => {
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = 4;
                if fl_a >= fl_b { pc = 0x544618; continue; }
                pc = 0x54462C;
                continue;
            }
            0x54462C => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54468D; continue; }
                pc = 0x544630;
                continue;
            }
            0x544630 => {
                esi = (self.m.r8(edx) as u32);
                ebp = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x54467F; continue; }
                pc = 0x54463A;
                continue;
            }
            0x54463A => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54468D; continue; }
                pc = 0x544647;
                continue;
            }
            0x544647 => {
                esi = (self.m.r8(edx) as u32);
                ebp = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x54467F; continue; }
                pc = 0x544651;
                continue;
            }
            0x544651 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54468D; continue; }
                pc = 0x54465E;
                continue;
            }
            0x54465E => {
                esi = (self.m.r8(edx) as u32);
                ebp = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x54467F; continue; }
                pc = 0x544668;
                continue;
            }
            0x544668 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54468D; continue; }
                pc = 0x544675;
                continue;
            }
            0x544675 => {
                esi = (self.m.r8(edx) as u32);
                ecx = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ecx;
                esi = esi.wrapping_sub(ecx);
                if fl_a == fl_b { pc = 0x54468D; continue; }
                pc = 0x54467F;
                continue;
            }
            0x54467F => {
                fl_a = esi & esi; fl_b = 0;
                eax = 1;
                if (fl_a as i32) > 0 { pc = 0x54468F; continue; }
                pc = 0x544688;
                continue;
            }
            0x544688 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x54468F;
                continue;
            }
            0x54468D => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x54468F;
                continue;
            }
            0x54468F => {
                fl_a = eax & eax; fl_b = 0;
                ebp = self.m.r32(esp.wrapping_add(0x5F8));
                if fl_a != 0 { pc = 0x544746; continue; }
                pc = 0x54469E;
                continue;
            }
            0x54469E => {
                eax = (eax & !0xFF) | (((self.m.r8(ebp.wrapping_add(0x1A)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x79) & 0xFF);
                if fl_a == fl_b { pc = 0x5446AD; continue; }
                pc = 0x5446A5;
                continue;
            }
            0x5446A5 => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x7D) & 0xFF);
                if fl_a != fl_b { pc = 0x544746; continue; }
                pc = 0x5446AD;
                continue;
            }
            0x5446AD => {
                eax = 0xE7;
                ecx = 0x669790;
                edx = ebp.wrapping_add(0x1B);
                pc = 0x5446C0;
                continue;
            }
            0x5446C0 => {
                esi = self.m.r32(edx);
                fl_a = esi; fl_b = self.m.r32(ecx);
                if fl_a != fl_b { pc = 0x5446D8; continue; }
                pc = 0x5446C6;
                continue;
            }
            0x5446C6 => {
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = 4;
                if fl_a >= fl_b { pc = 0x5446C0; continue; }
                pc = 0x5446D4;
                continue;
            }
            0x5446D4 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x544735; continue; }
                pc = 0x5446D8;
                continue;
            }
            0x5446D8 => {
                ebp = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x544727; continue; }
                pc = 0x5446E2;
                continue;
            }
            0x5446E2 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x544735; continue; }
                pc = 0x5446EF;
                continue;
            }
            0x5446EF => {
                ebp = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x544727; continue; }
                pc = 0x5446F9;
                continue;
            }
            0x5446F9 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x544735; continue; }
                pc = 0x544706;
                continue;
            }
            0x544706 => {
                ebp = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x544727; continue; }
                pc = 0x544710;
                continue;
            }
            0x544710 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x544735; continue; }
                pc = 0x54471D;
                continue;
            }
            0x54471D => {
                eax = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                if fl_a == fl_b { pc = 0x544735; continue; }
                pc = 0x544727;
                continue;
            }
            0x544727 => {
                fl_a = esi & esi; fl_b = 0;
                eax = 1;
                if (fl_a as i32) > 0 { pc = 0x544737; continue; }
                pc = 0x544730;
                continue;
            }
            0x544730 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x544737;
                continue;
            }
            0x544735 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x544737;
                continue;
            }
            0x544737 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5443FB; continue; }
                pc = 0x54473F;
                continue;
            }
            0x54473F => {
                ebp = self.m.r32(esp.wrapping_add(0x5F8));
                pc = 0x544746;
                continue;
            }
            0x544746 => {
                fl_a = edi; fl_b = 0x405839;
                if fl_a != fl_b { pc = 0x54488A; continue; }
                pc = 0x544752;
                continue;
            }
            0x544752 => {
                eax = 0x11A;
                ecx = 0x669878;
                edx = ebp;
                pc = 0x544760;
                continue;
            }
            0x544760 => {
                esi = self.m.r32(edx);
                fl_a = esi; fl_b = self.m.r32(ecx);
                if fl_a != fl_b { pc = 0x544778; continue; }
                pc = 0x544766;
                continue;
            }
            0x544766 => {
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = 4;
                if fl_a >= fl_b { pc = 0x544760; continue; }
                pc = 0x544774;
                continue;
            }
            0x544774 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5447D5; continue; }
                pc = 0x544778;
                continue;
            }
            0x544778 => {
                esi = (self.m.r8(edx) as u32);
                ebp = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x5447C7; continue; }
                pc = 0x544782;
                continue;
            }
            0x544782 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5447D5; continue; }
                pc = 0x54478F;
                continue;
            }
            0x54478F => {
                esi = (self.m.r8(edx) as u32);
                ebp = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x5447C7; continue; }
                pc = 0x544799;
                continue;
            }
            0x544799 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5447D5; continue; }
                pc = 0x5447A6;
                continue;
            }
            0x5447A6 => {
                esi = (self.m.r8(edx) as u32);
                ebp = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x5447C7; continue; }
                pc = 0x5447B0;
                continue;
            }
            0x5447B0 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5447D5; continue; }
                pc = 0x5447BD;
                continue;
            }
            0x5447BD => {
                esi = (self.m.r8(edx) as u32);
                ecx = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ecx;
                esi = esi.wrapping_sub(ecx);
                if fl_a == fl_b { pc = 0x5447D5; continue; }
                pc = 0x5447C7;
                continue;
            }
            0x5447C7 => {
                fl_a = esi & esi; fl_b = 0;
                eax = 1;
                if (fl_a as i32) > 0 { pc = 0x5447D7; continue; }
                pc = 0x5447D0;
                continue;
            }
            0x5447D0 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5447D7;
                continue;
            }
            0x5447D5 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5447D7;
                continue;
            }
            0x5447D7 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5447E7; continue; }
                pc = 0x5447DB;
                continue;
            }
            0x5447DB => {
                self.m.w32(ebx.wrapping_add(4), (2));
                pc = 0x544402;
                continue;
            }
            0x5447E7 => {
                edx = self.m.r32(esp.wrapping_add(0x5F8));
                eax = 0xAF;
                ecx = 0x669998;
                pc = 0x5447F8;
                continue;
            }
            0x5447F8 => {
                esi = self.m.r32(edx);
                fl_a = esi; fl_b = self.m.r32(ecx);
                if fl_a != fl_b { pc = 0x544810; continue; }
                pc = 0x5447FE;
                continue;
            }
            0x5447FE => {
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = 4;
                if fl_a >= fl_b { pc = 0x5447F8; continue; }
                pc = 0x54480C;
                continue;
            }
            0x54480C => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54486D; continue; }
                pc = 0x544810;
                continue;
            }
            0x544810 => {
                ebp = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x54485F; continue; }
                pc = 0x54481A;
                continue;
            }
            0x54481A => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54486D; continue; }
                pc = 0x544827;
                continue;
            }
            0x544827 => {
                ebp = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x54485F; continue; }
                pc = 0x544831;
                continue;
            }
            0x544831 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54486D; continue; }
                pc = 0x54483E;
                continue;
            }
            0x54483E => {
                ebp = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x54485F; continue; }
                pc = 0x544848;
                continue;
            }
            0x544848 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54486D; continue; }
                pc = 0x544855;
                continue;
            }
            0x544855 => {
                eax = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                if fl_a == fl_b { pc = 0x54486D; continue; }
                pc = 0x54485F;
                continue;
            }
            0x54485F => {
                fl_a = esi & esi; fl_b = 0;
                eax = 1;
                if (fl_a as i32) > 0 { pc = 0x54486F; continue; }
                pc = 0x544868;
                continue;
            }
            0x544868 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x54486F;
                continue;
            }
            0x54486D => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x54486F;
                continue;
            }
            0x54486F => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x544883; continue; }
                pc = 0x544873;
                continue;
            }
            0x544873 => {
                eax = 1;
                self.m.w32(ebx.wrapping_add(4), (eax));
                self.m.w32(ebx.wrapping_add(8), (eax));
                pc = 0x544409;
                continue;
            }
            0x544883 => {
                ebp = self.m.r32(esp.wrapping_add(0x5F8));
                pc = 0x54488A;
                continue;
            }
            0x54488A => {
                fl_a = edi; fl_b = 0x401DDE;
                if fl_a != fl_b { pc = 0x5451D9; continue; }
                pc = 0x544896;
                continue;
            }
            0x544896 => {
                eax = 0x24;
                ecx = 0x669A48;
                edx = ebp;
                pc = 0x5448A2;
                continue;
            }
            0x5448A2 => {
                esi = self.m.r32(edx);
                fl_a = esi; fl_b = self.m.r32(ecx);
                if fl_a != fl_b { pc = 0x5448BA; continue; }
                pc = 0x5448A8;
                continue;
            }
            0x5448A8 => {
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = 4;
                if fl_a >= fl_b { pc = 0x5448A2; continue; }
                pc = 0x5448B6;
                continue;
            }
            0x5448B6 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x544917; continue; }
                pc = 0x5448BA;
                continue;
            }
            0x5448BA => {
                esi = (self.m.r8(edx) as u32);
                edi = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                if fl_a != fl_b { pc = 0x544909; continue; }
                pc = 0x5448C4;
                continue;
            }
            0x5448C4 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x544917; continue; }
                pc = 0x5448D1;
                continue;
            }
            0x5448D1 => {
                esi = (self.m.r8(edx) as u32);
                edi = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                if fl_a != fl_b { pc = 0x544909; continue; }
                pc = 0x5448DB;
                continue;
            }
            0x5448DB => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x544917; continue; }
                pc = 0x5448E8;
                continue;
            }
            0x5448E8 => {
                esi = (self.m.r8(edx) as u32);
                edi = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                if fl_a != fl_b { pc = 0x544909; continue; }
                pc = 0x5448F2;
                continue;
            }
            0x5448F2 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x544917; continue; }
                pc = 0x5448FF;
                continue;
            }
            0x5448FF => {
                esi = (self.m.r8(edx) as u32);
                ecx = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ecx;
                esi = esi.wrapping_sub(ecx);
                if fl_a == fl_b { pc = 0x544917; continue; }
                pc = 0x544909;
                continue;
            }
            0x544909 => {
                fl_a = esi & esi; fl_b = 0;
                eax = 1;
                if (fl_a as i32) > 0 { pc = 0x544919; continue; }
                pc = 0x544912;
                continue;
            }
            0x544912 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x544919;
                continue;
            }
            0x544917 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x544919;
                continue;
            }
            0x544919 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x544D5C; continue; }
                pc = 0x544921;
                continue;
            }
            0x544921 => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x25)) as u32)) & 0xFF); fl_b = ((0x51) & 0xFF);
                if fl_a != fl_b { pc = 0x544D5C; continue; }
                pc = 0x54492B;
                continue;
            }
            0x54492B => {
                ecx = eax.wrapping_add(0x24);
                { let v = 0x123; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                esi = esp.wrapping_add(0x34);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54493E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_543290(&mut r) { self.gen_bt.push(0x54493E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5432E0, 0x54493E);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5451D9; continue; }
                pc = 0x544946;
                continue;
            }
            0x544946 => {
                eax = 0x4B;
                ecx = 0x669A70;
                edx = esp.wrapping_add(0x56);
                pc = 0x544954;
                continue;
            }
            0x544954 => {
                esi = self.m.r32(edx);
                fl_a = esi; fl_b = self.m.r32(ecx);
                if fl_a != fl_b { pc = 0x54496C; continue; }
                pc = 0x54495A;
                continue;
            }
            0x54495A => {
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = 4;
                if fl_a >= fl_b { pc = 0x544954; continue; }
                pc = 0x544968;
                continue;
            }
            0x544968 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5449C9; continue; }
                pc = 0x54496C;
                continue;
            }
            0x54496C => {
                edi = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                if fl_a != fl_b { pc = 0x5449BB; continue; }
                pc = 0x544976;
                continue;
            }
            0x544976 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5449C9; continue; }
                pc = 0x544983;
                continue;
            }
            0x544983 => {
                edi = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                if fl_a != fl_b { pc = 0x5449BB; continue; }
                pc = 0x54498D;
                continue;
            }
            0x54498D => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5449C9; continue; }
                pc = 0x54499A;
                continue;
            }
            0x54499A => {
                edi = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                if fl_a != fl_b { pc = 0x5449BB; continue; }
                pc = 0x5449A4;
                continue;
            }
            0x5449A4 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5449C9; continue; }
                pc = 0x5449B1;
                continue;
            }
            0x5449B1 => {
                eax = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                if fl_a == fl_b { pc = 0x5449C9; continue; }
                pc = 0x5449BB;
                continue;
            }
            0x5449BB => {
                fl_a = esi & esi; fl_b = 0;
                eax = 1;
                if (fl_a as i32) > 0 { pc = 0x5449CB; continue; }
                pc = 0x5449C4;
                continue;
            }
            0x5449C4 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5449CB;
                continue;
            }
            0x5449C9 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5449CB;
                continue;
            }
            0x5449CB => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x544A8A; continue; }
                pc = 0x5449D3;
                continue;
            }
            0x5449D3 => {
                edi = self.m.r32(ebx);
                ecx = self.m.r32(edi.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xEF38)); fl_b = eax;
                if fl_a == fl_b { pc = 0x544A6F; continue; }
                pc = 0x5449E4;
                continue;
            }
            0x5449E4 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5449E9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f100(&mut r) { self.gen_bt.push(0x5449E9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5432E0, 0x5449E9);
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(0x24));
                ecx = self.m.r32(eax.wrapping_add(0xEF38));
                { let v = 0x664488; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x64946C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x544A00);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x544A00); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5432E0, 0x544A00);
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(0x24));
                esi = self.m.r32(eax.wrapping_add(0xEF38));
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                { let v = 0x723; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x544A18);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x544A18); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5432E0, 0x544A18);
                fl_a = (((self.m.r8(0x6B39C2) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x544A25; continue; }
                pc = 0x544A21;
                continue;
            }
            0x544A21 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x544A4F;
                continue;
            }
            0x544A25 => {
                { let v = 0x3FFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x544A35);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d34f0(&mut r) { self.gen_bt.push(0x544A35); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5432E0, 0x544A35);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x544A3D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_592300(&mut r) { self.gen_bt.push(0x544A3D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5432E0, 0x544A3D);
                ecx = eax;
                eax = 0x779428;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x544A49);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_439400(&mut r) { self.gen_bt.push(0x544A49); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5432E0, 0x544A49);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x544A4F;
                continue;
            }
            0x544A4F => {
                let tgt = self.m.r32(0x649468);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x544A55);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x544A55); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5432E0, 0x544A55);
                ecx = self.m.r32(ebx);
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = self.m.r32(edx.wrapping_add(0xEF38));
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x6492D4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x544A6C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x544A6C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5432E0, 0x544A6C);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x544A6F;
                continue;
            }
            0x544A6F => {
                self.m.w32(ebx.wrapping_add(8), (1));
                self.m.w32(ebx.wrapping_add(0x14), (0));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x5E0;
                esp = esp.wrapping_add(0x5E0);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x544A8A => {
                eax = 0x15;
                ecx = 0x669ABC;
                edx = esp.wrapping_add(0x56);
                pc = 0x544A98;
                continue;
            }
            0x544A98 => {
                esi = self.m.r32(edx);
                fl_a = esi; fl_b = self.m.r32(ecx);
                if fl_a != fl_b { pc = 0x544AB0; continue; }
                pc = 0x544A9E;
                continue;
            }
            0x544A9E => {
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = 4;
                if fl_a >= fl_b { pc = 0x544A98; continue; }
                pc = 0x544AAC;
                continue;
            }
            0x544AAC => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x544B0D; continue; }
                pc = 0x544AB0;
                continue;
            }
            0x544AB0 => {
                esi = (self.m.r8(edx) as u32);
                edi = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                if fl_a != fl_b { pc = 0x544AFF; continue; }
                pc = 0x544ABA;
                continue;
            }
            0x544ABA => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x544B0D; continue; }
                pc = 0x544AC7;
                continue;
            }
            0x544AC7 => {
                esi = (self.m.r8(edx) as u32);
                edi = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                if fl_a != fl_b { pc = 0x544AFF; continue; }
                pc = 0x544AD1;
                continue;
            }
            0x544AD1 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x544B0D; continue; }
                pc = 0x544ADE;
                continue;
            }
            0x544ADE => {
                esi = (self.m.r8(edx) as u32);
                edi = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                if fl_a != fl_b { pc = 0x544AFF; continue; }
                pc = 0x544AE8;
                continue;
            }
            0x544AE8 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x544B0D; continue; }
                pc = 0x544AF5;
                continue;
            }
            0x544AF5 => {
                esi = (self.m.r8(edx) as u32);
                ecx = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = ecx;
                esi = esi.wrapping_sub(ecx);
                if fl_a == fl_b { pc = 0x544B0D; continue; }
                pc = 0x544AFF;
                continue;
            }
            0x544AFF => {
                fl_a = esi & esi; fl_b = 0;
                eax = 1;
                if (fl_a as i32) > 0 { pc = 0x544B0F; continue; }
                pc = 0x544B08;
                continue;
            }
            0x544B08 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x544B0F;
                continue;
            }
            0x544B0D => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x544B0F;
                continue;
            }
            0x544B0F => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x544B38; continue; }
                pc = 0x544B13;
                continue;
            }
            0x544B13 => {
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(0x24));
                self.m.w8(eax.wrapping_add(0xD944), (1) as u8);
                ecx = self.m.r32(ebx);
                edx = self.m.r32(ecx.wrapping_add(0x24));
                self.m.w8(edx.wrapping_add(0xD946), (1) as u8);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x5E0;
                esp = esp.wrapping_add(0x5E0);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x544B38 => {
                eax = 0x15;
                ecx = 0x669AD4;
                edx = esp.wrapping_add(0x56);
                pc = 0x544B46;
                continue;
            }
            0x544B46 => {
                esi = self.m.r32(edx);
                fl_a = esi; fl_b = self.m.r32(ecx);
                if fl_a != fl_b { pc = 0x544B5E; continue; }
                pc = 0x544B4C;
                continue;
            }
            0x544B4C => {
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = 4;
                if fl_a >= fl_b { pc = 0x544B46; continue; }
                pc = 0x544B5A;
                continue;
            }
            0x544B5A => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x544BBB; continue; }
                pc = 0x544B5E;
                continue;
            }
            0x544B5E => {
                edi = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                if fl_a != fl_b { pc = 0x544BAD; continue; }
                pc = 0x544B68;
                continue;
            }
            0x544B68 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x544BBB; continue; }
                pc = 0x544B75;
                continue;
            }
            0x544B75 => {
                edi = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                if fl_a != fl_b { pc = 0x544BAD; continue; }
                pc = 0x544B7F;
                continue;
            }
            0x544B7F => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x544BBB; continue; }
                pc = 0x544B8C;
                continue;
            }
            0x544B8C => {
                edi = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                if fl_a != fl_b { pc = 0x544BAD; continue; }
                pc = 0x544B96;
                continue;
            }
            0x544B96 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x544BBB; continue; }
                pc = 0x544BA3;
                continue;
            }
            0x544BA3 => {
                eax = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                if fl_a == fl_b { pc = 0x544BBB; continue; }
                pc = 0x544BAD;
                continue;
            }
            0x544BAD => {
                fl_a = esi & esi; fl_b = 0;
                eax = 1;
                if (fl_a as i32) > 0 { pc = 0x544BBD; continue; }
                pc = 0x544BB6;
                continue;
            }
            0x544BB6 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x544BBD;
                continue;
            }
            0x544BBB => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x544BBD;
                continue;
            }
            0x544BBD => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x544BE6; continue; }
                pc = 0x544BC1;
                continue;
            }
            0x544BC1 => {
                ecx = self.m.r32(ebx);
                edx = self.m.r32(ecx.wrapping_add(0x24));
                self.m.w8(edx.wrapping_add(0xD944), (0) as u8);
                eax = self.m.r32(ebx);
                ecx = self.m.r32(eax.wrapping_add(0x24));
                self.m.w8(ecx.wrapping_add(0xD946), (0) as u8);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x5E0;
                esp = esp.wrapping_add(0x5E0);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x544BE6 => {
                eax = 0xC;
                ecx = 0x669AEC;
                edx = esp.wrapping_add(0x56);
                pc = 0x544BF4;
                continue;
            }
            0x544BF4 => {
                esi = self.m.r32(edx);
                fl_a = esi; fl_b = self.m.r32(ecx);
                if fl_a != fl_b { pc = 0x544C0C; continue; }
                pc = 0x544BFA;
                continue;
            }
            0x544BFA => {
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = 4;
                if fl_a >= fl_b { pc = 0x544BF4; continue; }
                pc = 0x544C08;
                continue;
            }
            0x544C08 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x544C69; continue; }
                pc = 0x544C0C;
                continue;
            }
            0x544C0C => {
                esi = (self.m.r8(edx) as u32);
                edi = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                if fl_a != fl_b { pc = 0x544C5B; continue; }
                pc = 0x544C16;
                continue;
            }
            0x544C16 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x544C69; continue; }
                pc = 0x544C23;
                continue;
            }
            0x544C23 => {
                esi = (self.m.r8(edx) as u32);
                edi = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                if fl_a != fl_b { pc = 0x544C5B; continue; }
                pc = 0x544C2D;
                continue;
            }
            0x544C2D => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x544C69; continue; }
                pc = 0x544C3A;
                continue;
            }
            0x544C3A => {
                esi = (self.m.r8(edx) as u32);
                edi = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                if fl_a != fl_b { pc = 0x544C5B; continue; }
                pc = 0x544C44;
                continue;
            }
            0x544C44 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x544C69; continue; }
                pc = 0x544C51;
                continue;
            }
            0x544C51 => {
                esi = (self.m.r8(edx) as u32);
                edx = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x544C69; continue; }
                pc = 0x544C5B;
                continue;
            }
            0x544C5B => {
                fl_a = esi & esi; fl_b = 0;
                eax = 1;
                if (fl_a as i32) > 0 { pc = 0x544C6B; continue; }
                pc = 0x544C64;
                continue;
            }
            0x544C64 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x544C6B;
                continue;
            }
            0x544C69 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x544C6B;
                continue;
            }
            0x544C6B => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x544D5C; continue; }
                pc = 0x544C73;
                continue;
            }
            0x544C73 => {
                eax = 0x23;
                ecx = 0x669AFC;
                edx = esp.wrapping_add(0x66);
                pc = 0x544C81;
                continue;
            }
            0x544C81 => {
                esi = self.m.r32(edx);
                fl_a = esi; fl_b = self.m.r32(ecx);
                if fl_a != fl_b { pc = 0x544C9D; continue; }
                pc = 0x544C87;
                continue;
            }
            0x544C87 => {
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = 4;
                if fl_a >= fl_b { pc = 0x544C81; continue; }
                pc = 0x544C95;
                continue;
            }
            0x544C95 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x544CFA; continue; }
                pc = 0x544C9D;
                continue;
            }
            0x544C9D => {
                edi = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                if fl_a != fl_b { pc = 0x544CEC; continue; }
                pc = 0x544CA7;
                continue;
            }
            0x544CA7 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x544CFA; continue; }
                pc = 0x544CB4;
                continue;
            }
            0x544CB4 => {
                edi = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                if fl_a != fl_b { pc = 0x544CEC; continue; }
                pc = 0x544CBE;
                continue;
            }
            0x544CBE => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x544CFA; continue; }
                pc = 0x544CCB;
                continue;
            }
            0x544CCB => {
                edi = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                if fl_a != fl_b { pc = 0x544CEC; continue; }
                pc = 0x544CD5;
                continue;
            }
            0x544CD5 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x544CFA; continue; }
                pc = 0x544CE2;
                continue;
            }
            0x544CE2 => {
                eax = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                if fl_a == fl_b { pc = 0x544CFA; continue; }
                pc = 0x544CEC;
                continue;
            }
            0x544CEC => {
                fl_a = esi & esi; fl_b = 0;
                eax = 1;
                if (fl_a as i32) > 0 { pc = 0x544CFC; continue; }
                pc = 0x544CF5;
                continue;
            }
            0x544CF5 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x544CFC;
                continue;
            }
            0x544CFA => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x544CFC;
                continue;
            }
            0x544CFC => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x544D5C; continue; }
                pc = 0x544D04;
                continue;
            }
            0x544D04 => {
                ecx = self.m.r32(esp.wrapping_add(0x62));
                let addo = 0xFFFFDF48;
                ecx = ecx.wrapping_add(0xFFFFDF48);
                fl_a = ecx; fl_b = addo;
                { let v = 0x51C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x544D19);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8786(&mut r) { self.gen_bt.push(0x544D19); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5432E0, 0x544D19);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = edx & edx; fl_b = 0;
                if fl_a != 0 { pc = 0x5451D9; continue; }
                pc = 0x544D24;
                continue;
            }
            0x544D24 => {
                eax = eax.wrapping_mul(0x238);
                let addo = 0x65FC;
                eax = eax.wrapping_add(0x65FC);
                fl_a = eax; fl_b = addo;
                ecx = edx.wrapping_add(0x42);
                edx = edx | 0xFFFFFFFF;
                fl_a = edx; fl_b = 0;
                pc = 0x544D35;
                continue;
            }
            0x544D35 => {
                esi = self.m.r32(ebx);
                self.m.w32(eax.wrapping_add(esi.wrapping_mul(1)).wrapping_sub(0x11C), (edx));
                esi = self.m.r32(ebx);
                self.m.w32(eax.wrapping_add(esi.wrapping_mul(1)), (0));
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x544D35; continue; }
                pc = 0x544D4F;
                continue;
            }
            0x544D4F => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x5E0;
                esp = esp.wrapping_add(0x5E0);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x544D5C => {
                eax = 0x24;
                ecx = 0x669B20;
                edx = ebp;
                pc = 0x544D68;
                continue;
            }
            0x544D68 => {
                esi = self.m.r32(edx);
                fl_a = esi; fl_b = self.m.r32(ecx);
                if fl_a != fl_b { pc = 0x544D84; continue; }
                pc = 0x544D6E;
                continue;
            }
            0x544D6E => {
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = 4;
                if fl_a >= fl_b { pc = 0x544D68; continue; }
                pc = 0x544D7C;
                continue;
            }
            0x544D7C => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x544DE1; continue; }
                pc = 0x544D84;
                continue;
            }
            0x544D84 => {
                esi = (self.m.r8(edx) as u32);
                edi = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                if fl_a != fl_b { pc = 0x544DD3; continue; }
                pc = 0x544D8E;
                continue;
            }
            0x544D8E => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x544DE1; continue; }
                pc = 0x544D9B;
                continue;
            }
            0x544D9B => {
                esi = (self.m.r8(edx) as u32);
                edi = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                if fl_a != fl_b { pc = 0x544DD3; continue; }
                pc = 0x544DA5;
                continue;
            }
            0x544DA5 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x544DE1; continue; }
                pc = 0x544DB2;
                continue;
            }
            0x544DB2 => {
                esi = (self.m.r8(edx) as u32);
                edi = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                if fl_a != fl_b { pc = 0x544DD3; continue; }
                pc = 0x544DBC;
                continue;
            }
            0x544DBC => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x544DE1; continue; }
                pc = 0x544DC9;
                continue;
            }
            0x544DC9 => {
                esi = (self.m.r8(edx) as u32);
                edx = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x544DE1; continue; }
                pc = 0x544DD3;
                continue;
            }
            0x544DD3 => {
                fl_a = esi & esi; fl_b = 0;
                eax = 1;
                if (fl_a as i32) > 0 { pc = 0x544DE3; continue; }
                pc = 0x544DDC;
                continue;
            }
            0x544DDC => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x544DE3;
                continue;
            }
            0x544DE1 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x544DE3;
                continue;
            }
            0x544DE3 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x54507A; continue; }
                pc = 0x544DEB;
                continue;
            }
            0x544DEB => {
                edx = ebp.wrapping_add(0x24);
                eax = 0x2D;
                ecx = 0x669B48;
                esi = edx;
                pc = 0x544E00;
                continue;
            }
            0x544E00 => {
                edi = self.m.r32(esi);
                fl_a = edi; fl_b = self.m.r32(ecx);
                if fl_a != fl_b { pc = 0x544E1C; continue; }
                pc = 0x544E06;
                continue;
            }
            0x544E06 => {
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                fl_a = eax; fl_b = 4;
                if fl_a >= fl_b { pc = 0x544E00; continue; }
                pc = 0x544E14;
                continue;
            }
            0x544E14 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x544E79; continue; }
                pc = 0x544E1C;
                continue;
            }
            0x544E1C => {
                ebp = (self.m.r8(ecx) as u32);
                edi = (self.m.r8(esi) as u32);
                fl_a = edi; fl_b = ebp;
                edi = edi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x544E6B; continue; }
                pc = 0x544E26;
                continue;
            }
            0x544E26 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x544E79; continue; }
                pc = 0x544E33;
                continue;
            }
            0x544E33 => {
                ebp = (self.m.r8(ecx) as u32);
                edi = (self.m.r8(esi) as u32);
                fl_a = edi; fl_b = ebp;
                edi = edi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x544E6B; continue; }
                pc = 0x544E3D;
                continue;
            }
            0x544E3D => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x544E79; continue; }
                pc = 0x544E4A;
                continue;
            }
            0x544E4A => {
                ebp = (self.m.r8(ecx) as u32);
                edi = (self.m.r8(esi) as u32);
                fl_a = edi; fl_b = ebp;
                edi = edi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x544E6B; continue; }
                pc = 0x544E54;
                continue;
            }
            0x544E54 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x544E79; continue; }
                pc = 0x544E61;
                continue;
            }
            0x544E61 => {
                eax = (self.m.r8(ecx) as u32);
                edi = (self.m.r8(esi) as u32);
                fl_a = edi; fl_b = eax;
                edi = edi.wrapping_sub(eax);
                if fl_a == fl_b { pc = 0x544E79; continue; }
                pc = 0x544E6B;
                continue;
            }
            0x544E6B => {
                fl_a = edi & edi; fl_b = 0;
                eax = 1;
                if (fl_a as i32) > 0 { pc = 0x544E7B; continue; }
                pc = 0x544E74;
                continue;
            }
            0x544E74 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x544E7B;
                continue;
            }
            0x544E79 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x544E7B;
                continue;
            }
            0x544E7B => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x544F2F; continue; }
                pc = 0x544E83;
                continue;
            }
            0x544E83 => {
                eax = self.m.r32(esp.wrapping_add(0x5FC));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5451D9; continue; }
                pc = 0x544E92;
                continue;
            }
            0x544E92 => {
                edi = self.m.r32(eax.wrapping_add(0x14));
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x5451D9; continue; }
                pc = 0x544E9D;
                continue;
            }
            0x544E9D => {
                ebp = 0xF;
                ebx = (ebx & !0xFF) | ((0xC0) & 0xFF);
                pc = 0x544EA4;
                continue;
            }
            0x544EA4 => {
                fl_a = self.m.r32(edi.wrapping_add(8)); fl_b = ebp;
                if fl_a != fl_b { pc = 0x544F1B; continue; }
                pc = 0x544EAD;
                continue;
            }
            0x544EAD => {
                fl_a = (((self.m.r8(edi.wrapping_add(0x10)) as u32)) & 0xFF); fl_b = ((0xB7) & 0xFF);
                if fl_a != fl_b { pc = 0x544F1B; continue; }
                pc = 0x544EB7;
                continue;
            }
            0x544EB7 => {
                fl_a = (((self.m.r8(edi.wrapping_add(0x14)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x544F1B; continue; }
                pc = 0x544EC0;
                continue;
            }
            0x544EC0 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                ecx = edi.wrapping_add(0x18);
                pc = 0x544EC5;
                continue;
            }
            0x544EC5 => {
                edx = (edx & !0xFF) | (((self.m.r8(ecx) as u32)) & 0xFF);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x544EED; continue; }
                pc = 0x544ECE;
                continue;
            }
            0x544ECE => {
                eax = (eax & !0xFF) | (((self.m.r8(ecx) as u32)) & 0xFF);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x544F1B; continue; }
                pc = 0x544ED7;
                continue;
            }
            0x544ED7 => {
                eax = (eax & !0xFF) | (((eax & 0xFF) & (edx & 0xFF)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esp.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x158), ((eax & 0xFF)) as u8);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = 0x8D;
                if fl_a < fl_b { pc = 0x544EC5; continue; }
                pc = 0x544EEB;
                continue;
            }
            0x544EEB => {
                pc = 0x544F1B;
                continue;
            }
            0x544EED => {
                fl_a = esi; fl_b = 4;
                esi = esi.wrapping_sub(4);
                if (fl_a.wrapping_sub(fl_b) as i32) < 0 { pc = 0x544F1B; continue; }
                pc = 0x544EF2;
                continue;
            }
            0x544EF2 => {
                eax = self.m.r32(esp.wrapping_add(0x158));
                let addo = 0xFFFFFC18;
                eax = eax.wrapping_add(0xFFFFFC18);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x62;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x544F1B; continue; }
                pc = 0x544F03;
                continue;
            }
            0x544F03 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x160);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi.wrapping_add(0xC);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(8), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x544F18);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x544F18); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5432E0, 0x544F18);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x544F1B;
                continue;
            }
            0x544F1B => {
                edi = self.m.r32(edi.wrapping_add(4));
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x544EA4; continue; }
                pc = 0x544F22;
                continue;
            }
            0x544F22 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x5E0;
                esp = esp.wrapping_add(0x5E0);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x544F2F => {
                eax = 0x20;
                ecx = 0x669B78;
                esi = edx;
                pc = 0x544F40;
                continue;
            }
            0x544F40 => {
                edi = self.m.r32(esi);
                fl_a = edi; fl_b = self.m.r32(ecx);
                if fl_a != fl_b { pc = 0x544F5C; continue; }
                pc = 0x544F46;
                continue;
            }
            0x544F46 => {
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                fl_a = eax; fl_b = 4;
                if fl_a >= fl_b { pc = 0x544F40; continue; }
                pc = 0x544F54;
                continue;
            }
            0x544F54 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x544FB9; continue; }
                pc = 0x544F5C;
                continue;
            }
            0x544F5C => {
                edi = (self.m.r8(esi) as u32);
                ebp = (self.m.r8(ecx) as u32);
                fl_a = edi; fl_b = ebp;
                edi = edi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x544FAB; continue; }
                pc = 0x544F66;
                continue;
            }
            0x544F66 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x544FB9; continue; }
                pc = 0x544F73;
                continue;
            }
            0x544F73 => {
                edi = (self.m.r8(esi) as u32);
                ebp = (self.m.r8(ecx) as u32);
                fl_a = edi; fl_b = ebp;
                edi = edi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x544FAB; continue; }
                pc = 0x544F7D;
                continue;
            }
            0x544F7D => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x544FB9; continue; }
                pc = 0x544F8A;
                continue;
            }
            0x544F8A => {
                edi = (self.m.r8(esi) as u32);
                ebp = (self.m.r8(ecx) as u32);
                fl_a = edi; fl_b = ebp;
                edi = edi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x544FAB; continue; }
                pc = 0x544F94;
                continue;
            }
            0x544F94 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x544FB9; continue; }
                pc = 0x544FA1;
                continue;
            }
            0x544FA1 => {
                edi = (self.m.r8(esi) as u32);
                eax = (self.m.r8(ecx) as u32);
                fl_a = edi; fl_b = eax;
                edi = edi.wrapping_sub(eax);
                if fl_a == fl_b { pc = 0x544FB9; continue; }
                pc = 0x544FAB;
                continue;
            }
            0x544FAB => {
                fl_a = edi & edi; fl_b = 0;
                eax = 1;
                if (fl_a as i32) > 0 { pc = 0x544FBB; continue; }
                pc = 0x544FB4;
                continue;
            }
            0x544FB4 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x544FBB;
                continue;
            }
            0x544FB9 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x544FBB;
                continue;
            }
            0x544FBB => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x544FE4; continue; }
                pc = 0x544FBF;
                continue;
            }
            0x544FBF => {
                ecx = self.m.r32(ebx);
                edx = self.m.r32(ecx.wrapping_add(0x24));
                self.m.w8(edx.wrapping_add(0xD944), (1) as u8);
                eax = self.m.r32(ebx);
                ecx = self.m.r32(eax.wrapping_add(0x24));
                self.m.w8(ecx.wrapping_add(0xD946), (1) as u8);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x5E0;
                esp = esp.wrapping_add(0x5E0);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x544FE4 => {
                eax = 0x20;
                ecx = 0x669B9C;
                pc = 0x544FF0;
                continue;
            }
            0x544FF0 => {
                esi = self.m.r32(edx);
                fl_a = esi; fl_b = self.m.r32(ecx);
                if fl_a != fl_b { pc = 0x54500C; continue; }
                pc = 0x544FF6;
                continue;
            }
            0x544FF6 => {
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = 4;
                if fl_a >= fl_b { pc = 0x544FF0; continue; }
                pc = 0x545004;
                continue;
            }
            0x545004 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x545069; continue; }
                pc = 0x54500C;
                continue;
            }
            0x54500C => {
                edi = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                if fl_a != fl_b { pc = 0x54505B; continue; }
                pc = 0x545016;
                continue;
            }
            0x545016 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x545069; continue; }
                pc = 0x545023;
                continue;
            }
            0x545023 => {
                edi = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                if fl_a != fl_b { pc = 0x54505B; continue; }
                pc = 0x54502D;
                continue;
            }
            0x54502D => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x545069; continue; }
                pc = 0x54503A;
                continue;
            }
            0x54503A => {
                edi = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                if fl_a != fl_b { pc = 0x54505B; continue; }
                pc = 0x545044;
                continue;
            }
            0x545044 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x545069; continue; }
                pc = 0x545051;
                continue;
            }
            0x545051 => {
                eax = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                if fl_a == fl_b { pc = 0x545069; continue; }
                pc = 0x54505B;
                continue;
            }
            0x54505B => {
                fl_a = esi & esi; fl_b = 0;
                eax = 1;
                if (fl_a as i32) > 0 { pc = 0x54506B; continue; }
                pc = 0x545064;
                continue;
            }
            0x545064 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x54506B;
                continue;
            }
            0x545069 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x54506B;
                continue;
            }
            0x54506B => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x544BC1; continue; }
                pc = 0x545073;
                continue;
            }
            0x545073 => {
                ebp = self.m.r32(esp.wrapping_add(0x5F8));
                pc = 0x54507A;
                continue;
            }
            0x54507A => {
                eax = 0x30;
                ecx = 0x669BC0;
                edx = ebp;
                pc = 0x545086;
                continue;
            }
            0x545086 => {
                esi = self.m.r32(edx);
                fl_a = esi; fl_b = self.m.r32(ecx);
                if fl_a != fl_b { pc = 0x5450A2; continue; }
                pc = 0x54508C;
                continue;
            }
            0x54508C => {
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = 4;
                if fl_a >= fl_b { pc = 0x545086; continue; }
                pc = 0x54509A;
                continue;
            }
            0x54509A => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5450FF; continue; }
                pc = 0x5450A2;
                continue;
            }
            0x5450A2 => {
                esi = (self.m.r8(edx) as u32);
                edi = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                if fl_a != fl_b { pc = 0x5450F1; continue; }
                pc = 0x5450AC;
                continue;
            }
            0x5450AC => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5450FF; continue; }
                pc = 0x5450B9;
                continue;
            }
            0x5450B9 => {
                esi = (self.m.r8(edx) as u32);
                edi = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                if fl_a != fl_b { pc = 0x5450F1; continue; }
                pc = 0x5450C3;
                continue;
            }
            0x5450C3 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5450FF; continue; }
                pc = 0x5450D0;
                continue;
            }
            0x5450D0 => {
                esi = (self.m.r8(edx) as u32);
                edi = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                if fl_a != fl_b { pc = 0x5450F1; continue; }
                pc = 0x5450DA;
                continue;
            }
            0x5450DA => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5450FF; continue; }
                pc = 0x5450E7;
                continue;
            }
            0x5450E7 => {
                esi = (self.m.r8(edx) as u32);
                edx = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x5450FF; continue; }
                pc = 0x5450F1;
                continue;
            }
            0x5450F1 => {
                fl_a = esi & esi; fl_b = 0;
                eax = 1;
                if (fl_a as i32) > 0 { pc = 0x545101; continue; }
                pc = 0x5450FA;
                continue;
            }
            0x5450FA => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x545101;
                continue;
            }
            0x5450FF => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x545101;
                continue;
            }
            0x545101 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x545124; continue; }
                pc = 0x545105;
                continue;
            }
            0x545105 => {
                eax = self.m.r32(esp.wrapping_add(0x5FC));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5451D9; continue; }
                pc = 0x545114;
                continue;
            }
            0x545114 => {
                self.m.w32(esp.wrapping_add(0x1E8), (0xFFFFB6DC));
                pc = 0x5451C5;
                continue;
            }
            0x545124 => {
                eax = 0x32;
                ecx = 0x669BF4;
                edx = ebp;
                pc = 0x545130;
                continue;
            }
            0x545130 => {
                esi = self.m.r32(edx);
                fl_a = esi; fl_b = self.m.r32(ecx);
                if fl_a != fl_b { pc = 0x54514C; continue; }
                pc = 0x545136;
                continue;
            }
            0x545136 => {
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = 4;
                if fl_a >= fl_b { pc = 0x545130; continue; }
                pc = 0x545144;
                continue;
            }
            0x545144 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5451A9; continue; }
                pc = 0x54514C;
                continue;
            }
            0x54514C => {
                edi = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                if fl_a != fl_b { pc = 0x54519B; continue; }
                pc = 0x545156;
                continue;
            }
            0x545156 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5451A9; continue; }
                pc = 0x545163;
                continue;
            }
            0x545163 => {
                edi = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                if fl_a != fl_b { pc = 0x54519B; continue; }
                pc = 0x54516D;
                continue;
            }
            0x54516D => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5451A9; continue; }
                pc = 0x54517A;
                continue;
            }
            0x54517A => {
                edi = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                if fl_a != fl_b { pc = 0x54519B; continue; }
                pc = 0x545184;
                continue;
            }
            0x545184 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5451A9; continue; }
                pc = 0x545191;
                continue;
            }
            0x545191 => {
                eax = (self.m.r8(ecx) as u32);
                esi = (self.m.r8(edx) as u32);
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                if fl_a == fl_b { pc = 0x5451A9; continue; }
                pc = 0x54519B;
                continue;
            }
            0x54519B => {
                fl_a = esi & esi; fl_b = 0;
                eax = 1;
                if (fl_a as i32) > 0 { pc = 0x5451AB; continue; }
                pc = 0x5451A4;
                continue;
            }
            0x5451A4 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5451AB;
                continue;
            }
            0x5451A9 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5451AB;
                continue;
            }
            0x5451AB => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5451D9; continue; }
                pc = 0x5451AF;
                continue;
            }
            0x5451AF => {
                eax = self.m.r32(esp.wrapping_add(0x5FC));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5451D9; continue; }
                pc = 0x5451BA;
                continue;
            }
            0x5451BA => {
                self.m.w32(esp.wrapping_add(0x1E8), (0x4924));
                pc = 0x5451C5;
                continue;
            }
            0x5451C5 => {
                ecx = esp.wrapping_add(0x1E8);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x54; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 4;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5451D9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x5451D9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5432E0, 0x5451D9);
                pc = 0x5451D9;
                continue;
            }
            0x5451D9 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x5E0;
                esp = esp.wrapping_add(0x5E0);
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
