//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x578030 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_578030(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x578030, 0);
        let mut pc = 0x578030u32;
        loop {
            match pc {
            0x578030 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                esi = eax;
                eax = edi.wrapping_add(0x6B);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                ebx = eax;
                eax = ecx.wrapping_add(0x6B);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                ebp = eax;
                eax = ecx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edi = eax;
                fl_c = (((esi as i32) >> (3 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (3 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                fl_c = (((ebp as i32) >> (3 - 1)) as u32) & 1;
                ebp = (((ebp as i32) >> (3 & 31)) as u32);
                fl_a = ebp; fl_b = 0;
                fl_c = (((edi as i32) >> (3 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (3 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                fl_c = (((ebx as i32) >> (3 - 1)) as u32) & 1;
                ebx = (((ebx as i32) >> (3 & 31)) as u32);
                fl_a = ebx; fl_b = 0;
                fl_a = edi; fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x10), (esi));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5780A3; continue; }
                pc = 0x578073;
                continue;
            }
            0x578073 => {
                fl_a = esi; fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x57809C; continue; }
                pc = 0x578077;
                continue;
            }
            0x578077 => {
                pc = 0x578080;
                continue;
            }
            0x578080 => {
                ecx = self.m.r32(0x7749D4);
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578091);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x578091); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578030, 0x578091);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x578080; continue; }
                pc = 0x578098;
                continue;
            }
            0x578098 => {
                esi = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x57809C;
                continue;
            }
            0x57809C => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = ebp;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x578073; continue; }
                pc = 0x5780A3;
                continue;
            }
            0x5780A3 => {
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
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5780b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5780b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5780B0, 0);
        let mut pc = 0x5780B0u32;
        loop {
            match pc {
            0x5780B0 => {
                fl_a = esp; fl_b = 0x18;
                esp = esp.wrapping_sub(0x18);
                ecx = 0x64;
                fl_a = ecx; fl_b = self.m.r32(0x7749B4);
                ecx = ecx.wrapping_sub(self.m.r32(0x7749B4));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(0x7749C4);
                ecx = ecx.wrapping_mul(ebx);
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (5 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (5 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ecx = edx;
                fl_c = (ecx >> (31 - 1)) & 1;
                ecx = (ecx >> (0x1F & 31));
                fl_a = ecx; fl_b = 0;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                eax = ecx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = 0xFFFFFFC4;
                ecx = ecx.wrapping_add(0xFFFFFFC4);
                fl_a = ecx; fl_b = addo;
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = ecx; fl_b = ebx;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0xC), (eax));
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5780F7; continue; }
                pc = 0x5780F0;
                continue;
            }
            0x5780F0 => {
                ecx = ebx.wrapping_sub(1);
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                pc = 0x5780F7;
                continue;
            }
            0x5780F7 => {
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x578102; continue; }
                pc = 0x5780FB;
                continue;
            }
            0x5780FB => {
                let addo = 0xFFFFFFFF;
                ebx = ebx.wrapping_add(0xFFFFFFFF);
                fl_a = ebx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                pc = 0x578102;
                continue;
            }
            0x578102 => {
                ecx = self.m.r32(0x7749C0);
                eax = 0xEA0EA0EB;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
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
                self.m.w32(esp.wrapping_add(0x18), (eax));
                self.m.w32(esp.wrapping_add(0x14), (0));
                pc = 0x578134;
                continue;
            }
            0x578130 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x578134;
                continue;
            }
            0x578134 => {
                let addo = eax;
                { let v = (self.m.r32(edi).wrapping_add(eax)); self.m.w32(edi, v); }
                fl_a = self.m.r32(edi); fl_b = addo;
                eax = self.m.r32(edi);
                edx = self.m.r32(0x7749C0);
                let addo = 0xFFFFFFEC;
                eax = eax.wrapping_add(0xFFFFFFEC);
                fl_a = eax; fl_b = addo;
                ecx = edx.wrapping_sub(0x50);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x578145)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                ebx = (ebx & !0xFF) | ((1) & 0xFF);
                eax = edx.wrapping_add(0x14);
                self.m.w32(edi, (eax));
                ecx = self.m.r32(0x7749CC);
                edx = self.m.r32(ecx.wrapping_add(8));
                ebp = self.m.r32(ecx.wrapping_add(0x10));
                let addo = 0x14;
                eax = eax.wrapping_add(0x14);
                fl_a = eax; fl_b = addo;
                ecx = eax;
                ecx = ecx & 7;
                fl_a = ecx; fl_b = 0;
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_shl((ecx & 0xFF) & 31)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                ecx = self.m.r32(esp.wrapping_add(0xC));
                let addo = 0x3C;
                ecx = ecx.wrapping_add(0x3C);
                fl_a = ecx; fl_b = addo;
                ecx = ecx.wrapping_mul(ebp);
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                eax = self.m.r32(esp.wrapping_add(0xC));
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                self.m.w32(esp.wrapping_add(8), (ecx));
                self.m.w32(esi, (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5781BC; continue; }
                pc = 0x578189;
                continue;
            }
            0x578189 => {
                pc = 0x578190;
                continue;
            }
            0x578190 => {
                edx = self.m.r32(esp.wrapping_add(8));
                fl_a = (((self.m.r8(edx) as u32) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5781A9; continue; }
                pc = 0x578198;
                continue;
            }
            0x578198 => {
                ecx = self.m.r32(esi);
                eax = self.m.r32(edi);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5781A1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_577fa0(&mut r) { self.gen_bt.push(0x5781A1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5780B0, 0x5781A1);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x578208; continue; }
                pc = 0x5781A5;
                continue;
            }
            0x5781A5 => {
                eax = self.m.r32(esp.wrapping_add(0xC));
                pc = 0x5781A9;
                continue;
            }
            0x5781A9 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                let addo = 1;
                { let v = (self.m.r32(esi).wrapping_add(1)); self.m.w32(esi, v); }
                fl_a = self.m.r32(esi); fl_b = addo;
                let addo = ebp;
                { let v = (self.m.r32(esp.wrapping_add(8)).wrapping_add(ebp)); self.m.w32(esp.wrapping_add(8), v); }
                fl_a = self.m.r32(esp.wrapping_add(8)); fl_b = addo;
                fl_a = self.m.r32(esi); fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x578190; continue; }
                pc = 0x5781B8;
                continue;
            }
            0x5781B8 => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x5781BC;
                continue;
            }
            0x5781BC => {
                fl_a = eax; fl_b = 0x14;
                self.m.w32(esp.wrapping_add(8), (ecx));
                self.m.w32(esi, (eax));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5781EA; continue; }
                pc = 0x5781C7;
                continue;
            }
            0x5781C7 => {
                fl_a = (((self.m.r8(ecx) as u32) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5781D8; continue; }
                pc = 0x5781CB;
                continue;
            }
            0x5781CB => {
                ecx = self.m.r32(esi);
                eax = self.m.r32(edi);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5781D4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_577fa0(&mut r) { self.gen_bt.push(0x5781D4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5780B0, 0x5781D4);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x578208; continue; }
                pc = 0x5781D8;
                continue;
            }
            0x5781D8 => {
                ecx = self.m.r32(esp.wrapping_add(8));
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(esi).wrapping_add(0xFFFFFFFF)); self.m.w32(esi, v); }
                fl_a = self.m.r32(esi); fl_b = addo;
                fl_a = ecx; fl_b = ebp;
                ecx = ecx.wrapping_sub(ebp);
                fl_a = self.m.r32(esi); fl_b = 0x14;
                self.m.w32(esp.wrapping_add(8), (ecx));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5781C7; continue; }
                pc = 0x5781EA;
                continue;
            }
            0x5781EA => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x1F4;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x578130; continue; }
                pc = 0x578200;
                continue;
            }
            0x578200 => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x578208 => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x578220 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_578220(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x578220, 0);
        let mut pc = 0x578220u32;
        loop {
            match pc {
            0x578220 => {
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                ecx = self.m.r32(0x7749E0);
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x10));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x18));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x80; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57823F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57823F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578220, 0x57823F);
                self.m.w32(esp.wrapping_add(0x18), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x14));
                self.m.w32(esp.wrapping_add(0x20), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x18));
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                self.m.w32(esp.wrapping_add(0x10), (0));
                if (fl_a as i32) <= 0 { pc = 0x5782F1; continue; }
                pc = 0x578261;
                continue;
            }
            0x578261 => {
                edi = self.m.r32(esp.wrapping_add(0x2C));
                pc = 0x578265;
                continue;
            }
            0x578265 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x20)); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5782DB; continue; }
                pc = 0x57826D;
                continue;
            }
            0x57826D => {
                esi = self.m.r32(esp.wrapping_add(0x28));
                pc = 0x578271;
                continue;
            }
            0x578271 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(ebp);
                edx = self.m.r32(edx.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578281);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x578281); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578220, 0x578281);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5782CB; continue; }
                pc = 0x578285;
                continue;
            }
            0x578285 => {
                ecx = self.m.r32(0x7749CC);
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578294);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x578294); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578220, 0x578294);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5782A9; continue; }
                pc = 0x578298;
                continue;
            }
            0x578298 => {
                ecx = self.m.r32(0x7749C8);
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5782A9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5782A9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578220, 0x5782A9);
                pc = 0x5782A9;
                continue;
            }
            0x5782A9 => {
                ecx = self.m.r32(0x7749CC);
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5782BA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5782BA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578220, 0x5782BA);
                ecx = self.m.r32(0x7749D0);
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5782CB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5782CB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578220, 0x5782CB);
                pc = 0x5782CB;
                continue;
            }
            0x5782CB => {
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x20));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x578271; continue; }
                pc = 0x5782D7;
                continue;
            }
            0x5782D7 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x5782DB;
                continue;
            }
            0x5782DB => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = ecx; fl_b = eax;
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x578265; continue; }
                pc = 0x5782F1;
                continue;
            }
            0x5782F1 => {
                ecx = self.m.r32(esp.wrapping_add(0x24));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x578362; continue; }
                pc = 0x5782F9;
                continue;
            }
            0x5782F9 => {
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x578362; continue; }
                pc = 0x5782FF;
                continue;
            }
            0x5782FF => {
                pc = 0x578300;
                continue;
            }
            0x578300 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x20)); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x57835B; continue; }
                pc = 0x578308;
                continue;
            }
            0x578308 => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x10));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578311);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x578311); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578220, 0x578311);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x57834A; continue; }
                pc = 0x578315;
                continue;
            }
            0x578315 => {
                ecx = self.m.r32(esp.wrapping_add(0x28));
                eax = self.m.r32(esp.wrapping_add(0x2C));
                edi = ebx.wrapping_add(ecx.wrapping_mul(1));
                ecx = self.m.r32(0x7749CC);
                edx = self.m.r32(ecx);
                esi = eax.wrapping_add(ebp.wrapping_mul(1));
                eax = self.m.r32(edx.wrapping_add(0x10));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578332);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x578332); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578220, 0x578332);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x57834A; continue; }
                pc = 0x578336;
                continue;
            }
            0x578336 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                ecx = self.m.r32(0x7749C8);
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57834A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57834A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578220, 0x57834A);
                pc = 0x57834A;
                continue;
            }
            0x57834A => {
                ecx = self.m.r32(esp.wrapping_add(0x24));
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x20));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x578308; continue; }
                pc = 0x578357;
                continue;
            }
            0x578357 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x57835B;
                continue;
            }
            0x57835B => {
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = ebp; fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x578300; continue; }
                pc = 0x578362;
                continue;
            }
            0x578362 => {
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
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x578370 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_578370(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x578370, 0);
        let mut pc = 0x578370u32;
        loop {
            match pc {
            0x578370 => {
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                ecx = 0x64;
                fl_a = ecx; fl_b = self.m.r32(0x7749B4);
                ecx = ecx.wrapping_sub(self.m.r32(0x7749B4));
                eax = 0x51EB851F;
                ecx = ecx.wrapping_mul(self.m.r32(0x7749C4));
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x14));
                fl_c = (((edx as i32) >> (5 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (5 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(0x7749C0);
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = 0xFFFFFF7E;
                esi = esi.wrapping_add(0xFFFFFF7E);
                fl_a = esi; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                ecx = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x82);
                self.m.w32(esp.wrapping_add(0x14), (esi));
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                if (fl_a as i32) <= 0 { pc = 0x578460; continue; }
                pc = 0x5783BE;
                continue;
            }
            0x5783BE => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x578460; continue; }
                pc = 0x5783C6;
                continue;
            }
            0x5783C6 => {
                self.m.w32(esp.wrapping_add(0x1C), (0));
                pc = 0x5783D8;
                continue;
            }
            0x5783D0 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                esi = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x5783D8;
                continue;
            }
            0x5783D8 => {
                eax = self.m.r32(0x7749BC);
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(0x7749BC, (eax));
                eax = (eax & 0xFFFF);
                edx = 0;
                fl_a = 0; fl_b = 0;
                { let n = ((edx as u64) << 32) | eax as u64; let d = esi as u64; if d == 0 { return Err(Gap::Insn(0x5783F2)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                let addo = 0x41;
                edx = edx.wrapping_add(0x41);
                fl_a = edx; fl_b = addo;
                self.m.w32(edi, (edx));
                eax = self.m.r32(0x7749BC);
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(0x7749BC, (eax));
                eax = (eax & 0xFFFF);
                edx = 0;
                fl_a = 0; fl_b = 0;
                { let n = ((edx as u64) << 32) | eax as u64; let d = ecx as u64; if d == 0 { return Err(Gap::Insn(0x578413)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                ecx = self.m.r32(esp.wrapping_add(0x24));
                esi = edx.wrapping_add(0x41);
                self.m.w32(ecx, (esi));
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x578420;
                continue;
            }
            0x578420 => {
                fl_a = edx; fl_b = self.m.r32(esp.wrapping_add(0x20));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x57846B; continue; }
                pc = 0x578426;
                continue;
            }
            0x578426 => {
                eax = self.m.r32(edi);
                fl_a = eax; fl_b = self.m.r32(ebx.wrapping_add(edx.wrapping_mul(8)));
                eax = eax.wrapping_sub(self.m.r32(ebx.wrapping_add(edx.wrapping_mul(8))));
                ecx = esi;
                fl_a = ecx; fl_b = self.m.r32(ebx.wrapping_add(edx.wrapping_mul(8)).wrapping_add(4));
                ecx = ecx.wrapping_sub(self.m.r32(ebx.wrapping_add(edx.wrapping_mul(8)).wrapping_add(4)));
                ebp = ecx;
                ebp = ebp.wrapping_mul(ecx);
                ecx = eax;
                ecx = ecx.wrapping_mul(eax);
                let addo = ecx;
                ebp = ebp.wrapping_add(ecx);
                fl_a = ebp; fl_b = addo;
                fl_a = ebp; fl_b = 0x4204;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57844A; continue; }
                pc = 0x578445;
                continue;
            }
            0x578445 => {
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                pc = 0x578420;
                continue;
            }
            0x57844A => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x8000;
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5783D0; continue; }
                pc = 0x578460;
                continue;
            }
            0x578460 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x57846B => {
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x18));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                eax = self.m.r32(ecx.wrapping_add(0x14));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(edi);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                eax = self.m.r32(esp.wrapping_add(0x2C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578492);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_578220(&mut r) { self.gen_bt.push(0x578492); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578370, 0x578492);
                ecx = self.m.r32(0x7749E8);
                ebp = self.m.r32(ecx.wrapping_add(0x18));
                ebx = self.m.r32(ecx.wrapping_add(0x14));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x38));
                eax = ebx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(ecx);
                ecx = self.m.r32(edi);
                fl_c = (((esi as i32) >> (1 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (1 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = edx; fl_b = esi;
                edx = edx.wrapping_sub(esi);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x18;
                edx = edx.wrapping_add(0x18);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                self.m.w32(esp.wrapping_add(0x3C), (esi));
                esi = self.m.r32(0x7749CC);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x44), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5784DD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6910(&mut r) { self.gen_bt.push(0x5784DD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578370, 0x5784DD);
                edx = self.m.r32(0x7749E8);
                eax = self.m.r32(esp.wrapping_add(0x24));
                ecx = self.m.r32(eax);
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                ecx = ecx.wrapping_sub(self.m.r32(esp.wrapping_add(0x1C)));
                esi = self.m.r32(0x7749C8);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(edi);
                fl_a = edx; fl_b = self.m.r32(esp.wrapping_add(0x34));
                edx = edx.wrapping_sub(self.m.r32(esp.wrapping_add(0x34)));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x18;
                ecx = ecx.wrapping_add(0x18);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57850E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6910(&mut r) { self.gen_bt.push(0x57850E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578370, 0x57850E);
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
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x578520 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_578520(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x578520, 0);
        let mut pc = 0x578520u32;
        loop {
            match pc {
            0x578520 => {
                fl_a = eax & eax; fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(8));
                if (fl_a as i32) <= 0 { pc = 0x57856C; continue; }
                pc = 0x578529;
                continue;
            }
            0x578529 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = eax.wrapping_sub(1);
                self.m.w32(esp.wrapping_add(0x14), (eax));
                pc = 0x578533;
                continue;
            }
            0x578533 => {
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x578562; continue; }
                pc = 0x578537;
                continue;
            }
            0x578537 => {
                eax = ebp.wrapping_add(8);
                edi = ebx;
                pc = 0x578540;
                continue;
            }
            0x578540 => {
                ecx = self.m.r32(eax);
                edx = self.m.r32(eax.wrapping_sub(8));
                fl_a = edx; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57855A; continue; }
                pc = 0x578549;
                continue;
            }
            0x578549 => {
                esi = self.m.r32(eax.wrapping_sub(4));
                self.m.w32(eax.wrapping_sub(8), (ecx));
                ecx = self.m.r32(eax.wrapping_add(4));
                self.m.w32(eax.wrapping_sub(4), (ecx));
                self.m.w32(eax, (edx));
                self.m.w32(eax.wrapping_add(4), (esi));
                pc = 0x57855A;
                continue;
            }
            0x57855A => {
                let addo = 8;
                eax = eax.wrapping_add(8);
                fl_a = eax; fl_b = addo;
                fl_a = edi; fl_b = 1;
                edi = edi.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x578540; continue; }
                pc = 0x578562;
                continue;
            }
            0x578562 => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x14)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x14), v); }
                if fl_a != fl_b { pc = 0x578533; continue; }
                pc = 0x578569;
                continue;
            }
            0x578569 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x57856C;
                continue;
            }
            0x57856C => {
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

    /// WA 0x578570 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_578570(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x578570, 0);
        let mut pc = 0x578570u32;
        loop {
            match pc {
            0x578570 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60A5F0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x20));
                eax = self.m.r32(ebx);
                self.m.w32(ebx, (0));
                ecx = self.m.r32(0x7749BC);
                ecx = ecx.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                ecx = ecx.wrapping_add(0x3C6EF35F);
                fl_a = ecx; fl_b = addo;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x28));
                self.m.w32(0x7749BC, (ecx));
                edx = (self.m.r16(0x7749BE) as u32);
                self.m.w32(esp.wrapping_add(0x10), (eax));
                eax = self.m.r32(esp.wrapping_add(0x34));
                fl_a = self.m.r32(ebx); fl_b = eax;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x30), (edx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5787AB; continue; }
                pc = 0x5785CF;
                continue;
            }
            0x5785CF => {
                pc = 0x5785D0;
                continue;
            }
            0x5785D0 => {
                esi = esp.wrapping_add(0x14);
                edi = esp.wrapping_add(0x30);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5785DD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5780b0(&mut r) { self.gen_bt.push(0x5785DD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578570, 0x5785DD);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x57863A; continue; }
                pc = 0x5785E1;
                continue;
            }
            0x5785E1 => {
                esi = self.m.r32(esp.wrapping_add(0x14));
                edi = self.m.r32(esp.wrapping_add(0x30));
                ecx = esi.wrapping_sub(0x1E);
                eax = edi.wrapping_sub(0x1E);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5785F4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_578030(&mut r) { self.gen_bt.push(0x5785F4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578570, 0x5785F4);
                ecx = self.m.r32(ebx);
                eax = self.m.r32(esp.wrapping_add(0x34));
                eax = self.m.r32(eax);
                let addo = 0x14;
                edi = edi.wrapping_add(0x14);
                fl_a = edi; fl_b = addo;
                self.m.w32(ebp.wrapping_add(ecx.wrapping_mul(8)), (edi));
                edx = self.m.r32(ebx);
                edi = self.m.r32(ebp.wrapping_add(edx.wrapping_mul(8)));
                ecx = ebp.wrapping_add(edx.wrapping_mul(8));
                edx = self.m.r32(esp.wrapping_add(0x38));
                let addo = 0x14;
                esi = esi.wrapping_add(0x14);
                fl_a = esi; fl_b = addo;
                self.m.w32(ecx.wrapping_add(4), (esi));
                ecx = self.m.r32(ebx);
                esi = self.m.r32(ebp.wrapping_add(ecx.wrapping_mul(8)).wrapping_add(4));
                self.m.w32(edx.wrapping_add(eax.wrapping_mul(8)), (edi));
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w32(edx.wrapping_add(eax.wrapping_mul(8)).wrapping_add(4), (esi));
                edx = self.m.r32(esp.wrapping_add(0x3C));
                self.m.w32(ebx, (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x34));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(ebx); fl_b = edx;
                self.m.w32(ecx, (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5785D0; continue; }
                pc = 0x57863A;
                continue;
            }
            0x57863A => {
                eax = self.m.r32(ebx);
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x3C));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5787AB; continue; }
                pc = 0x578646;
                continue;
            }
            0x578646 => {
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x18));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5787AB; continue; }
                pc = 0x578650;
                continue;
            }
            0x578650 => {
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578657);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x578657); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578570, 0x578657);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                esi = eax;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578667);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x578667); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578570, 0x578667);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x3C), (esi));
                fl_a = esi; fl_b = edi;
                self.m.w32(esp.wrapping_add(0x24), (edi));
                if fl_a == fl_b { pc = 0x57868F; continue; }
                pc = 0x578676;
                continue;
            }
            0x578676 => {
                ecx = edi.wrapping_add(1);
                { let v = 0x6F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx.wrapping_add(0x6E);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578683);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x578683); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578570, 0x578683);
                self.m.w32(esi, (0x664118));
                self.m.w32(esp.wrapping_add(0x2C), (esi));
                pc = 0x578693;
                continue;
            }
            0x57868F => {
                self.m.w32(esp.wrapping_add(0x2C), (edi));
                pc = 0x578693;
                continue;
            }
            0x578693 => {
                esi = self.m.r32(esp.wrapping_add(0x2C));
                { let v = 0x32; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x37; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x37; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 1;
                self.m.w32(esp.wrapping_add(0x30), (0xFFFFFFFF));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5786AF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f65f0(&mut r) { self.gen_bt.push(0x5786AF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578570, 0x5786AF);
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5786B6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5786B6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578570, 0x5786B6);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5786C5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5786C5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578570, 0x5786C5);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x3C), (esi));
                fl_a = esi & esi; fl_b = 0;
                ecx = edi;
                self.m.w32(esp.wrapping_add(0x24), (ecx));
                if fl_a == 0 { pc = 0x5786EC; continue; }
                pc = 0x5786D6;
                continue;
            }
            0x5786D6 => {
                { let v = 0x6F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx.wrapping_add(0x6E);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5786E0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x5786E0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578570, 0x5786E0);
                self.m.w32(esi, (0x664118));
                self.m.w32(esp.wrapping_add(0x3C), (esi));
                pc = 0x5786F4;
                continue;
            }
            0x5786EC => {
                self.m.w32(esp.wrapping_add(0x3C), (0));
                pc = 0x5786F4;
                continue;
            }
            0x5786F4 => {
                { let v = 0x37; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x37; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x2C), (0xFFFFFFFF));
                esi = self.m.r32(esp.wrapping_add(0x44));
                { let v = 0x37; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578710);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f65f0(&mut r) { self.gen_bt.push(0x578710); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578570, 0x578710);
                { let v = 0x32; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x37; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x37; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57871D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f65f0(&mut r) { self.gen_bt.push(0x57871D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578570, 0x57871D);
                eax = self.m.r32(esp.wrapping_add(0x18));
                fl_a = self.m.r32(ebx); fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x578789; continue; }
                pc = 0x578725;
                continue;
            }
            0x578725 => {
                pc = 0x578730;
                continue;
            }
            0x578730 => {
                ecx = self.m.r32(esp.wrapping_add(0x3C));
                edx = self.m.r32(esp.wrapping_add(0x2C));
                esi = self.m.r32(esp.wrapping_add(0x38));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x38));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ecx);
                eax = esp.wrapping_add(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esp.wrapping_add(0x44);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578754);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_578370(&mut r) { self.gen_bt.push(0x578754); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578570, 0x578754);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x578789; continue; }
                pc = 0x578758;
                continue;
            }
            0x578758 => {
                eax = self.m.r32(ebx);
                ecx = self.m.r32(esp.wrapping_add(0x30));
                edx = self.m.r32(esp.wrapping_add(0x34));
                self.m.w32(ebp.wrapping_add(eax.wrapping_mul(8)), (ecx));
                eax = self.m.r32(edx);
                edi = self.m.r32(ebx);
                self.m.w32(esi.wrapping_add(eax.wrapping_mul(8)), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(ebp.wrapping_add(edi.wrapping_mul(8)).wrapping_add(4), (ecx));
                let addo = 1;
                { let v = (self.m.r32(ebx).wrapping_add(1)); self.m.w32(ebx, v); }
                fl_a = self.m.r32(ebx); fl_b = addo;
                self.m.w32(esi.wrapping_add(eax.wrapping_mul(8)).wrapping_add(4), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x18));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(ebx); fl_b = ecx;
                self.m.w32(edx, (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x578730; continue; }
                pc = 0x578789;
                continue;
            }
            0x578789 => {
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x57879A; continue; }
                pc = 0x578791;
                continue;
            }
            0x578791 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57879A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57879A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578570, 0x57879A);
                pc = 0x57879A;
                continue;
            }
            0x57879A => {
                ecx = self.m.r32(esp.wrapping_add(0x3C));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5787AB; continue; }
                pc = 0x5787A2;
                continue;
            }
            0x5787A2 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5787AB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5787AB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578570, 0x5787AB);
                pc = 0x5787AB;
                continue;
            }
            0x5787AB => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5787c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5787c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5787C0, 0);
        let mut pc = 0x5787C0u32;
        loop {
            match pc {
            0x5787C0 => {
                eax = self.m.r32(esp.wrapping_add(8));
                ecx = self.m.r32(esp.wrapping_add(4));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(edi.wrapping_add(0x14));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(edi.wrapping_add(0x18));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(0x7749C8);
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5787E9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6910(&mut r) { self.gen_bt.push(0x5787E9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5787C0, 0x5787E9);
                edx = self.m.r32(esp.wrapping_add(0x14));
                eax = self.m.r32(esp.wrapping_add(0x10));
                esi = self.m.r32(0x7749CC);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578809);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6910(&mut r) { self.gen_bt.push(0x578809); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5787C0, 0x578809);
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

    /// WA 0x578810 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_578810(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x578810, 0);
        let mut pc = 0x578810u32;
        loop {
            match pc {
            0x578810 => {
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x1C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = ebx;
                ebx = ebx.wrapping_add(ebx);
                fl_a = ebx; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(0x7749E4);
                let addo = ebx;
                ebx = ebx.wrapping_add(ebx);
                fl_a = ebx; fl_b = addo;
                let addo = ebx;
                ebx = ebx.wrapping_add(ebx);
                fl_a = ebx; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_mul(8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578839);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5787c0(&mut r) { self.gen_bt.push(0x578839); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578810, 0x578839);
                eax = self.m.r32(esp.wrapping_add(0x2C));
                ecx = 1;
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5788BD; continue; }
                pc = 0x578846;
                continue;
            }
            0x578846 => {
                self.m.w32(esp.wrapping_add(0x10), (eax));
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = ebp.wrapping_mul(8).wrapping_add(0x40);
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                pc = 0x578860;
                continue;
            }
            0x578860 => {
                eax = self.m.r32(0x7749E8);
                ecx = self.m.r32(eax.wrapping_add(0x18));
                ebp = self.m.r32(eax.wrapping_add(0x14));
                esi = self.m.r32(0x7749C8);
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x38), (eax));
                self.m.w32(esp.wrapping_add(0x3C), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57888B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6910(&mut r) { self.gen_bt.push(0x57888B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578810, 0x57888B);
                ecx = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(esp.wrapping_add(0x18));
                esi = self.m.r32(0x7749CC);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5788AB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6910(&mut r) { self.gen_bt.push(0x5788AB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578810, 0x5788AB);
                let addo = 0x40;
                edi = edi.wrapping_add(0x40);
                fl_a = edi; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x10), v); }
                if fl_a != fl_b { pc = 0x578860; continue; }
                pc = 0x5788B5;
                continue;
            }
            0x5788B5 => {
                ebp = self.m.r32(esp.wrapping_add(0x24));
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x5788BD;
                continue;
            }
            0x5788BD => {
                eax = self.m.r32(0x7749EC);
                edx = self.m.r32(eax.wrapping_add(0x18));
                esi = self.m.r32(0x7749C8);
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebp.wrapping_add(ecx.wrapping_mul(8));
                ecx = self.m.r32(eax.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = edi;
                edi = edi.wrapping_add(edi);
                fl_a = edi; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = edi;
                edi = edi.wrapping_add(edi);
                fl_a = edi; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = edi;
                edi = edi.wrapping_add(edi);
                fl_a = edi; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x48), (eax));
                self.m.w32(esp.wrapping_add(0x3C), (ecx));
                self.m.w32(esp.wrapping_add(0x40), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5788F6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6910(&mut r) { self.gen_bt.push(0x5788F6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578810, 0x5788F6);
                eax = self.m.r32(esp.wrapping_add(0x24));
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                edx = self.m.r32(esp.wrapping_add(0x18));
                esi = self.m.r32(0x7749CC);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57891A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6910(&mut r) { self.gen_bt.push(0x57891A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578810, 0x57891A);
                edi = self.m.r32(esp.wrapping_add(0x2C));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x24), (ebx));
                edi = edi.wrapping_mul(8).wrapping_add(0x10);
                pc = 0x57892B;
                continue;
            }
            0x57892B => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x57895F; continue; }
                pc = 0x578931;
                continue;
            }
            0x578931 => {
                eax = self.m.r32(esp.wrapping_add(0x28));
                let addo = eax;
                ebx = ebx.wrapping_add(eax);
                fl_a = ebx; fl_b = addo;
                pc = 0x578940;
                continue;
            }
            0x578940 => {
                ecx = self.m.r32(0x7749D4);
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x14));
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(ebp.wrapping_mul(1));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578954);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x578954); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578810, 0x578954);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x578940; continue; }
                pc = 0x57895B;
                continue;
            }
            0x57895B => {
                ebx = self.m.r32(esp.wrapping_add(0x24));
                pc = 0x57895F;
                continue;
            }
            0x57895F => {
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = 6;
                self.m.w32(esp.wrapping_add(0x24), (ebx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57892B; continue; }
                pc = 0x57896B;
                continue;
            }
            0x57896B => {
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

    /// WA 0x578980 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_578980(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x578980, 0);
        let mut pc = 0x578980u32;
        loop {
            match pc {
            0x578980 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x10));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x578990;
                continue;
            }
            0x578990 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                esi = 0xFFFFFFFD;
                edi = ebx.wrapping_add(eax.wrapping_mul(1));
                pc = 0x5789A0;
                continue;
            }
            0x5789A0 => {
                ecx = self.m.r32(0x7749D4);
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x10));
                eax = esi.wrapping_add(ebp.wrapping_mul(1));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5789B2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5789B2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578980, 0x5789B2);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5789D2; continue; }
                pc = 0x5789B6;
                continue;
            }
            0x5789B6 => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = 3;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5789A0; continue; }
                pc = 0x5789BE;
                continue;
            }
            0x5789BE => {
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = 8;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x578990; continue; }
                pc = 0x5789C6;
                continue;
            }
            0x5789C6 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5789D2 => {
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
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5789e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5789e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5789E0, 0);
        let mut pc = 0x5789E0u32;
        loop {
            match pc {
            0x5789E0 => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                let addo = 8;
                { let v = (self.m.r32(esp.wrapping_add(4)).wrapping_add(8)); self.m.w32(esp.wrapping_add(4), v); }
                fl_a = self.m.r32(esp.wrapping_add(4)); fl_b = addo;
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x24), (ecx));
                if (fl_a as i32) <= 0 { pc = 0x578A5E; continue; }
                pc = 0x578A00;
                continue;
            }
            0x578A00 => {
                eax = ecx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                ebp = ecx;
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                pc = 0x578A11;
                continue;
            }
            0x578A11 => {
                fl_a = edi; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x578A17; continue; }
                pc = 0x578A15;
                continue;
            }
            0x578A15 => {
                ebp = edi;
                pc = 0x578A17;
                continue;
            }
            0x578A17 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebp & ebp; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x578A4C; continue; }
                pc = 0x578A1D;
                continue;
            }
            0x578A1D => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                ebx = edi.wrapping_add(eax.wrapping_mul(1));
                pc = 0x578A24;
                continue;
            }
            0x578A24 => {
                eax = self.m.r32(esp.wrapping_add(0x20));
                ecx = self.m.r32(0x7749D4);
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x10));
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578A39);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x578A39); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5789E0, 0x578A39);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x578A6D; continue; }
                pc = 0x578A3D;
                continue;
            }
            0x578A3D => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = ebp;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x578A24; continue; }
                pc = 0x578A44;
                continue;
            }
            0x578A44 => {
                ecx = self.m.r32(esp.wrapping_add(0x24));
                eax = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x578A4C;
                continue;
            }
            0x578A4C => {
                ebp = self.m.r32(esp.wrapping_add(0x10));
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = ebp; fl_b = 1;
                ebp = ebp.wrapping_sub(1);
                fl_a = edi; fl_b = ecx;
                self.m.w32(esp.wrapping_add(0x10), (ebp));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x578A11; continue; }
                pc = 0x578A5E;
                continue;
            }
            0x578A5E => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x578A6D => {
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

    /// WA 0x578a80 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_578a80(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x578A80, 0);
        let mut pc = 0x578A80u32;
        loop {
            match pc {
            0x578A80 => {
                ecx = self.m.r32(0x7749D4);
                edx = self.m.r32(ecx);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx.wrapping_add(3);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578A98);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x578A98); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578A80, 0x578A98);
                fl_a = eax; fl_b = 2;
                if fl_a != fl_b { pc = 0x578B6E; continue; }
                pc = 0x578AA1;
                continue;
            }
            0x578AA1 => {
                ecx = self.m.r32(0x7749D4);
                edx = self.m.r32(ecx);
                eax = ebx.wrapping_add(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578AB3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x578AB3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578A80, 0x578AB3);
                fl_a = eax; fl_b = 2;
                if fl_a != fl_b { pc = 0x578B6E; continue; }
                pc = 0x578ABC;
                continue;
            }
            0x578ABC => {
                ecx = self.m.r32(0x7749D4);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x10));
                ebp = ebx.wrapping_add(5);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578ACE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x578ACE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578A80, 0x578ACE);
                fl_a = eax; fl_b = 2;
                if fl_a != fl_b { pc = 0x578B6E; continue; }
                pc = 0x578AD7;
                continue;
            }
            0x578AD7 => {
                eax = self.m.r32(0x7749C0);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = edi; fl_b = eax;
                self.m.w32(esi, (0));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x578B6E; continue; }
                pc = 0x578AEF;
                continue;
            }
            0x578AEF => {
                pc = 0x578AF0;
                continue;
            }
            0x578AF0 => {
                let addo = 1;
                { let v = (self.m.r32(esi).wrapping_add(1)); self.m.w32(esi, v); }
                fl_a = self.m.r32(esi); fl_b = addo;
                eax = self.m.r32(esi);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi.wrapping_add(eax.wrapping_mul(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578AFF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_578980(&mut r) { self.gen_bt.push(0x578AFF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578A80, 0x578AFF);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x578B6E; continue; }
                pc = 0x578B03;
                continue;
            }
            0x578B03 => {
                ecx = self.m.r32(0x7749D4);
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x10));
                eax = ebx.wrapping_add(3);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi);
                eax = edi.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0xF);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578B1B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x578B1B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578A80, 0x578B1B);
                fl_a = eax; fl_b = 2;
                if fl_a != fl_b { pc = 0x578B57; continue; }
                pc = 0x578B20;
                continue;
            }
            0x578B20 => {
                ecx = self.m.r32(0x7749D4);
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x10));
                eax = ebx.wrapping_add(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi);
                eax = edi.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0xF);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578B38);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x578B38); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578A80, 0x578B38);
                fl_a = eax; fl_b = 2;
                if fl_a != fl_b { pc = 0x578B57; continue; }
                pc = 0x578B3D;
                continue;
            }
            0x578B3D => {
                ecx = self.m.r32(0x7749D4);
                edx = self.m.r32(esi);
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x10));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi.wrapping_add(edx.wrapping_mul(8)).wrapping_add(0xF);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578B52);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x578B52); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578A80, 0x578B52);
                fl_a = eax; fl_b = 2;
                if fl_a == fl_b { pc = 0x578B75; continue; }
                pc = 0x578B57;
                continue;
            }
            0x578B57 => {
                eax = self.m.r32(0x7749C0);
                ecx = self.m.r32(esi);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                ecx = edi.wrapping_add(ecx.wrapping_mul(8));
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = ecx; fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x578AF0; continue; }
                pc = 0x578B6E;
                continue;
            }
            0x578B6E => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x578B75 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi); fl_b = 4;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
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

    /// WA 0x578b90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_578b90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x578B90, 0);
        let mut pc = 0x578B90u32;
        loop {
            match pc {
            0x578B90 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0xC));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x14));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x578BD7; continue; }
                pc = 0x578BA3;
                continue;
            }
            0x578BA3 => {
                eax = self.m.r32(0x7749C0);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = edi; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x578BD7; continue; }
                pc = 0x578BB5;
                continue;
            }
            0x578BB5 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esp.wrapping_add(0x20);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578BBF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_578a80(&mut r) { self.gen_bt.push(0x578BBF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578B90, 0x578BBF);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x578BD3; continue; }
                pc = 0x578BC3;
                continue;
            }
            0x578BC3 => {
                esi = self.m.r32(esp.wrapping_add(0x1C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578BCF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5789e0(&mut r) { self.gen_bt.push(0x578BCF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578B90, 0x578BCF);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x578BE1; continue; }
                pc = 0x578BD3;
                continue;
            }
            0x578BD3 => {
                let addo = ebp;
                edi = edi.wrapping_add(ebp);
                fl_a = edi; fl_b = addo;
                if (fl_a as i32) >= 0 { pc = 0x578BA3; continue; }
                pc = 0x578BD7;
                continue;
            }
            0x578BD7 => {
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
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x578BE1 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578BE9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_578810(&mut r) { self.gen_bt.push(0x578BE9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578B90, 0x578BE9);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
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

    /// WA 0x578c00 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_578c00(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x578C00, 0);
        let mut pc = 0x578C00u32;
        loop {
            match pc {
            0x578C00 => {
                eax = self.m.r32(0x7749C4);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0xC));
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(0x7749C0);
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
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578C2F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_577a00(&mut r) { self.gen_bt.push(0x578C2F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578C00, 0x578C2F);
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x578CCA; continue; }
                pc = 0x578C37;
                continue;
            }
            0x578C37 => {
                fl_a = ebp; fl_b = 1;
                ebp = ebp.wrapping_sub(1);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x578C3C;
                continue;
            }
            0x578C3C => {
                ecx = self.m.r32(0x7749BC);
                eax = self.m.r32(0x7749C0);
                ecx = ecx.wrapping_mul(0x19660D);
                let addo = 0xFFFFFF40;
                eax = eax.wrapping_add(0xFFFFFF40);
                fl_a = eax; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                esi = eax;
                let addo = 0x3C6EF35F;
                ecx = ecx.wrapping_add(0x3C6EF35F);
                fl_a = ecx; fl_b = addo;
                eax = (ecx & 0xFFFF);
                ecx = ecx.wrapping_mul(0x19660D);
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_c = (((esi as i32) >> (3 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (3 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                { let n = ((edx as u64) << 32) | eax as u64; let d = esi as u64; if d == 0 { return Err(Gap::Insn(0x578C6E)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                eax = self.m.r32(0x7749C4);
                let addo = 0xFFFFFFC0;
                eax = eax.wrapping_add(0xFFFFFFC0);
                fl_a = eax; fl_b = addo;
                let addo = 0x3C6EF35F;
                ecx = ecx.wrapping_add(0x3C6EF35F);
                fl_a = ecx; fl_b = addo;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(0x7749BC, (ecx));
                esi = edx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edi = eax;
                eax = (ecx & 0xFFFF);
                fl_c = (((edi as i32) >> (3 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (3 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                edx = 0;
                fl_a = 0; fl_b = 0;
                { let n = ((edx as u64) << 32) | eax as u64; let d = edi as u64; if d == 0 { return Err(Gap::Insn(0x578C98)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                eax = esi;
                edi = edx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578CA4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_578b90(&mut r) { self.gen_bt.push(0x578CA4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578C00, 0x578CA4);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x578CC2; continue; }
                pc = 0x578CA8;
                continue;
            }
            0x578CA8 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578CB2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_578b90(&mut r) { self.gen_bt.push(0x578CB2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578C00, 0x578CB2);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x578CC2; continue; }
                pc = 0x578CB6;
                continue;
            }
            0x578CB6 => {
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = 0x10;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x578C3C; continue; }
                pc = 0x578CC2;
                continue;
            }
            0x578CC2 => {
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a != 0 { pc = 0x578C37; continue; }
                pc = 0x578CCA;
                continue;
            }
            0x578CCA => {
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

    /// WA 0x578ce0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_578ce0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x578CE0, 0);
        let mut pc = 0x578CE0u32;
        loop {
            match pc {
            0x578CE0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x61185C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x628;
                esp = esp.wrapping_sub(0x628);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = 0;
                fl_a = 0; fl_b = 0;
                { let v = 0x1BC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x1C), (ebp));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578D0F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x578D0F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578CE0, 0x578D0F);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x19C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578D20);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x578D20); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578CE0, 0x578D20);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = esi; fl_b = ebp;
                if fl_a == fl_b { pc = 0x578D41; continue; }
                pc = 0x578D27;
                continue;
            }
            0x578D27 => {
                edi = esi;
                self.m.w32(esi.wrapping_add(0x194), (ebp));
                self.m.w32(esi, (0x66B280));
                self.m.w32(esi.wrapping_add(0x198), (ebp));
                self.m.w32(esp.wrapping_add(0x10), (edi));
                pc = 0x578D47;
                continue;
            }
            0x578D41 => {
                self.m.w32(esp.wrapping_add(0x10), (ebp));
                edi = ebp;
                pc = 0x578D47;
                continue;
            }
            0x578D47 => {
                eax = self.m.r32(esp.wrapping_add(0x650));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x138);
                { let v = 0x66B130; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578D61);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x578D61); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578CE0, 0x578D61);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                edx = esp.wrapping_add(0x134);
                { let v = 0x64EE58; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578D76);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3271(&mut r) { self.gen_bt.push(0x578D76); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578CE0, 0x578D76);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = ebp;
                self.m.w32(edi.wrapping_add(0x198), (eax));
                if fl_a == fl_b { pc = 0x578D8E; continue; }
                pc = 0x578D83;
                continue;
            }
            0x578D83 => {
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578D8A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5663e0(&mut r) { self.gen_bt.push(0x578D8A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578CE0, 0x578D8A);
                fl_a = eax; fl_b = ebp;
                if fl_a != fl_b { pc = 0x578DA5; continue; }
                pc = 0x578D8E;
                continue;
            }
            0x578D8E => {
                { let v = 0x681EEC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x1C), (0x66B140));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578DA5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8c87(&mut r) { self.gen_bt.push(0x578DA5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578CE0, 0x578DA5);
                pc = 0x578DA5;
                continue;
            }
            0x578DA5 => {
                esi = self.m.r32(esp.wrapping_add(0x64C));
                fl_a = esi; fl_b = 4;
                ebx = self.m.r32(esp.wrapping_add(0x68C));
                if fl_a == fl_b { pc = 0x578DCE; continue; }
                pc = 0x578DB8;
                continue;
            }
            0x578DB8 => {
                fl_a = esi; fl_b = 5;
                if fl_a == fl_b { pc = 0x578DCE; continue; }
                pc = 0x578DBD;
                continue;
            }
            0x578DBD => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x6557F8;
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578DCA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6300(&mut r) { self.gen_bt.push(0x578DCA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578CE0, 0x578DCA);
                self.m.w32(esp.wrapping_add(0x18), (eax));
                pc = 0x578DCE;
                continue;
            }
            0x578DCE => {
                ecx = self.m.r32(esp.wrapping_add(0x668));
                fl_a = self.m.r32(ecx); fl_b = ebp;
                if fl_a != fl_b { pc = 0x578EBE; continue; }
                pc = 0x578DDD;
                continue;
            }
            0x578DDD => {
                fl_a = (((self.m.r16(ebx.wrapping_add(0x606)) as u32)) & 0xFFFF); fl_b = ((0x41) & 0xFFFF);
                if (fl_a as u16 as i16) <= (fl_b as u16 as i16) { pc = 0x578EBE; continue; }
                pc = 0x578DEB;
                continue;
            }
            0x578DEB => {
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578DF2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x578DF2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578CE0, 0x578DF2);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578E01);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x578E01); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578CE0, 0x578E01);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x640), (0));
                if fl_a == 0 { pc = 0x578E37; continue; }
                pc = 0x578E17;
                continue;
            }
            0x578E17 => {
                { let v = 0x100; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 8;
                edi = 0x100;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578E2B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x578E2B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578CE0, 0x578E2B);
                edi = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(esi, (0x664144));
                pc = 0x578E39;
                continue;
            }
            0x578E37 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x578E39;
                continue;
            }
            0x578E39 => {
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x644), (0xFFFFFFFF));
                self.m.w32(esp.wrapping_add(0x24), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578E4F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x578E4F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578CE0, 0x578E4F);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578E5E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x578E5E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578CE0, 0x578E5E);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x640), (1));
                if fl_a == 0 { pc = 0x578E94; continue; }
                pc = 0x578E74;
                continue;
            }
            0x578E74 => {
                ecx = 8;
                { let v = 0x88; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx.wrapping_add(8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578E86);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x578E86); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578CE0, 0x578E86);
                edi = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(esi, (0x664144));
                ecx = esi;
                pc = 0x578E96;
                continue;
            }
            0x578E94 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x578E96;
                continue;
            }
            0x578E96 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x644), (0xFFFFFFFF));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x80; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x28), (ecx));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578EB5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x578EB5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578CE0, 0x578EB5);
                esi = self.m.r32(esp.wrapping_add(0x64C));
                pc = 0x578EE0;
                continue;
            }
            0x578EBE => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x654D34;
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578ECB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6300(&mut r) { self.gen_bt.push(0x578ECB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578CE0, 0x578ECB);
                self.m.w32(esp.wrapping_add(0x20), (eax));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x66B158;
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578EDC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6300(&mut r) { self.gen_bt.push(0x578EDC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578CE0, 0x578EDC);
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                pc = 0x578EE0;
                continue;
            }
            0x578EE0 => {
                ecx = self.m.r32(esp.wrapping_add(0x668));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx); fl_b = eax;
                if fl_a != fl_b { pc = 0x578EF7; continue; }
                pc = 0x578EED;
                continue;
            }
            0x578EED => {
                self.m.w32(esp.wrapping_add(0x24), (eax));
                self.m.w32(esp.wrapping_add(0x28), (eax));
                pc = 0x578F26;
                continue;
            }
            0x578EF7 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x66B164;
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578F04);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6300(&mut r) { self.gen_bt.push(0x578F04); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578CE0, 0x578F04);
                self.m.w32(esp.wrapping_add(0x24), (eax));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x66B174;
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578F15);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6300(&mut r) { self.gen_bt.push(0x578F15); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578CE0, 0x578F15);
                self.m.w32(esp.wrapping_add(0x28), (eax));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x66B180;
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578F26);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6300(&mut r) { self.gen_bt.push(0x578F26); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578CE0, 0x578F26);
                pc = 0x578F26;
                continue;
            }
            0x578F26 => {
                fl_a = esi; fl_b = 4;
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                if fl_a == fl_b { pc = 0x579056; continue; }
                pc = 0x578F33;
                continue;
            }
            0x578F33 => {
                fl_a = esi; fl_b = 5;
                if fl_a == fl_b { pc = 0x579056; continue; }
                pc = 0x578F3C;
                continue;
            }
            0x578F3C => {
                { let v = 0x66B190; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578F48);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5666d0(&mut r) { self.gen_bt.push(0x578F48); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578CE0, 0x578F48);
                edi = eax;
                ebx = 0;
                fl_a = 0; fl_b = 0;
                esi = esp.wrapping_add(0x234);
                pc = 0x578F53;
                continue;
            }
            0x578F53 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578F5B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5927a0(&mut r) { self.gen_bt.push(0x578F5B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578CE0, 0x578F5B);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x578F75; continue; }
                pc = 0x578F5F;
                continue;
            }
            0x578F5F => {
                fl_a = (((self.m.r8(esi) as u32)) & 0xFF); fl_b = ((0x21) & 0xFF);
                if fl_a != fl_b { pc = 0x578F6A; continue; }
                pc = 0x578F64;
                continue;
            }
            0x578F64 => {
                fl_a = (((self.m.r8(esi.wrapping_add(1)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x578F75; continue; }
                pc = 0x578F6A;
                continue;
            }
            0x578F6A => {
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                let addo = 0x20;
                esi = esi.wrapping_add(0x20);
                fl_a = esi; fl_b = addo;
                fl_a = ebx; fl_b = 0x20;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x578F53; continue; }
                pc = 0x578F75;
                continue;
            }
            0x578F75 => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x578F83; continue; }
                pc = 0x578F79;
                continue;
            }
            0x578F79 => {
                edx = self.m.r32(edi);
                eax = self.m.r32(edx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578F83);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x578F83); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578CE0, 0x578F83);
                pc = 0x578F83;
                continue;
            }
            0x578F83 => {
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x57904F; continue; }
                pc = 0x578F8B;
                continue;
            }
            0x578F8B => {
                edi = esp.wrapping_add(0x234);
                self.m.w32(esp.wrapping_add(0x14), (ebx));
                pc = 0x578F96;
                continue;
            }
            0x578F96 => {
                { let v = 0x5C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578F9D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x578F9D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578CE0, 0x578F9D);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x3C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578FAC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x578FAC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578CE0, 0x578FAC);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x30), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x640), (2));
                if fl_a == 0 { pc = 0x578FDA; continue; }
                pc = 0x578FC2;
                continue;
            }
            0x578FC2 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(esp.wrapping_add(0x68C));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578FD8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57a000(&mut r) { self.gen_bt.push(0x578FD8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578CE0, 0x578FD8);
                pc = 0x578FDC;
                continue;
            }
            0x578FDA => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x578FDC;
                continue;
            }
            0x578FDC => {
                ebx = ebx | 0xFFFFFFFF;
                fl_a = ebx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x640), (ebx));
                self.m.w32(esp.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(0x34), (eax));
                { let v = 0x5C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x578FF4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x578FF4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578CE0, 0x578FF4);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x3C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579003);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x579003); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578CE0, 0x579003);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x30), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x640), (3));
                if fl_a == 0 { pc = 0x579031; continue; }
                pc = 0x579019;
                continue;
            }
            0x579019 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                ecx = self.m.r32(esp.wrapping_add(0x68C));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57902F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57a000(&mut r) { self.gen_bt.push(0x57902F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578CE0, 0x57902F);
                pc = 0x579033;
                continue;
            }
            0x579031 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x579033;
                continue;
            }
            0x579033 => {
                self.m.w32(esp.wrapping_add(0x640), (ebx));
                self.m.w32(esp.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(0x34), (eax));
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                let addo = 0x20;
                edi = edi.wrapping_add(0x20);
                fl_a = edi; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x14)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x14), v); }
                if fl_a != fl_b { pc = 0x578F96; continue; }
                pc = 0x57904F;
                continue;
            }
            0x57904F => {
                esi = self.m.r32(esp.wrapping_add(0x64C));
                pc = 0x579056;
                continue;
            }
            0x579056 => {
                edx = self.m.r32(esp.wrapping_add(0x688));
                eax = self.m.r32(esp.wrapping_add(0x684));
                ecx = self.m.r32(esp.wrapping_add(0x660));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x660));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x660));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x660));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x680));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x680));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x680));
                ebx = self.m.r32(esp.wrapping_add(0x34));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x680));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x48));
                eax = esp.wrapping_add(0x5C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x44));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x54);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x6B4));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x6B8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x6B4));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x68C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x6CC));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5790ED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5775b0(&mut r) { self.gen_bt.push(0x5790ED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578CE0, 0x5790ED);
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebp & ebp; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x57914F; continue; }
                pc = 0x5790F3;
                continue;
            }
            0x5790F3 => {
                esi = self.m.r32(esp.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0x34));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x579144; continue; }
                pc = 0x5790FB;
                continue;
            }
            0x5790FB => {
                eax = self.m.r32(esi.wrapping_add(0x20));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x57910B; continue; }
                pc = 0x579102;
                continue;
            }
            0x579102 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579108);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x579108); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578CE0, 0x579108);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x57910B;
                continue;
            }
            0x57910B => {
                eax = self.m.r32(esi.wrapping_add(0x24));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x57911B; continue; }
                pc = 0x579112;
                continue;
            }
            0x579112 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579118);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x579118); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578CE0, 0x579118);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x57911B;
                continue;
            }
            0x57911B => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x57912B; continue; }
                pc = 0x579122;
                continue;
            }
            0x579122 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579128);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x579128); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578CE0, 0x579128);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x57912B;
                continue;
            }
            0x57912B => {
                ecx = self.m.r32(esi.wrapping_add(0x28));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x57913B; continue; }
                pc = 0x579132;
                continue;
            }
            0x579132 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57913B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57913B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578CE0, 0x57913B);
                pc = 0x57913B;
                continue;
            }
            0x57913B => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579141);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x579141); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578CE0, 0x579141);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x579144;
                continue;
            }
            0x579144 => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = ebp;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5790F3; continue; }
                pc = 0x57914B;
                continue;
            }
            0x57914B => {
                ebx = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x57914F;
                continue;
            }
            0x57914F => {
                ecx = self.m.r32(esp.wrapping_add(0x24));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x579160; continue; }
                pc = 0x579157;
                continue;
            }
            0x579157 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579160);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x579160); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578CE0, 0x579160);
                pc = 0x579160;
                continue;
            }
            0x579160 => {
                ecx = self.m.r32(esp.wrapping_add(0x28));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x579171; continue; }
                pc = 0x579168;
                continue;
            }
            0x579168 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579171);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x579171); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578CE0, 0x579171);
                pc = 0x579171;
                continue;
            }
            0x579171 => {
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x579182; continue; }
                pc = 0x579179;
                continue;
            }
            0x579179 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579182);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x579182); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578CE0, 0x579182);
                pc = 0x579182;
                continue;
            }
            0x579182 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57918F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57918F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578CE0, 0x57918F);
                ecx = self.m.r32(esp.wrapping_add(0x20));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5791A0; continue; }
                pc = 0x579197;
                continue;
            }
            0x579197 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5791A0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5791A0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578CE0, 0x5791A0);
                pc = 0x5791A0;
                continue;
            }
            0x5791A0 => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x5791AF; continue; }
                pc = 0x5791A4;
                continue;
            }
            0x5791A4 => {
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5791AF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5791AF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578CE0, 0x5791AF);
                pc = 0x5791AF;
                continue;
            }
            0x5791AF => {
                eax = self.m.r32(esp.wrapping_add(0x64C));
                fl_a = eax; fl_b = 4;
                if fl_a == fl_b { pc = 0x5791D1; continue; }
                pc = 0x5791BB;
                continue;
            }
            0x5791BB => {
                fl_a = eax; fl_b = 5;
                if fl_a == fl_b { pc = 0x5791D1; continue; }
                pc = 0x5791C0;
                continue;
            }
            0x5791C0 => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5791D1; continue; }
                pc = 0x5791C8;
                continue;
            }
            0x5791C8 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5791D1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5791D1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x578CE0, 0x5791D1);
                pc = 0x5791D1;
                continue;
            }
            0x5791D1 => {
                ecx = self.m.r32(esp.wrapping_add(0x638));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x634;
                esp = esp.wrapping_add(0x634);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x4C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5791f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5791f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5791F0, 0);
        let mut pc = 0x5791F0u32;
        loop {
            match pc {
            0x5791F0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6133EC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x1194;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57920F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9540(&mut r) { self.gen_bt.push(0x57920F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5791F0, 0x57920F);
                eax = self.m.r32(esp.wrapping_add(0x11D0));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x11E4));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = esi;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x579230; continue; }
                pc = 0x579227;
                continue;
            }
            0x579227 => {
                self.m.w32(esp.wrapping_add(0x11E0), (esi));
                pc = 0x579240;
                continue;
            }
            0x579230 => {
                fl_a = eax; fl_b = 1;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x579240; continue; }
                pc = 0x579235;
                continue;
            }
            0x579235 => {
                self.m.w32(esp.wrapping_add(0x11E0), (1));
                pc = 0x579240;
                continue;
            }
            0x579240 => {
                let tgt = self.m.r32(0x61A384);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579246);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x579246); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5791F0, 0x579246);
                eax = esp.wrapping_add(0x12C);
                self.m.w16(esp.wrapping_add(0x12C), (1) as u16);
                self.m.w16(esp.wrapping_add(0x12E), (0xFF) as u16);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579266);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5411a0(&mut r) { self.gen_bt.push(0x579266); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5791F0, 0x579266);
                eax = self.m.r32(esp.wrapping_add(0x11E8));
                ecx = esp.wrapping_add(0x2C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x130);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esp.wrapping_add(0x11C4);
                self.m.w16(esp.wrapping_add(0x83C), ((esi & 0xFFFF)) as u16);
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579292);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57a980(&mut r) { self.gen_bt.push(0x579292); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5791F0, 0x579292);
                ebx = self.m.r32(eax.wrapping_add(0x14));
                edi = self.m.r32(eax.wrapping_add(0x18));
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                self.m.w32(esp.wrapping_add(0x24), (ebx));
                self.m.w32(esp.wrapping_add(0x20), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5792AB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5792AB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5791F0, 0x5792AB);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5792BA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5792BA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5791F0, 0x5792BA);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x10), (esi));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi; fl_b = eax;
                self.m.w32(esp.wrapping_add(0x11AC), (eax));
                if fl_a == fl_b { pc = 0x5792E3; continue; }
                pc = 0x5792CE;
                continue;
            }
            0x5792CE => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax.wrapping_add(1);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5792D7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x5792D7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5791F0, 0x5792D7);
                self.m.w32(esi, (0x664118));
                self.m.w32(esp.wrapping_add(0x14), (esi));
                pc = 0x5792E7;
                continue;
            }
            0x5792E3 => {
                self.m.w32(esp.wrapping_add(0x14), (eax));
                pc = 0x5792E7;
                continue;
            }
            0x5792E7 => {
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x11B0), (0xFFFFFFFF));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5792F9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5792F9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5791F0, 0x5792F9);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579308);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x579308); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5791F0, 0x579308);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x10), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x11AC), (1));
                if fl_a == 0 { pc = 0x579333; continue; }
                pc = 0x57931E;
                continue;
            }
            0x57931E => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 8;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579329);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x579329); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5791F0, 0x579329);
                self.m.w32(esi, (0x664144));
                ebx = esi;
                pc = 0x579335;
                continue;
            }
            0x579333 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x579335;
                continue;
            }
            0x579335 => {
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x11B0), (0xFFFFFFFF));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579347);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x579347); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5791F0, 0x579347);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579356);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x579356); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5791F0, 0x579356);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x10), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x11AC), (2));
                if fl_a == 0 { pc = 0x57938B; continue; }
                pc = 0x57936C;
                continue;
            }
            0x57936C => {
                eax = self.m.r32(esp.wrapping_add(0x20));
                edi = self.m.r32(esp.wrapping_add(0x1C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57937F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x57937F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5791F0, 0x57937F);
                self.m.w32(esi, (0x664118));
                self.m.w32(esp.wrapping_add(0x18), (esi));
                pc = 0x579393;
                continue;
            }
            0x57938B => {
                self.m.w32(esp.wrapping_add(0x18), (0));
                pc = 0x579393;
                continue;
            }
            0x579393 => {
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x11B0), (0xFFFFFFFF));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5793A5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5793A5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5791F0, 0x5793A5);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5793B4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5793B4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5791F0, 0x5793B4);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x10), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x11AC), (3));
                if fl_a == 0 { pc = 0x5793FD; continue; }
                pc = 0x5793CA;
                continue;
            }
            0x5793CA => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edi = eax;
                eax = self.m.r32(esp.wrapping_add(0x20));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_c = (((edi as i32) >> (3 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (3 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 8;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5793F1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x5793F1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5791F0, 0x5793F1);
                self.m.w32(esi, (0x664144));
                self.m.w32(esp.wrapping_add(0x10), (esi));
                pc = 0x579405;
                continue;
            }
            0x5793FD => {
                self.m.w32(esp.wrapping_add(0x10), (0));
                pc = 0x579405;
                continue;
            }
            0x579405 => {
                edi = self.m.r32(esp.wrapping_add(0x28));
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                edx = self.m.r32(esp.wrapping_add(0x20));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx;
                self.m.w32(esp.wrapping_add(0x11D0), (0xFFFFFFFF));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579432);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6910(&mut r) { self.gen_bt.push(0x579432); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5791F0, 0x579432);
                fl_a = (((self.m.r8(esp.wrapping_add(0x2C)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x57945B; continue; }
                pc = 0x579439;
                continue;
            }
            0x579439 => {
                fl_a = self.m.r32(ebx.wrapping_add(0xC)); fl_b = 8;
                if fl_a != fl_b { pc = 0x57945B; continue; }
                pc = 0x57943F;
                continue;
            }
            0x57943F => {
                eax = self.m.r32(ebx.wrapping_add(0x10));
                ecx = self.m.r32(ebx.wrapping_add(0x18));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = eax;
                fl_c = (((edx as i32) >> (2 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (2 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebx.wrapping_add(8));
                ecx = esp.wrapping_add(0x34);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57945B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b2beb(&mut r) { self.gen_bt.push(0x57945B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5791F0, 0x57945B);
                pc = 0x57945B;
                continue;
            }
            0x57945B => {
                eax = self.m.r32(edi);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579466);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x579466); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5791F0, 0x579466);
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(esp.wrapping_add(0x18));
                esi = self.m.r32(esp.wrapping_add(0x11D8));
                edi = self.m.r32(esp.wrapping_add(0x11D0));
                eax = esp.wrapping_add(0x12C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x18));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x1200));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x85C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x1200));
                edx = esp.wrapping_add(0x48);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x11DC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = 0; fl_b = ebp;
                ebp = 0u32.wrapping_sub(ebp);
                ebp = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 5;
                ebp = ebp.wrapping_add(5);
                fl_a = ebp; fl_b = addo;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5794CA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_578ce0(&mut r) { self.gen_bt.push(0x5794CA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5791F0, 0x5794CA);
                eax = self.m.r32(esp.wrapping_add(0x11D4));
                ecx = self.m.r32(esp.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x28));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x1C));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x11F8));
                edx = esp.wrapping_add(0x84C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x11F4));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x150);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x11E0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57950F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_575e60(&mut r) { self.gen_bt.push(0x57950F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5791F0, 0x57950F);
                ecx = edi;
                fl_a = ecx & ecx; fl_b = 0;
                esi = eax;
                if fl_a == 0 { pc = 0x579520; continue; }
                pc = 0x579517;
                continue;
            }
            0x579517 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579520);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x579520); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5791F0, 0x579520);
                pc = 0x579520;
                continue;
            }
            0x579520 => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x57952F; continue; }
                pc = 0x579524;
                continue;
            }
            0x579524 => {
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57952F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57952F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5791F0, 0x57952F);
                pc = 0x57952F;
                continue;
            }
            0x57952F => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x579540; continue; }
                pc = 0x579537;
                continue;
            }
            0x579537 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579540);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x579540); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5791F0, 0x579540);
                pc = 0x579540;
                continue;
            }
            0x579540 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x579551; continue; }
                pc = 0x579548;
                continue;
            }
            0x579548 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579551);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x579551); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5791F0, 0x579551);
                pc = 0x579551;
                continue;
            }
            0x579551 => {
                let tgt = self.m.r32(0x61A384);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579557);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x579557); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5791F0, 0x579557);
                ecx = self.m.r32(esp.wrapping_add(0x11A4));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x11A0;
                esp = esp.wrapping_add(0x11A0);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x40);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x579580 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_579580(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x579580, 0);
        let mut pc = 0x579580u32;
        loop {
            match pc {
            0x579580 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = 0x6133AC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x1080;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57959F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9540(&mut r) { self.gen_bt.push(0x57959F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x579580, 0x57959F);
                eax = self.m.r32(esp.wrapping_add(0x10AC));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = ebx;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5795B9; continue; }
                pc = 0x5795B0;
                continue;
            }
            0x5795B0 => {
                self.m.w32(esp.wrapping_add(0x10BC), (ebx));
                pc = 0x5795C9;
                continue;
            }
            0x5795B9 => {
                fl_a = eax; fl_b = 1;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5795C9; continue; }
                pc = 0x5795BE;
                continue;
            }
            0x5795BE => {
                self.m.w32(esp.wrapping_add(0x10BC), (1));
                pc = 0x5795C9;
                continue;
            }
            0x5795C9 => {
                eax = self.m.r32(esp.wrapping_add(0x10C0));
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5795DD; continue; }
                pc = 0x5795D4;
                continue;
            }
            0x5795D4 => {
                self.m.w32(esp.wrapping_add(0x10C0), (ebx));
                pc = 0x5795ED;
                continue;
            }
            0x5795DD => {
                fl_a = eax; fl_b = 3;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5795ED; continue; }
                pc = 0x5795E2;
                continue;
            }
            0x5795E2 => {
                self.m.w32(esp.wrapping_add(0x10C0), (3));
                pc = 0x5795ED;
                continue;
            }
            0x5795ED => {
                let tgt = self.m.r32(0x61A384);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5795F3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5795F3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x579580, 0x5795F3);
                eax = esp.wrapping_add(0x1C);
                self.m.w16(esp.wrapping_add(0x1C), (1) as u16);
                self.m.w16(esp.wrapping_add(0x1E), (0xFF) as u16);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57960A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5411a0(&mut r) { self.gen_bt.push(0x57960A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x579580, 0x57960A);
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w16(esp.wrapping_add(0x728), ((ebx & 0xFFFF)) as u16);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579619);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x579619); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x579580, 0x579619);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579627);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x579627); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x579580, 0x579627);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (esi));
                fl_a = esi; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x1098), (ebx));
                if fl_a == fl_b { pc = 0x579655; continue; }
                pc = 0x579639;
                continue;
            }
            0x579639 => {
                { let v = 0x780; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 1;
                edi = 0x2B8;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57964D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x57964D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x579580, 0x57964D);
                self.m.w32(esi, (0x664118));
                ebx = esi;
                pc = 0x579655;
                continue;
            }
            0x579655 => {
                ebp = ebp | 0xFFFFFFFF;
                fl_a = ebp; fl_b = 0;
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x109C), (ebp));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579666);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x579666); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x579580, 0x579666);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579675);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x579675); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x579580, 0x579675);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1098), (1));
                if fl_a == 0 { pc = 0x5796A9; continue; }
                pc = 0x57968B;
                continue;
            }
            0x57968B => {
                { let v = 0x780; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_add(9);
                edi = 0x2B8;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57969D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x57969D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x579580, 0x57969D);
                self.m.w32(esi, (0x664144));
                self.m.w32(esp.wrapping_add(0x18), (esi));
                pc = 0x5796B1;
                continue;
            }
            0x5796A9 => {
                self.m.w32(esp.wrapping_add(0x18), (0));
                pc = 0x5796B1;
                continue;
            }
            0x5796B1 => {
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x109C), (ebp));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5796BF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5796BF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x579580, 0x5796BF);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5796CE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5796CE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x579580, 0x5796CE);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1098), (2));
                if fl_a == 0 { pc = 0x579702; continue; }
                pc = 0x5796E4;
                continue;
            }
            0x5796E4 => {
                { let v = 0x780; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 1;
                edi = 0x2B8;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5796F8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x5796F8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x579580, 0x5796F8);
                self.m.w32(esi, (0x664118));
                ebp = esi;
                pc = 0x579704;
                continue;
            }
            0x579702 => {
                ebp = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x579704;
                continue;
            }
            0x579704 => {
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x109C), (0xFFFFFFFF));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579716);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x579716); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x579580, 0x579716);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579725);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x579725); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x579580, 0x579725);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1098), (3));
                if fl_a == 0 { pc = 0x579755; continue; }
                pc = 0x57973B;
                continue;
            }
            0x57973B => {
                ecx = 8;
                { let v = 0xF0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx.wrapping_add(0x4F);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57974D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x57974D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x579580, 0x57974D);
                self.m.w32(esi, (0x664144));
                pc = 0x579757;
                continue;
            }
            0x579755 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x579757;
                continue;
            }
            0x579757 => {
                ecx = self.m.r32(esp.wrapping_add(0x10C0));
                edi = self.m.r32(esp.wrapping_add(0x10BC));
                edx = self.m.r32(esp.wrapping_add(0x18));
                eax = esp.wrapping_add(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x10B4));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x10EC));
                ecx = esp.wrapping_add(0x74C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x10EC));
                edx = esp.wrapping_add(0x38);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x10EC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x10E4));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x10E4));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x10DC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x10D8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x10DC), (0xFFFFFFFF));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x5C), (0x12));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5797DB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_578ce0(&mut r) { self.gen_bt.push(0x5797DB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x579580, 0x5797DB);
                ecx = self.m.r32(esp.wrapping_add(0x10AC));
                edx = self.m.r32(esp.wrapping_add(0x10A8));
                eax = self.m.r32(esp.wrapping_add(0x18));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x10BC));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x73C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x12; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x10C4));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x40);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57981C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_575e60(&mut r) { self.gen_bt.push(0x57981C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x579580, 0x57981C);
                fl_a = ebx & ebx; fl_b = 0;
                edi = eax;
                if fl_a == 0 { pc = 0x57982D; continue; }
                pc = 0x579822;
                continue;
            }
            0x579822 => {
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57982D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57982D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x579580, 0x57982D);
                pc = 0x57982D;
                continue;
            }
            0x57982D => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x57983E; continue; }
                pc = 0x579835;
                continue;
            }
            0x579835 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57983E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57983E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x579580, 0x57983E);
                pc = 0x57983E;
                continue;
            }
            0x57983E => {
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x57984E; continue; }
                pc = 0x579842;
                continue;
            }
            0x579842 => {
                edx = self.m.r32(ebp);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57984E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57984E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x579580, 0x57984E);
                pc = 0x57984E;
                continue;
            }
            0x57984E => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x57985D; continue; }
                pc = 0x579852;
                continue;
            }
            0x579852 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57985D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57985D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x579580, 0x57985D);
                pc = 0x57985D;
                continue;
            }
            0x57985D => {
                let tgt = self.m.r32(0x61A384);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579863);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x579863); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x579580, 0x579863);
                ecx = self.m.r32(esp.wrapping_add(0x1090));
                eax = edi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x108C;
                esp = esp.wrapping_add(0x108C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x34);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x579cc0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_579cc0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x579CC0, 0);
        let mut pc = 0x579CC0u32;
        loop {
            match pc {
            0x579CC0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = 0x61336C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x1088;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579CDF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9540(&mut r) { self.gen_bt.push(0x579CDF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x579CC0, 0x579CDF);
                eax = self.m.r32(esp.wrapping_add(0x10B0));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = edi;
                ebx = edi.wrapping_add(1);
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x579CFC; continue; }
                pc = 0x579CF3;
                continue;
            }
            0x579CF3 => {
                self.m.w32(esp.wrapping_add(0x10C0), (edi));
                pc = 0x579D07;
                continue;
            }
            0x579CFC => {
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x579D07; continue; }
                pc = 0x579D00;
                continue;
            }
            0x579D00 => {
                self.m.w32(esp.wrapping_add(0x10C0), (ebx));
                pc = 0x579D07;
                continue;
            }
            0x579D07 => {
                let tgt = self.m.r32(0x61A384);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579D0D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x579D0D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x579CC0, 0x579D0D);
                eax = esp.wrapping_add(0x24);
                self.m.w16(esp.wrapping_add(0x24), ((ebx & 0xFFFF)) as u16);
                self.m.w16(esp.wrapping_add(0x26), (0xFF) as u16);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579D22);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5411a0(&mut r) { self.gen_bt.push(0x579D22); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x579CC0, 0x579D22);
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w16(esp.wrapping_add(0x730), ((edi & 0xFFFF)) as u16);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579D31);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x579D31); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x579CC0, 0x579D31);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579D3F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x579D3F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x579CC0, 0x579D3F);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x10), (esi));
                fl_a = esi; fl_b = edi;
                self.m.w32(esp.wrapping_add(0x10A0), (edi));
                if fl_a == fl_b { pc = 0x579D6E; continue; }
                pc = 0x579D51;
                continue;
            }
            0x579D51 => {
                { let v = 0x780; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                edi = 0x2B8;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579D62);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x579D62); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x579CC0, 0x579D62);
                self.m.w32(esi, (0x664118));
                self.m.w32(esp.wrapping_add(0x1C), (esi));
                pc = 0x579D72;
                continue;
            }
            0x579D6E => {
                self.m.w32(esp.wrapping_add(0x1C), (edi));
                pc = 0x579D72;
                continue;
            }
            0x579D72 => {
                ebp = ebp | 0xFFFFFFFF;
                fl_a = ebp; fl_b = 0;
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x10A4), (ebp));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579D83);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x579D83); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x579CC0, 0x579D83);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579D92);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x579D92); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x579CC0, 0x579D92);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x10), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10A0), (ebx));
                if fl_a == 0 { pc = 0x579DC0; continue; }
                pc = 0x579DA4;
                continue;
            }
            0x579DA4 => {
                { let v = 0x780; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_add(9);
                edi = 0x2B8;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579DB6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x579DB6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x579CC0, 0x579DB6);
                self.m.w32(esi, (0x664144));
                ebx = esi;
                pc = 0x579DC2;
                continue;
            }
            0x579DC0 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x579DC2;
                continue;
            }
            0x579DC2 => {
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x10A4), (ebp));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579DD0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x579DD0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x579CC0, 0x579DD0);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579DDF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x579DDF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x579CC0, 0x579DDF);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x10), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10A0), (2));
                if fl_a == 0 { pc = 0x579E15; continue; }
                pc = 0x579DF5;
                continue;
            }
            0x579DF5 => {
                { let v = 0x780; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 1;
                edi = 0x2B8;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579E09);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x579E09); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x579CC0, 0x579E09);
                self.m.w32(esi, (0x664118));
                self.m.w32(esp.wrapping_add(0x20), (esi));
                pc = 0x579E1D;
                continue;
            }
            0x579E15 => {
                self.m.w32(esp.wrapping_add(0x20), (0));
                pc = 0x579E1D;
                continue;
            }
            0x579E1D => {
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x10A4), (ebp));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579E2B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x579E2B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x579CC0, 0x579E2B);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579E3A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x579E3A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x579CC0, 0x579E3A);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x10), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10A0), (3));
                if fl_a == 0 { pc = 0x579E6E; continue; }
                pc = 0x579E50;
                continue;
            }
            0x579E50 => {
                ecx = 8;
                { let v = 0xF0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx.wrapping_add(0x4F);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579E62);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x579E62); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x579CC0, 0x579E62);
                self.m.w32(esi, (0x664144));
                self.m.w32(esp.wrapping_add(0x18), (esi));
                pc = 0x579E76;
                continue;
            }
            0x579E6E => {
                self.m.w32(esp.wrapping_add(0x18), (0));
                pc = 0x579E76;
                continue;
            }
            0x579E76 => {
                { let v = 0x64DA74; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x28);
                self.m.w32(esp.wrapping_add(0x10A4), (ebp));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x18), (0x12));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579E94);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57a900(&mut r) { self.gen_bt.push(0x579E94); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x579CC0, 0x579E94);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                if fl_a == 0 { pc = 0x579FD6; continue; }
                pc = 0x579EA0;
                continue;
            }
            0x579EA0 => {
                ebp = 0;
                fl_a = 0; fl_b = 0;
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x579EB4;
                continue;
            }
            0x579EA6 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x579EB4;
                continue;
            }
            0x579EB0 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x579EB4;
                continue;
            }
            0x579EB4 => {
                edx = self.m.r32(eax);
                edi = self.m.r32(ebx);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(0x10));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x14;
                edi = edi.wrapping_add(0x14);
                fl_a = edi; fl_b = addo;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579EC4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x579EC4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x579CC0, 0x579EC4);
                edx = self.m.r32(edi);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579ECD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x579ECD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x579CC0, 0x579ECD);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = 0x2B8;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x579EB0; continue; }
                pc = 0x579ED8;
                continue;
            }
            0x579ED8 => {
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = ebp; fl_b = 0x780;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x579EA6; continue; }
                pc = 0x579EE3;
                continue;
            }
            0x579EE3 => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                esi = self.m.r32(esp.wrapping_add(0x20));
                edi = self.m.r32(esp.wrapping_add(0x1C));
                ebp = self.m.r32(esp.wrapping_add(0x10B8));
                eax = esp.wrapping_add(0x24);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x10DC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x754);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x10EC));
                eax = esp.wrapping_add(0x34);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x10EC));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x10E8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x10E0));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x10DC));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579F4A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_578ce0(&mut r) { self.gen_bt.push(0x579F4A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x579CC0, 0x579F4A);
                ecx = self.m.r32(esp.wrapping_add(0x10B4));
                edx = self.m.r32(esp.wrapping_add(0x10B0));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x10C8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x744);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x12; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x48);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x10D4));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579F85);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_575e60(&mut r) { self.gen_bt.push(0x579F85); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x579CC0, 0x579F85);
                fl_a = edi & edi; fl_b = 0;
                ebp = eax;
                if fl_a == 0 { pc = 0x579F96; continue; }
                pc = 0x579F8B;
                continue;
            }
            0x579F8B => {
                edx = self.m.r32(edi);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579F96);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x579F96); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x579CC0, 0x579F96);
                pc = 0x579F96;
                continue;
            }
            0x579F96 => {
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579FA1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x579FA1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x579CC0, 0x579FA1);
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x579FB0; continue; }
                pc = 0x579FA5;
                continue;
            }
            0x579FA5 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579FB0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x579FB0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x579CC0, 0x579FB0);
                pc = 0x579FB0;
                continue;
            }
            0x579FB0 => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x579FC1; continue; }
                pc = 0x579FB8;
                continue;
            }
            0x579FB8 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579FC1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x579FC1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x579CC0, 0x579FC1);
                pc = 0x579FC1;
                continue;
            }
            0x579FC1 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579FCE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x579FCE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x579CC0, 0x579FCE);
                let tgt = self.m.r32(0x61A384);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x579FD4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x579FD4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x579CC0, 0x579FD4);
                eax = ebp;
                pc = 0x579FD6;
                continue;
            }
            0x579FD6 => {
                ecx = self.m.r32(esp.wrapping_add(0x1098));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x1094;
                esp = esp.wrapping_add(0x1094);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x2C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x57a000 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57a000(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57A000, 0);
        let mut pc = 0x57A000u32;
        loop {
            match pc {
            0x57A000 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60AB3B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x114;
                esp = esp.wrapping_sub(0x114);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x128));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x138));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                fl_a = 0; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebx.wrapping_add(0x20), (eax));
                self.m.w32(ebx.wrapping_add(0x24), (eax));
                self.m.w32(ebx.wrapping_add(0x2C), (eax));
                self.m.w32(ebx.wrapping_add(0x28), (eax));
                eax = esp.wrapping_add(0x20);
                { let v = 0x66B19C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A04B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x57A04B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A000, 0x57A04B);
                esi = self.m.r32(esp.wrapping_add(0x148));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                ecx = esp.wrapping_add(0x1C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A05F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5666d0(&mut r) { self.gen_bt.push(0x57A05F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A000, 0x57A05F);
                edi = ebx;
                esi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A068);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_592730(&mut r) { self.gen_bt.push(0x57A068); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A000, 0x57A068);
                edi = ebx.wrapping_add(4);
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A072);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_592730(&mut r) { self.gen_bt.push(0x57A072); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A000, 0x57A072);
                edi = ebx.wrapping_add(8);
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A07C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_592730(&mut r) { self.gen_bt.push(0x57A07C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A000, 0x57A07C);
                edi = ebx.wrapping_add(0xC);
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A086);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_592730(&mut r) { self.gen_bt.push(0x57A086); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A000, 0x57A086);
                edi = ebx.wrapping_add(0x10);
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A090);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_592730(&mut r) { self.gen_bt.push(0x57A090); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A000, 0x57A090);
                edi = ebx.wrapping_add(0x14);
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A09A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_592730(&mut r) { self.gen_bt.push(0x57A09A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A000, 0x57A09A);
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x57A0A8; continue; }
                pc = 0x57A09E;
                continue;
            }
            0x57A09E => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A0A8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57A0A8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A000, 0x57A0A8);
                pc = 0x57A0A8;
                continue;
            }
            0x57A0A8 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x20);
                { let v = 0x66B1A4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A0B8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x57A0B8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A000, 0x57A0B8);
                edx = self.m.r32(esp.wrapping_add(0x144));
                ecx = self.m.r32(esp.wrapping_add(0x148));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x20);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A0D3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6300(&mut r) { self.gen_bt.push(0x57A0D3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A000, 0x57A0D3);
                fl_a = self.m.r32(esp.wrapping_add(0x144)); fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x28), (eax));
                if fl_a == fl_b { pc = 0x57A194; continue; }
                pc = 0x57A0E4;
                continue;
            }
            0x57A0E4 => {
                edi = self.m.r32(eax.wrapping_add(0x18));
                ebp = self.m.r32(eax.wrapping_add(0x14));
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x18), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A0F5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57A0F5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A000, 0x57A0F5);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A104);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x57A104); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A000, 0x57A104);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x18), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x12C), (0));
                if fl_a == 0 { pc = 0x57A12F; continue; }
                pc = 0x57A11A;
                continue;
            }
            0x57A11A => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 8;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A125);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x57A125); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A000, 0x57A125);
                self.m.w32(esi, (0x664144));
                edi = esi;
                pc = 0x57A131;
                continue;
            }
            0x57A12F => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57A131;
                continue;
            }
            0x57A131 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                { let v = 0x10001; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x13C), (0xFFFFFFFF));
                eax = self.m.r32(ebx.wrapping_add(0x28));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A15C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6910(&mut r) { self.gen_bt.push(0x57A15C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A000, 0x57A15C);
                edx = self.m.r32(esp.wrapping_add(0x14));
                esi = self.m.r32(ebx.wrapping_add(0x28));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A177);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6910(&mut r) { self.gen_bt.push(0x57A177); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A000, 0x57A177);
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x57A186; continue; }
                pc = 0x57A17B;
                continue;
            }
            0x57A17B => {
                eax = self.m.r32(edi);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A186);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57A186); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A000, 0x57A186);
                pc = 0x57A186;
                continue;
            }
            0x57A186 => {
                eax = self.m.r32(ebx.wrapping_add(0x14));
                fl_a = eax; fl_b = 2;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x57A194; continue; }
                pc = 0x57A18E;
                continue;
            }
            0x57A18E => {
                eax = eax ^ 1;
                fl_a = eax; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x14), (eax));
                pc = 0x57A194;
                continue;
            }
            0x57A194 => {
                edi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A19B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57a1d0(&mut r) { self.gen_bt.push(0x57A19B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A000, 0x57A19B);
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A1A2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57a300(&mut r) { self.gen_bt.push(0x57A1A2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A000, 0x57A1A2);
                ecx = self.m.r32(esp.wrapping_add(0x124));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebx.wrapping_add(0x30), (eax));
                self.m.w32(ebx.wrapping_add(0x34), (eax));
                self.m.w32(ebx.wrapping_add(0x38), (eax));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebx;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x120;
                esp = esp.wrapping_add(0x120);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x57a1d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57a1d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57A1D0, 0);
        let mut pc = 0x57A1D0u32;
        loop {
            match pc {
            0x57A1D0 => {
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                eax = self.m.r32(edi.wrapping_add(0x28));
                ecx = self.m.r32(eax.wrapping_add(0x18));
                eax = self.m.r32(eax.wrapping_add(0x14));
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
                self.m.w32(edi.wrapping_add(0x18), (eax));
                eax = ecx.wrapping_add(7);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(edi.wrapping_add(0x18));
                esi = esi.wrapping_mul(eax);
                self.m.w32(edi.wrapping_add(0x1C), (eax));
                eax = esi.wrapping_add(3);
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                let addo = 0x20;
                eax = eax.wrapping_add(0x20);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A211);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57A211); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A1D0, 0x57A211);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A21C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x57A21C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A1D0, 0x57A21C);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = self.m.r32(edi.wrapping_add(0x1C)); fl_b = 0;
                self.m.w32(edi.wrapping_add(0x20), (ebx));
                self.m.w32(esp.wrapping_add(8), (0));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x57A2EF; continue; }
                pc = 0x57A234;
                continue;
            }
            0x57A234 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x57A235;
                continue;
            }
            0x57A235 => {
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edi.wrapping_add(0x18)); fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x57A2DA; continue; }
                pc = 0x57A240;
                continue;
            }
            0x57A240 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                pc = 0x57A250;
                continue;
            }
            0x57A250 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(esp.wrapping_add(0xC));
                esi = 0;
                fl_a = 0; fl_b = 0;
                ebx = ecx.wrapping_add(edx.wrapping_mul(8));
                pc = 0x57A260;
                continue;
            }
            0x57A260 => {
                ecx = self.m.r32(edi.wrapping_add(0x28));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x10));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esi.wrapping_add(ebp.wrapping_mul(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A26F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57A26F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A1D0, 0x57A26F);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x57A278; continue; }
                pc = 0x57A273;
                continue;
            }
            0x57A273 => {
                let addo = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x14)).wrapping_add(1)); self.m.w32(esp.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = addo;
                pc = 0x57A278;
                continue;
            }
            0x57A278 => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = 8;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57A260; continue; }
                pc = 0x57A280;
                continue;
            }
            0x57A280 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 8;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57A250; continue; }
                pc = 0x57A290;
                continue;
            }
            0x57A290 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                fl_a = eax; fl_b = 0x40;
                if fl_a != fl_b { pc = 0x57A2AA; continue; }
                pc = 0x57A299;
                continue;
            }
            0x57A299 => {
                ecx = self.m.r32(edi.wrapping_add(0x18));
                ecx = ecx.wrapping_mul(self.m.r32(esp.wrapping_add(0xC)));
                let addo = self.m.r32(edi.wrapping_add(0x20));
                ecx = ecx.wrapping_add(self.m.r32(edi.wrapping_add(0x20)));
                fl_a = ecx; fl_b = addo;
                self.m.w8(ecx.wrapping_add(ebp.wrapping_mul(1)), (0x32) as u8);
                pc = 0x57A2CE;
                continue;
            }
            0x57A2AA => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x57A2BF; continue; }
                pc = 0x57A2AE;
                continue;
            }
            0x57A2AE => {
                edx = self.m.r32(edi.wrapping_add(0x18));
                edx = edx.wrapping_mul(self.m.r32(esp.wrapping_add(0xC)));
                let addo = self.m.r32(edi.wrapping_add(0x20));
                edx = edx.wrapping_add(self.m.r32(edi.wrapping_add(0x20)));
                fl_a = edx; fl_b = addo;
                self.m.w8(edx.wrapping_add(ebp.wrapping_mul(1)), (0x31) as u8);
                pc = 0x57A2CE;
                continue;
            }
            0x57A2BF => {
                eax = self.m.r32(edi.wrapping_add(0x18));
                eax = eax.wrapping_mul(self.m.r32(esp.wrapping_add(0xC)));
                let addo = self.m.r32(edi.wrapping_add(0x20));
                eax = eax.wrapping_add(self.m.r32(edi.wrapping_add(0x20)));
                fl_a = eax; fl_b = addo;
                self.m.w8(eax.wrapping_add(ebp.wrapping_mul(1)), (0x30) as u8);
                pc = 0x57A2CE;
                continue;
            }
            0x57A2CE => {
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = ebp; fl_b = self.m.r32(edi.wrapping_add(0x18));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57A240; continue; }
                pc = 0x57A2DA;
                continue;
            }
            0x57A2DA => {
                eax = self.m.r32(esp.wrapping_add(0xC));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(edi.wrapping_add(0x1C));
                self.m.w32(esp.wrapping_add(0xC), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57A235; continue; }
                pc = 0x57A2EE;
                continue;
            }
            0x57A2EE => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x57A2EF;
                continue;
            }
            0x57A2EF => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x57a300 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57a300(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57A300, 0);
        let mut pc = 0x57A300u32;
        loop {
            match pc {
            0x57A300 => {
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esi.wrapping_add(0x18));
                edi = edi.wrapping_mul(self.m.r32(esi.wrapping_add(0x1C)));
                eax = edi.wrapping_add(3);
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                let addo = 0x20;
                eax = eax.wrapping_add(0x20);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A31C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57A31C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A300, 0x57A31C);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A327);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x57A327); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A300, 0x57A327);
                edi = 0;
                fl_a = 0; fl_b = 0;
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(0x1C)); fl_b = edi;
                self.m.w32(esi.wrapping_add(0x24), (ebx));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x57A374; continue; }
                pc = 0x57A334;
                continue;
            }
            0x57A334 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x18)); fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x57A36A; continue; }
                pc = 0x57A33B;
                continue;
            }
            0x57A33B => {
                pc = 0x57A340;
                continue;
            }
            0x57A340 => {
                eax = self.m.r32(esi.wrapping_add(0x18));
                edx = self.m.r32(esi.wrapping_add(0x20));
                eax = eax.wrapping_mul(edi);
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                fl_a = (((self.m.r8(edx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF); fl_b = ((0x30) & 0xFF);
                edx = self.m.r32(esi.wrapping_add(0x24));
                if fl_a == fl_b { pc = 0x57A35C; continue; }
                pc = 0x57A354;
                continue;
            }
            0x57A354 => {
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                self.m.w8(edx.wrapping_add(ecx.wrapping_mul(1)), (0x30) as u8);
                pc = 0x57A362;
                continue;
            }
            0x57A35C => {
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                self.m.w8(edx.wrapping_add(ecx.wrapping_mul(1)), (0x31) as u8);
                pc = 0x57A362;
                continue;
            }
            0x57A362 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(esi.wrapping_add(0x18));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57A340; continue; }
                pc = 0x57A36A;
                continue;
            }
            0x57A36A => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(esi.wrapping_add(0x1C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57A334; continue; }
                pc = 0x57A372;
                continue;
            }
            0x57A372 => {
                pc = 0x57A378;
                continue;
            }
            0x57A374 => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x57A378;
                continue;
            }
            0x57A378 => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                fl_a = eax; fl_b = 2;
                if fl_a == fl_b { pc = 0x57A391; continue; }
                pc = 0x57A380;
                continue;
            }
            0x57A380 => {
                fl_a = eax; fl_b = 3;
                if fl_a == fl_b { pc = 0x57A391; continue; }
                pc = 0x57A385;
                continue;
            }
            0x57A385 => {
                ebx = self.m.r32(esi.wrapping_add(0x1C));
                ebp = self.m.r32(esi.wrapping_add(0x18));
                self.m.w32(esp.wrapping_add(0x10), (ebx));
                pc = 0x57A39D;
                continue;
            }
            0x57A391 => {
                eax = self.m.r32(esi.wrapping_add(0x18));
                ebp = self.m.r32(esi.wrapping_add(0x1C));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                ebx = eax;
                pc = 0x57A39D;
                continue;
            }
            0x57A39D => {
                eax = ebx.wrapping_add(ebp.wrapping_mul(1));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 0xF;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (4 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (4 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0xC), (eax));
                if fl_a != 0 { pc = 0x57A3BF; continue; }
                pc = 0x57A3B3;
                continue;
            }
            0x57A3B3 => {
                self.m.w32(esp.wrapping_add(0xC), (1));
                eax = self.m.r32(esp.wrapping_add(0xC));
                pc = 0x57A3BF;
                continue;
            }
            0x57A3BF => {
                let addo = 0xFFFFFFFF;
                ebp = ebp.wrapping_add(0xFFFFFFFF);
                fl_a = ebp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (0));
                if (fl_a as i32) <= 0 { pc = 0x57A464; continue; }
                pc = 0x57A3D2;
                continue;
            }
            0x57A3D2 => {
                fl_a = ebp & ebp; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x57A464; continue; }
                pc = 0x57A3DA;
                continue;
            }
            0x57A3DA => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x57A44A; continue; }
                pc = 0x57A3E2;
                continue;
            }
            0x57A3E2 => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                fl_a = eax; fl_b = 3;
                if fl_a > fl_b { pc = 0x57A411; continue; }
                pc = 0x57A3EA;
                continue;
            }
            0x57A3EA => {
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x57A500));
                continue;
            }
            0x57A3F1 => {
                ecx = self.m.r32(esi.wrapping_add(0x18));
                fl_a = ecx; fl_b = ebp;
                ecx = ecx.wrapping_sub(ebp);
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                edi = ebx;
                pc = 0x57A411;
                continue;
            }
            0x57A3FD => {
                ecx = ebp;
                edi = ebx;
                pc = 0x57A411;
                continue;
            }
            0x57A403 => {
                edi = self.m.r32(esi.wrapping_add(0x1C));
                fl_a = edi; fl_b = ebp;
                edi = edi.wrapping_sub(ebp);
                fl_a = edi; fl_b = 1;
                edi = edi.wrapping_sub(1);
                pc = 0x57A40F;
                continue;
            }
            0x57A40D => {
                edi = ebp;
                pc = 0x57A40F;
                continue;
            }
            0x57A40F => {
                ecx = ebx;
                pc = 0x57A411;
                continue;
            }
            0x57A411 => {
                edx = self.m.r32(esi.wrapping_add(0x18));
                eax = self.m.r32(esi.wrapping_add(0x20));
                edx = edx.wrapping_mul(edi);
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                eax = (eax & !0xFF) | (((self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x30) & 0xFF);
                if fl_a == fl_b { pc = 0x57A434; continue; }
                pc = 0x57A423;
                continue;
            }
            0x57A423 => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x31) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF).wrapping_sub(0x31)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((1) & 0xFF);
                if fl_a > fl_b { pc = 0x57A43D; continue; }
                pc = 0x57A429;
                continue;
            }
            0x57A429 => {
                eax = self.m.r32(esi.wrapping_add(0x24));
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)), (0x32) as u8);
                pc = 0x57A43D;
                continue;
            }
            0x57A434 => {
                eax = self.m.r32(esi.wrapping_add(0x24));
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)), (0x31) as u8);
                pc = 0x57A43D;
                continue;
            }
            0x57A43D => {
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x10));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57A3E2; continue; }
                pc = 0x57A446;
                continue;
            }
            0x57A446 => {
                eax = self.m.r32(esp.wrapping_add(0xC));
                pc = 0x57A44A;
                continue;
            }
            0x57A44A => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                ebx = self.m.r32(esp.wrapping_add(0x10));
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = ebp; fl_b = 1;
                ebp = ebp.wrapping_sub(1);
                fl_a = edx; fl_b = eax;
                self.m.w32(esp.wrapping_add(0x14), (edx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57A3D2; continue; }
                pc = 0x57A464;
                continue;
            }
            0x57A464 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0xC), (eax));
                if fl_a != 0 { pc = 0x57A483; continue; }
                pc = 0x57A477;
                continue;
            }
            0x57A477 => {
                self.m.w32(esp.wrapping_add(0xC), (1));
                eax = self.m.r32(esp.wrapping_add(0xC));
                pc = 0x57A483;
                continue;
            }
            0x57A483 => {
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (0));
                if (fl_a as i32) <= 0 { pc = 0x57A4F9; continue; }
                pc = 0x57A48F;
                continue;
            }
            0x57A48F => {
                pc = 0x57A490;
                continue;
            }
            0x57A490 => {
                fl_a = ebp & ebp; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x57A4F9; continue; }
                pc = 0x57A494;
                continue;
            }
            0x57A494 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x57A4E7; continue; }
                pc = 0x57A49A;
                continue;
            }
            0x57A49A => {
                pc = 0x57A4A0;
                continue;
            }
            0x57A4A0 => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                fl_a = eax; fl_b = 3;
                if fl_a > fl_b { pc = 0x57A4CF; continue; }
                pc = 0x57A4A8;
                continue;
            }
            0x57A4A8 => {
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x57A510));
                continue;
            }
            0x57A4AF => {
                ecx = self.m.r32(esi.wrapping_add(0x18));
                fl_a = ecx; fl_b = ebp;
                ecx = ecx.wrapping_sub(ebp);
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                edi = edx;
                pc = 0x57A4CF;
                continue;
            }
            0x57A4BB => {
                ecx = ebp;
                edi = edx;
                pc = 0x57A4CF;
                continue;
            }
            0x57A4C1 => {
                edi = self.m.r32(esi.wrapping_add(0x1C));
                fl_a = edi; fl_b = ebp;
                edi = edi.wrapping_sub(ebp);
                fl_a = edi; fl_b = 1;
                edi = edi.wrapping_sub(1);
                pc = 0x57A4CD;
                continue;
            }
            0x57A4CB => {
                edi = ebp;
                pc = 0x57A4CD;
                continue;
            }
            0x57A4CD => {
                ecx = edx;
                pc = 0x57A4CF;
                continue;
            }
            0x57A4CF => {
                eax = self.m.r32(esi.wrapping_add(0x18));
                eax = eax.wrapping_mul(edi);
                let addo = self.m.r32(esi.wrapping_add(0x24));
                eax = eax.wrapping_add(self.m.r32(esi.wrapping_add(0x24)));
                fl_a = eax; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = ebx;
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)), (0x31) as u8);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57A4A0; continue; }
                pc = 0x57A4E3;
                continue;
            }
            0x57A4E3 => {
                eax = self.m.r32(esp.wrapping_add(0xC));
                pc = 0x57A4E7;
                continue;
            }
            0x57A4E7 => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = ebp; fl_b = 1;
                ebp = ebp.wrapping_sub(1);
                fl_a = edx; fl_b = eax;
                self.m.w32(esp.wrapping_add(0x14), (edx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57A490; continue; }
                pc = 0x57A4F9;
                continue;
            }
            0x57A4F9 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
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

    /// WA 0x57a520 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57a520(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57A520, 0);
        let mut pc = 0x57A520u32;
        loop {
            match pc {
            0x57A520 => {
                fl_a = esp; fl_b = 0x528;
                esp = esp.wrapping_sub(0x528);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x534));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x534));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A540);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3eb5(&mut r) { self.gen_bt.push(0x57A540); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A520, 0x57A540);
                ecx = self.m.r32(esi.wrapping_add(0x18));
                edi = self.m.r32(esi.wrapping_add(0xC));
                edx = self.m.r32(esi.wrapping_add(8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x3C), (eax));
                eax = self.m.r32(esi.wrapping_add(0x14));
                esi = self.m.r32(esi.wrapping_add(0x10));
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x66B1AC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x28), (eax));
                self.m.w32(esp.wrapping_add(0x24), (ecx));
                self.m.w32(esp.wrapping_add(0x48), (edi));
                self.m.w32(esp.wrapping_add(0x34), (edx));
                self.m.w32(esp.wrapping_add(0x30), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A576);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3b76(&mut r) { self.gen_bt.push(0x57A576); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A520, 0x57A576);
                eax = (edi & 0xFFFF);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                fl_a = ebp & ebp; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x24), (eax));
                if fl_a == 0 { pc = 0x57A591; continue; }
                pc = 0x57A584;
                continue;
            }
            0x57A584 => {
                edi = edi | 0x8000;
                fl_a = edi; fl_b = 0;
                ecx = (edi & 0xFFFF);
                self.m.w32(esp.wrapping_add(0x24), (ecx));
                pc = 0x57A591;
                continue;
            }
            0x57A591 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x2C);
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A5A0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3b76(&mut r) { self.gen_bt.push(0x57A5A0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A520, 0x57A5A0);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x57A704; continue; }
                pc = 0x57A5AB;
                continue;
            }
            0x57A5AB => {
                edi = (self.m.r16(ebp.wrapping_add(0x606)) as u32);
                fl_a = (((edi & 0xFFFF) & (edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                self.m.w16(ebp.wrapping_add(0x70A), (0) as u16);
                if (fl_a as u16 as i16) <= 0 { pc = 0x57A617; continue; }
                pc = 0x57A5C0;
                continue;
            }
            0x57A5C0 => {
                eax = (self.m.r8(ebp.wrapping_add(0x608)) as u32);
                self.m.w16(ebp.wrapping_add(0x70A), (1) as u16);
                pc = 0x57A5D0;
                continue;
            }
            0x57A5D0 => {
                ecx = self.m.r32(ebp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(4));
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                self.m.w8(esp.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x238), ((ecx & 0xFF)) as u8);
                ecx = (ecx & !0xFF) | (((self.m.r8(esp.wrapping_add(0x1A)) as u32)) & 0xFF);
                self.m.w8(esp.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x239), (((ecx >> 8) & 0xFF)) as u8);
                self.m.w8(esp.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x23A), ((ecx & 0xFF)) as u8);
                ecx = (self.m.r16(ebp.wrapping_add(0x70A)) as u32);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = (((edi & 0xFFFF)) & 0xFFFF);
                if (fl_a as u16 as i16) >= (fl_b as u16 as i16) { pc = 0x57A617; continue; }
                pc = 0x57A600;
                continue;
            }
            0x57A600 => {
                edx = (((ecx & 0xFFFF) as u16 as i16 as i32) as u32);
                eax = (self.m.r8(edx.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(0x608)) as u32);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w16(ebp.wrapping_add(0x70A), ((ecx & 0xFFFF)) as u16);
                pc = 0x57A5D0;
                continue;
            }
            0x57A617 => {
                { let v = 0x100; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x3C);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A628);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x57A628); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A520, 0x57A628);
                { let v = 0x100; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x148);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A63C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x57A63C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A520, 0x57A63C);
                edx = self.m.r32(esp.wrapping_add(0x38));
                esi = 0;
                fl_a = 0; fl_b = 0;
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x57A683; continue; }
                pc = 0x57A64B;
                continue;
            }
            0x57A64B => {
                edi = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x57A650;
                continue;
            }
            0x57A650 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x57A673; continue; }
                pc = 0x57A656;
                continue;
            }
            0x57A656 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57A660;
                continue;
            }
            0x57A660 => {
                eax = (self.m.r8(eax.wrapping_add(edx.wrapping_mul(1))) as u32);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w8(esp.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x38), (1) as u8);
                eax = (ecx & 0xFFFF);
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57A660; continue; }
                pc = 0x57A673;
                continue;
            }
            0x57A673 => {
                let addo = self.m.r32(esp.wrapping_add(0x1C));
                edx = edx.wrapping_add(self.m.r32(esp.wrapping_add(0x1C)));
                fl_a = edx; fl_b = addo;
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                ecx = (esi & 0xFFFF);
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x10));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57A650; continue; }
                pc = 0x57A683;
                continue;
            }
            0x57A683 => {
                self.m.w8(esp.wrapping_add(0x138), (0) as u8);
                ecx = 1;
                eax = 0;
                fl_a = 0; fl_b = 0;
                edx = 0xFF;
                pc = 0x57A697;
                continue;
            }
            0x57A697 => {
                fl_a = (((self.m.r8(esp.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x39)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x57A6A8; continue; }
                pc = 0x57A69E;
                continue;
            }
            0x57A69E => {
                self.m.w8(esp.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x139), ((ecx & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                pc = 0x57A6A8;
                continue;
            }
            0x57A6A8 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x57A697; continue; }
                pc = 0x57A6B0;
                continue;
            }
            0x57A6B0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x30);
                let addo = 0xFFFF;
                ecx = ecx.wrapping_add(0xFFFF);
                fl_a = ecx; fl_b = addo;
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x38), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A6C9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3b76(&mut r) { self.gen_bt.push(0x57A6C9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A520, 0x57A6C9);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                esi = esp.wrapping_add(0x39);
                edi = esp.wrapping_add(0x23B);
                self.m.w32(esp.wrapping_add(0x18), (0xFF));
                pc = 0x57A6E0;
                continue;
            }
            0x57A6E0 => {
                fl_a = (((self.m.r8(esi) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x57A6F3; continue; }
                pc = 0x57A6E5;
                continue;
            }
            0x57A6E5 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A6F0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3b76(&mut r) { self.gen_bt.push(0x57A6F0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A520, 0x57A6F0);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x57A6F3;
                continue;
            }
            0x57A6F3 => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 3;
                edi = edi.wrapping_add(3);
                fl_a = edi; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x18)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x18), v); }
                if fl_a != fl_b { pc = 0x57A6E0; continue; }
                pc = 0x57A700;
                continue;
            }
            0x57A700 => {
                esi = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x57A704;
                continue;
            }
            0x57A704 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x1C);
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A713);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3b76(&mut r) { self.gen_bt.push(0x57A713); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A520, 0x57A713);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x28);
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A722);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3b76(&mut r) { self.gen_bt.push(0x57A722); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A520, 0x57A722);
                let addo = 0x20;
                esp = esp.wrapping_add(0x20);
                fl_a = esp; fl_b = addo;
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x57A794; continue; }
                pc = 0x57A729;
                continue;
            }
            0x57A729 => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A733);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57A733); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A520, 0x57A733);
                ebp = self.m.r32(esp.wrapping_add(0x24));
                esi = 0;
                fl_a = 0; fl_b = 0;
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = esi;
                edi = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x57A789; continue; }
                pc = 0x57A744;
                continue;
            }
            0x57A744 => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x57A76C; continue; }
                pc = 0x57A74E;
                continue;
            }
            0x57A74E => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57A750;
                continue;
            }
            0x57A750 => {
                edx = (self.m.r8(eax.wrapping_add(ebp.wrapping_mul(1))) as u32);
                edx = (edx & !0xFF) | (((self.m.r8(esp.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x138)) as u32)) & 0xFF);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w8(eax.wrapping_add(edi.wrapping_mul(1)), ((edx & 0xFF)) as u8);
                edx = self.m.r32(esp.wrapping_add(0x14));
                eax = (ecx & 0xFFFF);
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57A750; continue; }
                pc = 0x57A76C;
                continue;
            }
            0x57A76C => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A776);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3b76(&mut r) { self.gen_bt.push(0x57A776); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A520, 0x57A776);
                let addo = self.m.r32(esp.wrapping_add(0x2C));
                ebp = ebp.wrapping_add(self.m.r32(esp.wrapping_add(0x2C)));
                fl_a = ebp; fl_b = addo;
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                eax = (esi & 0xFFFF);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x10));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57A744; continue; }
                pc = 0x57A789;
                continue;
            }
            0x57A789 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A78F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x57A78F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A520, 0x57A78F);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x57A7D5;
                continue;
            }
            0x57A794 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x57A7D5; continue; }
                pc = 0x57A79C;
                continue;
            }
            0x57A79C => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57A7A0;
                continue;
            }
            0x57A7A0 => {
                eax = self.m.r32(esp.wrapping_add(0x34));
                ecx = ecx.wrapping_mul(esi);
                eax = eax.wrapping_mul(self.m.r32(esp.wrapping_add(0x14)));
                let addo = self.m.r32(esp.wrapping_add(0x20));
                ecx = ecx.wrapping_add(self.m.r32(esp.wrapping_add(0x20)));
                fl_a = ecx; fl_b = addo;
                let addo = 7;
                eax = eax.wrapping_add(7);
                fl_a = eax; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A7C6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3b76(&mut r) { self.gen_bt.push(0x57A7C6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A520, 0x57A7C6);
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                ecx = (edi & 0xFFFF);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x10));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57A7A0; continue; }
                pc = 0x57A7D5;
                continue;
            }
            0x57A7D5 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A7DB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3792(&mut r) { self.gen_bt.push(0x57A7DB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A520, 0x57A7DB);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A7E1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3eb5(&mut r) { self.gen_bt.push(0x57A7E1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A520, 0x57A7E1);
                esi = eax;
                eax = self.m.r32(esp.wrapping_add(0x38));
                ecx = esi;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x40), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A7FB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d38a4(&mut r) { self.gen_bt.push(0x57A7FB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A520, 0x57A7FB);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x48);
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A80A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3b76(&mut r) { self.gen_bt.push(0x57A80A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A520, 0x57A80A);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A810);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3792(&mut r) { self.gen_bt.push(0x57A810); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A520, 0x57A810);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A819);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d38a4(&mut r) { self.gen_bt.push(0x57A819); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A520, 0x57A819);
                let addo = 0x34;
                esp = esp.wrapping_add(0x34);
                fl_a = esp; fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x528;
                esp = esp.wrapping_add(0x528);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x57a830 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57a830(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57A830, 0);
        let mut pc = 0x57A830u32;
        loop {
            match pc {
            0x57A830 => {
                fl_a = esp; fl_b = 0x100;
                esp = esp.wrapping_sub(0x100);
                fl_a = self.m.r32(esp.wrapping_add(0x104)); fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                ebp = self.m.r32(esi.wrapping_add(0x18));
                eax = self.m.r32(esi.wrapping_add(0xC));
                ebx = self.m.r32(esi.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esi.wrapping_add(0x14));
                if fl_a == fl_b { pc = 0x57A8D2; continue; }
                pc = 0x57A856;
                continue;
            }
            0x57A856 => {
                { let v = 0x100; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x14);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A867);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x57A867); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A830, 0x57A867);
                esi = self.m.r32(esi.wrapping_add(8));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebp & ebp; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x57A89F; continue; }
                pc = 0x57A873;
                continue;
            }
            0x57A873 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x57A893; continue; }
                pc = 0x57A879;
                continue;
            }
            0x57A879 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57A880;
                continue;
            }
            0x57A880 => {
                eax = (self.m.r8(eax.wrapping_add(esi.wrapping_mul(1))) as u32);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w8(esp.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x10), (1) as u8);
                eax = (ecx & 0xFFFF);
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57A880; continue; }
                pc = 0x57A893;
                continue;
            }
            0x57A893 => {
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                ecx = (edx & 0xFFFF);
                let addo = ebx;
                esi = esi.wrapping_add(ebx);
                fl_a = esi; fl_b = addo;
                fl_a = ecx; fl_b = ebp;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57A873; continue; }
                pc = 0x57A89F;
                continue;
            }
            0x57A89F => {
                eax = 0x10;
                ecx = esp.wrapping_add(0x11);
                edx = 0xFF;
                pc = 0x57A8B0;
                continue;
            }
            0x57A8B0 => {
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x57A8B8; continue; }
                pc = 0x57A8B5;
                continue;
            }
            0x57A8B5 => {
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                pc = 0x57A8B8;
                continue;
            }
            0x57A8B8 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x57A8B0; continue; }
                pc = 0x57A8C0;
                continue;
            }
            0x57A8C0 => {
                edi = edi.wrapping_mul(ebp);
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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
            0x57A8D2 => {
                eax = eax.wrapping_mul(edi);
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
                eax = eax.wrapping_mul(ebp);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0xE;
                eax = eax.wrapping_add(0xE);
                fl_a = eax; fl_b = addo;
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

    /// WA 0x57a900 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57a900(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57A900, 0);
        let mut pc = 0x57A900u32;
        loop {
            match pc {
            0x57A900 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60A5C8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                eax = self.m.r32(esp.wrapping_add(0x20));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x64EE58; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x10), (0x66B86C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A930);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3271(&mut r) { self.gen_bt.push(0x57A930); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A900, 0x57A930);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0xC), (eax));
                edx = self.m.r32(esp.wrapping_add(0x20));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0xC);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x24), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A950);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f5f80(&mut r) { self.gen_bt.push(0x57A950); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A900, 0x57A950);
                esi = eax;
                eax = self.m.r32(esp.wrapping_add(0xC));
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(8), (0x66B86C));
                if fl_a == 0 { pc = 0x57A96B; continue; }
                pc = 0x57A962;
                continue;
            }
            0x57A962 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A968);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d399b(&mut r) { self.gen_bt.push(0x57A968); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A900, 0x57A968);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x57A96B;
                continue;
            }
            0x57A96B => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                eax = esi;
                esi = self.m.r32(esp);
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

    /// WA 0x57a980 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57a980(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57A980, 0);
        let mut pc = 0x57A980u32;
        loop {
            match pc {
            0x57A900 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60A5C8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                eax = self.m.r32(esp.wrapping_add(0x20));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x64EE58; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x10), (0x66B86C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A930);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3271(&mut r) { self.gen_bt.push(0x57A930); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A980, 0x57A930);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0xC), (eax));
                edx = self.m.r32(esp.wrapping_add(0x20));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0xC);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x24), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A950);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f5f80(&mut r) { self.gen_bt.push(0x57A950); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A980, 0x57A950);
                esi = eax;
                eax = self.m.r32(esp.wrapping_add(0xC));
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(8), (0x66B86C));
                if fl_a == 0 { pc = 0x57A96B; continue; }
                pc = 0x57A962;
                continue;
            }
            0x57A962 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A968);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d399b(&mut r) { self.gen_bt.push(0x57A968); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A980, 0x57A968);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x57A96B;
                continue;
            }
            0x57A96B => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                eax = esi;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x57A980 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0xC));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edi.wrapping_add(0xC)); fl_b = ebp;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x57A9A0; continue; }
                pc = 0x57A98E;
                continue;
            }
            0x57A98E => {
                self.m.w8(ebx, (1) as u8);
                eax = self.m.r32(edi.wrapping_add(0x10));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esp.wrapping_add(8), (eax));
                pc = 0x57A900;
                continue;
            }
            0x57A9A0 => {
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A9A7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57A9A7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A980, 0x57A9A7);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57A9B5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x57A9B5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A980, 0x57A9B5);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = esi; fl_b = ebp;
                if fl_a == fl_b { pc = 0x57A9F6; continue; }
                pc = 0x57A9BC;
                continue;
            }
            0x57A9BC => {
                eax = self.m.r32(edi);
                edx = self.m.r32(edi.wrapping_add(0x10));
                ecx = self.m.r32(edi.wrapping_add(4));
                self.m.w32(esi.wrapping_add(0xC), (8));
                self.m.w32(esi.wrapping_add(0x14), (eax));
                self.m.w32(esi.wrapping_add(0x18), (ecx));
                self.m.w32(esi.wrapping_add(0x10), (eax));
                self.m.w32(esi.wrapping_add(8), (edx));
                self.m.w32(esi.wrapping_add(0x1C), (ebp));
                self.m.w32(esi.wrapping_add(0x20), (ebp));
                self.m.w32(esi.wrapping_add(0x24), (eax));
                self.m.w32(esi.wrapping_add(0x28), (ecx));
                self.m.w32(esi.wrapping_add(4), (1));
                self.m.w32(esi, (0x664144));
                self.m.w32(esp.wrapping_add(0x14), (esi));
                pc = 0x57A9FA;
                continue;
            }
            0x57A9F6 => {
                self.m.w32(esp.wrapping_add(0x14), (ebp));
                pc = 0x57A9FA;
                continue;
            }
            0x57A9FA => {
                { let v = 0x100; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57AA06);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x57AA06); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A980, 0x57AA06);
                esi = self.m.r32(esp.wrapping_add(0x1C));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57AA14);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5411a0(&mut r) { self.gen_bt.push(0x57AA14); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A980, 0x57AA14);
                ebp = 1;
                fl_a = self.m.r32(edi.wrapping_add(8)); fl_b = ebp;
                if fl_a < fl_b { pc = 0x57AA55; continue; }
                pc = 0x57AA1E;
                continue;
            }
            0x57AA1E => {
                self.m.w8(esp.wrapping_add(0x13), (0) as u8);
                pc = 0x57AA23;
                continue;
            }
            0x57AA23 => {
                edx = self.m.r32(edi.wrapping_add(0xC));
                ecx = (ecx & !0xFF) | (((self.m.r8(edx.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(2)) as u32)) & 0xFF);
                eax = edx.wrapping_add(ebp.wrapping_mul(4));
                edx = (edx & !0xFF) | (((self.m.r8(eax.wrapping_add(1)) as u32)) & 0xFF);
                eax = (eax & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                self.m.w8(esp.wrapping_add(0x10), ((ecx & 0xFF)) as u8);
                self.m.w8(esp.wrapping_add(0x11), ((edx & 0xFF)) as u8);
                self.m.w8(esp.wrapping_add(0x12), ((eax & 0xFF)) as u8);
                ecx = self.m.r32(esp.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57AA4A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5412b0(&mut r) { self.gen_bt.push(0x57AA4A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57A980, 0x57AA4A);
                self.m.w8(ebx.wrapping_add(ebp.wrapping_mul(1)), ((eax & 0xFF)) as u8);
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = ebp; fl_b = self.m.r32(edi.wrapping_add(8));
                if fl_a <= fl_b { pc = 0x57AA23; continue; }
                pc = 0x57AA55;
                continue;
            }
            0x57AA55 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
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

    /// WA 0x57aa60 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57aa60(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57AA60, 0);
        let mut pc = 0x57AA60u32;
        loop {
            match pc {
            0x57AA60 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(0x24);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x57aa70 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57aa70(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57AA70, 0);
        let mut pc = 0x57AA70u32;
        loop {
            match pc {
            0x57AA70 => {
                eax = self.m.r32(ecx.wrapping_add(0x914));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x57aa80 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57aa80(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57AA80, 0);
        let mut pc = 0x57AA80u32;
        loop {
            match pc {
            0x57AA80 => {
                eax = self.m.r32(ecx.wrapping_add(0x910));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x57aa90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57aa90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57AA90, 0);
        let mut pc = 0x57AA90u32;
        loop {
            match pc {
            0x57AA90 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                ecx = self.m.r32(esi.wrapping_add(0x91C));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x20));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57AAA0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57AAA0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57AA90, 0x57AAA0);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x57AAAC; continue; }
                pc = 0x57AAA4;
                continue;
            }
            0x57AAA4 => {
                eax = self.m.r32(esi.wrapping_add(0x91C));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x57AAAC => {
                eax = self.m.r32(esi.wrapping_add(0x910));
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

    /// WA 0x57aac0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57aac0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57AAC0, 0);
        let mut pc = 0x57AAC0u32;
        loop {
            match pc {
            0x57AAC0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60A0A0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                edx = self.m.r32(esp.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x24));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x14));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x20));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x28));
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                let addo = 0xA;
                esi = esi.wrapping_add(0xA);
                fl_a = esi; fl_b = addo;
                self.m.w32(ebx.wrapping_add(8), (esi));
                esi = self.m.r32(esp.wrapping_add(0x2C));
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 5;
                ecx = ecx.wrapping_add(5);
                fl_a = ecx; fl_b = addo;
                let addo = 5;
                eax = eax.wrapping_add(5);
                fl_a = eax; fl_b = addo;
                let addo = 0xA;
                esi = esi.wrapping_add(0xA);
                fl_a = esi; fl_b = addo;
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebx.wrapping_add(0xC), (esi));
                self.m.w32(ebx.wrapping_add(0x10), (ecx));
                self.m.w32(ebx.wrapping_add(0x14), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57AB18);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57AB18); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57AAC0, 0x57AB18);
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57AB24);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x57AB24); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57AAC0, 0x57AB24);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x34), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (0));
                if fl_a == 0 { pc = 0x57AB50; continue; }
                pc = 0x57AB37;
                continue;
            }
            0x57AB37 => {
                eax = self.m.r32(ebx.wrapping_add(8));
                edi = self.m.r32(ebx.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57AB48);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x57AB48); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57AAC0, 0x57AB48);
                self.m.w32(esi, (0x664118));
                pc = 0x57AB52;
                continue;
            }
            0x57AB50 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57AB52;
                continue;
            }
            0x57AB52 => {
                self.m.w32(esp.wrapping_add(0x18), (0xFFFFFFFF));
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebx, (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57AB63);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57AB63); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57AAC0, 0x57AB63);
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57AB6F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x57AB6F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57AAC0, 0x57AB6F);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x34), (esi));
                fl_a = esi & esi; fl_b = 0;
                ecx = 1;
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                if fl_a == 0 { pc = 0x57AB97; continue; }
                pc = 0x57AB83;
                continue;
            }
            0x57AB83 => {
                eax = self.m.r32(ebx.wrapping_add(8));
                edi = self.m.r32(ebx.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57AB8F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x57AB8F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57AAC0, 0x57AB8F);
                self.m.w32(esi, (0x664118));
                pc = 0x57AB99;
                continue;
            }
            0x57AB97 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57AB99;
                continue;
            }
            0x57AB99 => {
                fl_a = ebp; fl_b = self.m.r32(esp.wrapping_add(0x30));
                self.m.w32(esp.wrapping_add(0x18), (0xFFFFFFFF));
                self.m.w32(ebx.wrapping_add(4), (esi));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x57AC0C; continue; }
                pc = 0x57ABAA;
                continue;
            }
            0x57ABAA => {
                eax = 5;
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                self.m.w32(esp.wrapping_add(0x34), (eax));
                pc = 0x57ABB5;
                continue;
            }
            0x57ABB5 => {
                edi = self.m.r32(esp.wrapping_add(0x24));
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x2C));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x57AC03; continue; }
                pc = 0x57ABBF;
                continue;
            }
            0x57ABBF => {
                eax = 5;
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                self.m.w32(esp.wrapping_add(0x28), (eax));
                pc = 0x57ABD0;
                continue;
            }
            0x57ABD0 => {
                eax = self.m.r32(ebx);
                ecx = self.m.r32(esp.wrapping_add(0x38));
                esi = self.m.r32(eax);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x10));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x14;
                esi = esi.wrapping_add(0x14);
                fl_a = esi; fl_b = addo;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57ABE4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57ABE4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57AAC0, 0x57ABE4);
                ecx = self.m.r32(esp.wrapping_add(0x34));
                edx = self.m.r32(esp.wrapping_add(0x28));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ecx.wrapping_add(ebp.wrapping_mul(1));
                ecx = self.m.r32(ebx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi);
                let addo = edi;
                edx = edx.wrapping_add(edi);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57ABFA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57ABFA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57AAC0, 0x57ABFA);
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x2C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57ABD0; continue; }
                pc = 0x57AC03;
                continue;
            }
            0x57AC03 => {
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = ebp; fl_b = self.m.r32(esp.wrapping_add(0x30));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57ABB5; continue; }
                pc = 0x57AC0C;
                continue;
            }
            0x57AC0C => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebx.wrapping_add(0xC)); fl_b = edi;
                self.m.w32(esp.wrapping_add(0x30), (edi));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x57AC91; continue; }
                pc = 0x57AC17;
                continue;
            }
            0x57AC17 => {
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebx.wrapping_add(8)); fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x57AC85; continue; }
                pc = 0x57AC1E;
                continue;
            }
            0x57AC1E => {
                pc = 0x57AC20;
                continue;
            }
            0x57AC20 => {
                ecx = self.m.r32(ebx);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57AC2B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57AC2B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57AAC0, 0x57AC2B);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x57AC7D; continue; }
                pc = 0x57AC2F;
                continue;
            }
            0x57AC2F => {
                self.m.w32(esp.wrapping_add(0x2C), (0xFFFFFFFB));
                pc = 0x57AC40;
                continue;
            }
            0x57AC40 => {
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                esi = 0xFFFFFFFB;
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                pc = 0x57AC50;
                continue;
            }
            0x57AC50 => {
                ecx = self.m.r32(ebx.wrapping_add(4));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x14));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(ebp.wrapping_mul(1));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57AC61);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57AC61); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57AAC0, 0x57AC61);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = 5;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x57AC50; continue; }
                pc = 0x57AC69;
                continue;
            }
            0x57AC69 => {
                eax = self.m.r32(esp.wrapping_add(0x2C));
                edi = self.m.r32(esp.wrapping_add(0x30));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 5;
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x57AC40; continue; }
                pc = 0x57AC7D;
                continue;
            }
            0x57AC7D => {
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = ebp; fl_b = self.m.r32(ebx.wrapping_add(8));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57AC20; continue; }
                pc = 0x57AC85;
                continue;
            }
            0x57AC85 => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(ebx.wrapping_add(0xC));
                self.m.w32(esp.wrapping_add(0x30), (edi));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57AC17; continue; }
                pc = 0x57AC91;
                continue;
            }
            0x57AC91 => {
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
                esp = esp.wrapping_add(0x20);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x57acb0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57acb0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57ACB0, 0);
        let mut pc = 0x57ACB0u32;
        loop {
            match pc {
            0x57ACB0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60AB24; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x11C;
                esp = esp.wrapping_sub(0x11C);
                eax = self.m.r32(esp.wrapping_add(0x130));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x134));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x160));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_add(4), (eax));
                ecx = self.m.r32(esp.wrapping_add(0x148));
                self.m.w32(esp.wrapping_add(0x134), (0));
                self.m.w32(ebp, (0x66B208));
                self.m.w32(ebp.wrapping_add(0x904), (1));
                self.m.w32(ebp.wrapping_add(0x900), (ecx));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57AD19);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57AD19); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57ACB0, 0x57AD19);
                ecx = ebp.wrapping_add(0xA24);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp.wrapping_add(0x924);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x160));
                ebx = ebp.wrapping_add(0x910);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_add(0x914);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x16C));
                edi = ebp.wrapping_add(0x908);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x17C));
                ecx = esp.wrapping_add(0x3C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_add(0xCC), (eax));
                eax = self.m.r32(esp.wrapping_add(0x178));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57AD6E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_575bc0(&mut r) { self.gen_bt.push(0x57AD6E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57ACB0, 0x57AD6E);
                ecx = self.m.r32(ebx);
                edx = self.m.r32(ecx.wrapping_add(0x14));
                eax = self.m.r32(ebp.wrapping_add(4));
                self.m.w32(eax.wrapping_add(0x77C0), (edx));
                ecx = self.m.r32(ecx.wrapping_add(0x18));
                self.m.w32(eax.wrapping_add(0x77C4), (ecx));
                eax = self.m.r32(ebp.wrapping_add(4));
                edx = self.m.r32(eax.wrapping_add(0x77C4));
                edx = edx.wrapping_mul(self.m.r32(eax.wrapping_add(0x77C0)));
                self.m.w32(eax.wrapping_add(0x77C8), (edx));
                ebx = self.m.r32(ebp.wrapping_add(4));
                eax = self.m.r32(ebx.wrapping_add(0x77C4));
                ecx = 0x64;
                fl_a = ecx; fl_b = self.m.r32(esi);
                ecx = ecx.wrapping_sub(self.m.r32(esi));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ecx.wrapping_mul(eax);
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = self.m.r32(ebx.wrapping_add(0x77C4));
                ecx = self.m.r32(edi);
                fl_c = (((edx as i32) >> (5 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (5 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                esi = edx;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebx.wrapping_add(0x77C0));
                fl_c = (esi >> (31 - 1)) & 1;
                esi = (esi >> (0x1F & 31));
                fl_a = esi; fl_b = 0;
                let addo = edx;
                esi = esi.wrapping_add(edx);
                fl_a = esi; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57ADD8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f66e0(&mut r) { self.gen_bt.push(0x57ADD8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57ACB0, 0x57ADD8);
                eax = self.m.r32(ebp.wrapping_add(4));
                ecx = self.m.r32(eax.wrapping_add(0x77C4));
                eax = self.m.r32(eax.wrapping_add(0x77C0));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebp.wrapping_add(0x914));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57ADF8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f66e0(&mut r) { self.gen_bt.push(0x57ADF8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57ACB0, 0x57ADF8);
                eax = self.m.r32(ebp.wrapping_add(4));
                edx = self.m.r32(eax.wrapping_add(0x77C4));
                eax = self.m.r32(eax.wrapping_add(0x77C0));
                ecx = self.m.r32(ebp.wrapping_add(0x910));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57AE16);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f66e0(&mut r) { self.gen_bt.push(0x57AE16); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57ACB0, 0x57AE16);
                edi = self.m.r32(esp.wrapping_add(0x148));
                eax = self.m.r32(edi);
                edx = self.m.r32(eax.wrapping_add(0x5C));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57AE29);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57AE29); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57ACB0, 0x57AE29);
                eax = self.m.r32(esp.wrapping_add(0x160));
                ecx = self.m.r32(eax);
                { let v = 0x1BC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_add(0x8EC), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57AE42);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57AE42); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57ACB0, 0x57AE42);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x19C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57AE53);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x57AE53); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57ACB0, 0x57AE53);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = esi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x57AE6E; continue; }
                pc = 0x57AE5A;
                continue;
            }
            0x57AE5A => {
                self.m.w32(esi.wrapping_add(0x194), (ebx));
                self.m.w32(esi, (0x66B280));
                self.m.w32(esi.wrapping_add(0x198), (ebx));
                pc = 0x57AE70;
                continue;
            }
            0x57AE6E => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57AE70;
                continue;
            }
            0x57AE70 => {
                { let v = 0x64EE58; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x66B1B8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_add(0xB38), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57AE85);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3271(&mut r) { self.gen_bt.push(0x57AE85); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57ACB0, 0x57AE85);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = ebx;
                self.m.w32(esi.wrapping_add(0x198), (eax));
                if fl_a == fl_b { pc = 0x57AE9D; continue; }
                pc = 0x57AE92;
                continue;
            }
            0x57AE92 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57AE99);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5663e0(&mut r) { self.gen_bt.push(0x57AE99); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57ACB0, 0x57AE99);
                fl_a = eax; fl_b = ebx;
                if fl_a != fl_b { pc = 0x57AEDF; continue; }
                pc = 0x57AE9D;
                continue;
            }
            0x57AE9D => {
                eax = ebp.wrapping_add(0xA24);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x28);
                { let v = 0x66B1CC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57AEB3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x57AEB3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57ACB0, 0x57AEB3);
                esi = self.m.r32(ebp.wrapping_add(0xB38));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                eax = esp.wrapping_add(0x24);
                { let v = 0x64EE58; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57AECB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3271(&mut r) { self.gen_bt.push(0x57AECB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57ACB0, 0x57AECB);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = ebx;
                self.m.w32(esi.wrapping_add(0x198), (eax));
                if fl_a == fl_b { pc = 0x57AEDF; continue; }
                pc = 0x57AED8;
                continue;
            }
            0x57AED8 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57AEDF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5663e0(&mut r) { self.gen_bt.push(0x57AEDF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57ACB0, 0x57AEDF);
                pc = 0x57AEDF;
                continue;
            }
            0x57AEDF => {
                eax = ebp.wrapping_add(0x924);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x28);
                { let v = 0x66B130; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57AEF5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x57AEF5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57ACB0, 0x57AEF5);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = 0x1BC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57AF02);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57AF02); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57ACB0, 0x57AF02);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x19C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57AF13);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x57AF13); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57ACB0, 0x57AF13);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = esi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x57AF2E; continue; }
                pc = 0x57AF1A;
                continue;
            }
            0x57AF1A => {
                self.m.w32(esi.wrapping_add(0x194), (ebx));
                self.m.w32(esi, (0x66B280));
                self.m.w32(esi.wrapping_add(0x198), (ebx));
                pc = 0x57AF30;
                continue;
            }
            0x57AF2E => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57AF30;
                continue;
            }
            0x57AF30 => {
                edx = esp.wrapping_add(0x24);
                { let v = 0x64EE58; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_add(0xB34), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57AF45);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3271(&mut r) { self.gen_bt.push(0x57AF45); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57ACB0, 0x57AF45);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = ebx;
                self.m.w32(esi.wrapping_add(0x198), (eax));
                if fl_a == fl_b { pc = 0x57AF59; continue; }
                pc = 0x57AF52;
                continue;
            }
            0x57AF52 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57AF59);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5663e0(&mut r) { self.gen_bt.push(0x57AF59); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57ACB0, 0x57AF59);
                pc = 0x57AF59;
                continue;
            }
            0x57AF59 => {
                fl_a = self.m.r32(esp.wrapping_add(0x20)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x57AFF8; continue; }
                pc = 0x57AF63;
                continue;
            }
            0x57AF63 => {
                eax = self.m.r32(ebp.wrapping_add(0xCC));
                fl_a = (((self.m.r16(eax.wrapping_add(0x606)) as u32)) & 0xFFFF); fl_b = ((0x40) & 0xFFFF);
                if (fl_a as u16 as i16) <= (fl_b as u16 as i16) { pc = 0x57AFF8; continue; }
                pc = 0x57AF77;
                continue;
            }
            0x57AF77 => {
                ecx = self.m.r32(esp.wrapping_add(0x150));
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(ecx, ((ebx & 0xFF)) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57AF87);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57AF87); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57ACB0, 0x57AF87);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57AF95);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x57AF95); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57ACB0, 0x57AF95);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x18), (esi));
                fl_a = esi; fl_b = ebx;
                self.m.w8(esp.wrapping_add(0x134), (1) as u8);
                if fl_a == fl_b { pc = 0x57AFCB; continue; }
                pc = 0x57AFA8;
                continue;
            }
            0x57AFA8 => {
                { let v = 0x100; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 8;
                edi = 0x100;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57AFBC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x57AFBC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57ACB0, 0x57AFBC);
                edi = self.m.r32(esp.wrapping_add(0x148));
                self.m.w32(esi, (0x664144));
                pc = 0x57AFCD;
                continue;
            }
            0x57AFCB => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57AFCD;
                continue;
            }
            0x57AFCD => {
                self.m.w8(esp.wrapping_add(0x134), (0) as u8);
                eax = self.m.r32(ebp.wrapping_add(4));
                self.m.w32(ebp.wrapping_add(0x90C), (esi));
                edx = self.m.r32(eax.wrapping_add(0x7324));
                self.m.w32(ebp.wrapping_add(0x8F0), (edx));
                eax = self.m.r32(eax.wrapping_add(0x7358));
                self.m.w32(ebp.wrapping_add(0x8F4), (eax));
                pc = 0x57B05E;
                continue;
            }
            0x57AFF8 => {
                ecx = self.m.r32(esp.wrapping_add(0x150));
                self.m.w8(ecx, (1) as u8);
                edx = self.m.r32(ebp.wrapping_add(0xCC));
                ecx = self.m.r32(ebp.wrapping_add(0xB34));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x654D34;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B019);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6300(&mut r) { self.gen_bt.push(0x57B019); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57ACB0, 0x57B019);
                ecx = self.m.r32(ebp.wrapping_add(0xB34));
                self.m.w32(ebp.wrapping_add(0x90C), (eax));
                eax = self.m.r32(ebp.wrapping_add(0xCC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x66B158;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B036);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6300(&mut r) { self.gen_bt.push(0x57B036); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57ACB0, 0x57B036);
                esi = eax;
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x10));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x80; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B047);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57B047); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57ACB0, 0x57B047);
                self.m.w32(ebp.wrapping_add(0x8F0), (eax));
                self.m.w32(ebp.wrapping_add(0x8F4), (ebx));
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B05E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57B05E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57ACB0, 0x57B05E);
                pc = 0x57B05E;
                continue;
            }
            0x57B05E => {
                eax = self.m.r32(ebp.wrapping_add(4));
                fl_a = self.m.r32(eax.wrapping_add(0x2C)); fl_b = ebx;
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x57B32C; continue; }
                pc = 0x57B06C;
                continue;
            }
            0x57B06C => {
                ecx = self.m.r32(eax.wrapping_add(0x24));
                eax = self.m.r32(esp.wrapping_add(0x158));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0xFFFFFFFF;
                edx = (edx & !0xFF) | ((((fl_a as i32) < (fl_b as i32)) as u32) & 0xFF);
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                eax = eax & 0xFFFFFFFA;
                fl_a = eax; fl_b = 0;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                ebx = eax;
                self.m.w32(esp.wrapping_add(0x20), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B099);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57B099); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57ACB0, 0x57B099);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B0A8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x57B0A8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57ACB0, 0x57B0A8);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x18), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w8(esp.wrapping_add(0x134), (2) as u8);
                if fl_a == 0 { pc = 0x57B0DD; continue; }
                pc = 0x57B0BB;
                continue;
            }
            0x57B0BB => {
                eax = self.m.r32(ebp.wrapping_add(4));
                edi = self.m.r32(eax.wrapping_add(0x77C4));
                eax = self.m.r32(eax.wrapping_add(0x77C0));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 8;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B0D5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x57B0D5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57ACB0, 0x57B0D5);
                self.m.w32(esi, (0x664144));
                pc = 0x57B0DF;
                continue;
            }
            0x57B0DD => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57B0DF;
                continue;
            }
            0x57B0DF => {
                self.m.w8(esp.wrapping_add(0x134), (0) as u8);
                ecx = self.m.r32(ebp.wrapping_add(4));
                eax = self.m.r32(ebp.wrapping_add(0x910));
                self.m.w32(ebp.wrapping_add(0x91C), (esi));
                edi = self.m.r32(esi.wrapping_add(8));
                eax = self.m.r32(eax.wrapping_add(8));
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0x77C8)); fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x57B129; continue; }
                pc = 0x57B106;
                continue;
            }
            0x57B106 => {
                fl_a = edi; fl_b = eax;
                edi = edi.wrapping_sub(eax);
                pc = 0x57B108;
                continue;
            }
            0x57B108 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                edx = (edx & !0xFF) | (((ecx & 0xFF)) & 0xFF);
                fl_a = 0; fl_b = (((edx & 0xFF)) & 0xFF);
                edx = (edx & !0xFF) | ((0u32.wrapping_sub((edx & 0xFF))) & 0xFF);
                edx = (edx & !0xFF) | ((if fl_a < fl_b { 0xFFFF_FFFF } else { 0 }) & 0xFF);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                edx = edx & ebx;
                fl_a = edx; fl_b = 0;
                let addo = (((ecx & 0xFF)) & 0xFF);
                edx = (edx & !0xFF) | (((edx & 0xFF).wrapping_add((ecx & 0xFF))) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = addo;
                self.m.w8(edi.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(1), ((edx & 0xFF)) as u8);
                ecx = self.m.r32(ebp.wrapping_add(4));
                fl_a = esi; fl_b = self.m.r32(ecx.wrapping_add(0x77C8));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57B108; continue; }
                pc = 0x57B129;
                continue;
            }
            0x57B129 => {
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B130);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57B130); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57ACB0, 0x57B130);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B13F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x57B13F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57ACB0, 0x57B13F);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x18), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w8(esp.wrapping_add(0x134), (3) as u8);
                if fl_a == 0 { pc = 0x57B16E; continue; }
                pc = 0x57B152;
                continue;
            }
            0x57B152 => {
                { let v = 0x100; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 8;
                edi = 0x100;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B166);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x57B166); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57ACB0, 0x57B166);
                self.m.w32(esi, (0x664144));
                pc = 0x57B170;
                continue;
            }
            0x57B16E => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57B170;
                continue;
            }
            0x57B170 => {
                self.m.w8(esp.wrapping_add(0x134), (0) as u8);
                edx = self.m.r32(ebp.wrapping_add(4));
                eax = self.m.r32(ebp.wrapping_add(0x90C));
                self.m.w32(ebp.wrapping_add(0x920), (esi));
                edx = (edx & !0xFF) | (((self.m.r8(edx.wrapping_add(0x7E2E)) as u32)) & 0xFF);
                ecx = self.m.r32(esi.wrapping_add(8));
                eax = self.m.r32(eax.wrapping_add(8));
                fl_a = 0; fl_b = (((edx & 0xFF)) & 0xFF);
                edx = (edx & !0xFF) | ((0u32.wrapping_sub((edx & 0xFF))) & 0xFF);
                edx = (edx & !0xFF) | ((if fl_a < fl_b { 0xFFFF_FFFF } else { 0 }) & 0xFF);
                edi = ecx;
                esi = ecx.wrapping_add(2);
                self.m.w32(esp.wrapping_add(0x18), (0x4000));
                edx = edx & 0xFB;
                fl_a = edx; fl_b = 0;
                fl_a = edi; fl_b = eax;
                edi = edi.wrapping_sub(eax);
                pc = 0x57B1B0;
                continue;
            }
            0x57B1B0 => {
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x57B1BA; continue; }
                pc = 0x57B1B5;
                continue;
            }
            0x57B1B5 => {
                ecx = (edx & 0xFF);
                pc = 0x57B1D9;
                continue;
            }
            0x57B1BA => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                self.m.w8(esp.wrapping_add(0x17), ((ecx & 0xFF)) as u8);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = ((0xFF) & 0xFF);
                ecx = (ecx & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = ((1) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_sub(1)) & 0xFF);
                ecx = ecx & ebx;
                fl_a = ecx; fl_b = 0;
                ebx = (self.m.r8(esp.wrapping_add(0x17)) as u32);
                ecx = (ecx & 0xFF);
                let addo = ebx;
                ecx = ecx.wrapping_add(ebx);
                fl_a = ecx; fl_b = addo;
                ebx = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x57B1D9;
                continue;
            }
            0x57B1D9 => {
                self.m.w8(eax.wrapping_add(edi.wrapping_mul(1)), ((ecx & 0xFF)) as u8);
                fl_a = (((self.m.r8(eax.wrapping_add(1)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x57B1E7; continue; }
                pc = 0x57B1E2;
                continue;
            }
            0x57B1E2 => {
                ecx = (edx & 0xFF);
                pc = 0x57B207;
                continue;
            }
            0x57B1E7 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax.wrapping_add(1)) as u32)) & 0xFF);
                self.m.w8(esp.wrapping_add(0x17), ((ecx & 0xFF)) as u8);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = ((0xFF) & 0xFF);
                ecx = (ecx & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = ((1) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_sub(1)) & 0xFF);
                ecx = ecx & ebx;
                fl_a = ecx; fl_b = 0;
                ebx = (self.m.r8(esp.wrapping_add(0x17)) as u32);
                ecx = (ecx & 0xFF);
                let addo = ebx;
                ecx = ecx.wrapping_add(ebx);
                fl_a = ecx; fl_b = addo;
                ebx = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x57B207;
                continue;
            }
            0x57B207 => {
                self.m.w8(esi.wrapping_sub(1), ((ecx & 0xFF)) as u8);
                fl_a = (((self.m.r8(eax.wrapping_add(2)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x57B215; continue; }
                pc = 0x57B210;
                continue;
            }
            0x57B210 => {
                ecx = (edx & 0xFF);
                pc = 0x57B235;
                continue;
            }
            0x57B215 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax.wrapping_add(2)) as u32)) & 0xFF);
                self.m.w8(esp.wrapping_add(0x17), ((ecx & 0xFF)) as u8);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = ((0xFF) & 0xFF);
                ecx = (ecx & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = ((1) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_sub(1)) & 0xFF);
                ecx = ecx & ebx;
                fl_a = ecx; fl_b = 0;
                ebx = (self.m.r8(esp.wrapping_add(0x17)) as u32);
                ecx = (ecx & 0xFF);
                let addo = ebx;
                ecx = ecx.wrapping_add(ebx);
                fl_a = ecx; fl_b = addo;
                ebx = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x57B235;
                continue;
            }
            0x57B235 => {
                self.m.w8(esi, ((ecx & 0xFF)) as u8);
                fl_a = (((self.m.r8(eax.wrapping_add(3)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x57B242; continue; }
                pc = 0x57B23D;
                continue;
            }
            0x57B23D => {
                ecx = (edx & 0xFF);
                pc = 0x57B262;
                continue;
            }
            0x57B242 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax.wrapping_add(3)) as u32)) & 0xFF);
                self.m.w8(esp.wrapping_add(0x17), ((ecx & 0xFF)) as u8);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = ((0xFF) & 0xFF);
                ecx = (ecx & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = ((1) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_sub(1)) & 0xFF);
                ecx = ecx & ebx;
                fl_a = ecx; fl_b = 0;
                ebx = (self.m.r8(esp.wrapping_add(0x17)) as u32);
                ecx = (ecx & 0xFF);
                let addo = ebx;
                ecx = ecx.wrapping_add(ebx);
                fl_a = ecx; fl_b = addo;
                ebx = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x57B262;
                continue;
            }
            0x57B262 => {
                self.m.w8(esi.wrapping_add(1), ((ecx & 0xFF)) as u8);
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x18)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x18), v); }
                if fl_a != fl_b { pc = 0x57B1B0; continue; }
                pc = 0x57B276;
                continue;
            }
            0x57B276 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x8F4)); fl_b = 0;
                edi = self.m.r32(esp.wrapping_add(0x148));
                if fl_a != fl_b { pc = 0x57B294; continue; }
                pc = 0x57B286;
                continue;
            }
            0x57B286 => {
                edx = self.m.r32(ebp.wrapping_add(0x8F0));
                let addo = ebx;
                edx = edx.wrapping_add(ebx);
                fl_a = edx; fl_b = addo;
                self.m.w32(ebp.wrapping_add(0x8F4), (edx));
                pc = 0x57B294;
                continue;
            }
            0x57B294 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57B296;
                continue;
            }
            0x57B296 => {
                edx = self.m.r32(edi);
                eax = self.m.r32(edx.wrapping_add(0x5C));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B2A2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57B2A2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57ACB0, 0x57B2A2);
                eax = self.m.r32(ebp.wrapping_add(0x910));
                ecx = self.m.r32(ebp.wrapping_add(0x914));
                edx = self.m.r32(edi);
                edx = self.m.r32(edx.wrapping_add(0x98));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B2BE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57B2BE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57ACB0, 0x57B2BE);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B2C4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57d040(&mut r) { self.gen_bt.push(0x57B2C4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57ACB0, 0x57B2C4);
                esi = self.m.r32(esp.wrapping_add(0x144));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B2D1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57bd20(&mut r) { self.gen_bt.push(0x57B2D1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57ACB0, 0x57B2D1);
                eax = self.m.r32(ebp.wrapping_add(4));
                self.m.w32(ebp.wrapping_add(0x918), (ebx));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD9B0)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x57B43A; continue; }
                pc = 0x57B2EA;
                continue;
            }
            0x57B2EA => {
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B2F1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57B2F1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57ACB0, 0x57B2F1);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B2FF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x57B2FF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57ACB0, 0x57B2FF);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x18), (esi));
                fl_a = esi; fl_b = ebx;
                self.m.w8(esp.wrapping_add(0x134), (4) as u8);
                if fl_a == fl_b { pc = 0x57B42A; continue; }
                pc = 0x57B316;
                continue;
            }
            0x57B316 => {
                edi = self.m.r32(ebp.wrapping_add(0x914));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B321);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f8030(&mut r) { self.gen_bt.push(0x57B321); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57ACB0, 0x57B321);
                self.m.w32(esi, (0x664118));
                pc = 0x57B42C;
                continue;
            }
            0x57B32C => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B331);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57B331); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57ACB0, 0x57B331);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B33F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x57B33F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57ACB0, 0x57B33F);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = esi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x57B374; continue; }
                pc = 0x57B346;
                continue;
            }
            0x57B346 => {
                self.m.w32(esi.wrapping_add(0xC), (8));
                self.m.w32(esi.wrapping_add(0x14), (ebx));
                self.m.w32(esi.wrapping_add(0x18), (ebx));
                self.m.w32(esi.wrapping_add(0x10), (ebx));
                self.m.w32(esi.wrapping_add(8), (ebx));
                self.m.w32(esi.wrapping_add(0x1C), (ebx));
                self.m.w32(esi.wrapping_add(0x20), (ebx));
                self.m.w32(esi.wrapping_add(0x24), (ebx));
                self.m.w32(esi.wrapping_add(0x28), (ebx));
                self.m.w32(esi.wrapping_add(4), (1));
                self.m.w32(esi, (0x66B1DC));
                pc = 0x57B376;
                continue;
            }
            0x57B374 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57B376;
                continue;
            }
            0x57B376 => {
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_add(0x91C), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B383);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57B383); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57ACB0, 0x57B383);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B391);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x57B391); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57ACB0, 0x57B391);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = esi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x57B3C6; continue; }
                pc = 0x57B398;
                continue;
            }
            0x57B398 => {
                self.m.w32(esi.wrapping_add(0xC), (8));
                self.m.w32(esi.wrapping_add(0x14), (ebx));
                self.m.w32(esi.wrapping_add(0x18), (ebx));
                self.m.w32(esi.wrapping_add(0x10), (ebx));
                self.m.w32(esi.wrapping_add(8), (ebx));
                self.m.w32(esi.wrapping_add(0x1C), (ebx));
                self.m.w32(esi.wrapping_add(0x20), (ebx));
                self.m.w32(esi.wrapping_add(0x24), (ebx));
                self.m.w32(esi.wrapping_add(0x28), (ebx));
                self.m.w32(esi.wrapping_add(4), (1));
                self.m.w32(esi, (0x66B1DC));
                pc = 0x57B3C8;
                continue;
            }
            0x57B3C6 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57B3C8;
                continue;
            }
            0x57B3C8 => {
                eax = self.m.r32(ebp.wrapping_add(4));
                self.m.w32(ebp.wrapping_add(0x920), (esi));
                fl_a = (((self.m.r8(eax.wrapping_add(0x7E2F)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x57B296; continue; }
                pc = 0x57B3DE;
                continue;
            }
            0x57B3DE => {
                eax = self.m.r32(ebp.wrapping_add(0x90C));
                eax = self.m.r32(eax.wrapping_add(8));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                esi = 0x4000;
                pc = 0x57B3EF;
                continue;
            }
            0x57B3EF => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax.wrapping_sub(1)) as u32)) & 0xFF);
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x57B3F8; continue; }
                pc = 0x57B3F6;
                continue;
            }
            0x57B3F6 => {
                ecx = (ecx & !0xFF) | ((0xFB) & 0xFF);
                pc = 0x57B3F8;
                continue;
            }
            0x57B3F8 => {
                self.m.w8(eax.wrapping_sub(1), ((ecx & 0xFF)) as u8);
                ecx = (ecx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x57B403; continue; }
                pc = 0x57B401;
                continue;
            }
            0x57B401 => {
                ecx = (ecx & !0xFF) | ((0xFB) & 0xFF);
                pc = 0x57B403;
                continue;
            }
            0x57B403 => {
                self.m.w8(eax, ((ecx & 0xFF)) as u8);
                ecx = (ecx & !0xFF) | (((self.m.r8(eax.wrapping_add(1)) as u32)) & 0xFF);
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x57B40E; continue; }
                pc = 0x57B40C;
                continue;
            }
            0x57B40C => {
                ecx = (ecx & !0xFF) | ((0xFB) & 0xFF);
                pc = 0x57B40E;
                continue;
            }
            0x57B40E => {
                self.m.w8(eax.wrapping_add(1), ((ecx & 0xFF)) as u8);
                ecx = (ecx & !0xFF) | (((self.m.r8(eax.wrapping_add(2)) as u32)) & 0xFF);
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x57B41A; continue; }
                pc = 0x57B418;
                continue;
            }
            0x57B418 => {
                ecx = (ecx & !0xFF) | ((0xFB) & 0xFF);
                pc = 0x57B41A;
                continue;
            }
            0x57B41A => {
                self.m.w8(eax.wrapping_add(2), ((ecx & 0xFF)) as u8);
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                fl_a = esi; fl_b = 1;
                esi = esi.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x57B3EF; continue; }
                pc = 0x57B425;
                continue;
            }
            0x57B425 => {
                pc = 0x57B296;
                continue;
            }
            0x57B42A => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57B42C;
                continue;
            }
            0x57B42C => {
                self.m.w8(esp.wrapping_add(0x134), (0) as u8);
                self.m.w32(ebp.wrapping_add(0x918), (esi));
                pc = 0x57B43A;
                continue;
            }
            0x57B43A => {
                eax = self.m.r32(ebp.wrapping_add(0x910));
                edx = self.m.r32(eax.wrapping_add(0x18));
                edi = self.m.r32(eax.wrapping_add(0x14));
                { let v = 0x60020; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                self.m.w32(ebp.wrapping_add(0x8E8), (0x60000));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B45E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57B45E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57ACB0, 0x57B45E);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x60000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B46F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x57B46F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57ACB0, 0x57B46F);
                eax = self.m.r32(esp.wrapping_add(0x24));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = 0xBC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_add(0x8E0), (esi));
                self.m.w32(ebp.wrapping_add(0x8E4), (ebx));
                self.m.w32(ebp.wrapping_add(0x8DC), (ebx));
                self.m.w32(ebp.wrapping_add(0x8F8), (ebx));
                self.m.w32(ebp.wrapping_add(0x8FC), (ebx));
                self.m.w32(ebp.wrapping_add(0x8D4), (ebx));
                self.m.w8(ebp.wrapping_add(0x8D8), (0) as u8);
                self.m.w32(ebp.wrapping_add(0xB24), (ebx));
                self.m.w32(ebp.wrapping_add(0xB28), (ebx));
                self.m.w32(ebp.wrapping_add(0xB2C), (edi));
                self.m.w32(ebp.wrapping_add(0xB30), (eax));
                self.m.w32(ebp.wrapping_add(0xB3C), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B4C9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57B4C9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57ACB0, 0x57B4C9);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x9C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B4DA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x57B4DA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57ACB0, 0x57B4DA);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = esi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x57B50E; continue; }
                pc = 0x57B4E1;
                continue;
            }
            0x57B4E1 => {
                eax = self.m.r32(ebp.wrapping_add(0x914));
                self.m.w32(esi, (0x66B268));
                self.m.w32(esi.wrapping_add(4), (ebx));
                self.m.w32(esi.wrapping_add(8), (1));
                self.m.w32(esi.wrapping_add(0x14), (ebx));
                self.m.w32(esi.wrapping_add(0x18), (ebx));
                ecx = self.m.r32(eax.wrapping_add(0x14));
                self.m.w32(esi.wrapping_add(0xC), (ecx));
                edx = self.m.r32(eax.wrapping_add(0x18));
                self.m.w32(esi.wrapping_add(0x10), (edx));
                self.m.w32(esi.wrapping_add(0x1C), (eax));
                pc = 0x57B510;
                continue;
            }
            0x57B50E => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57B510;
                continue;
            }
            0x57B510 => {
                ecx = self.m.r32(esp.wrapping_add(0x12C));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp.wrapping_add(0xC8), (esi));
                self.m.w32(ebp.wrapping_add(0xB40), (ebx));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x128;
                esp = esp.wrapping_add(0x128);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x30);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x57b540 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57b540(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57B540, 0);
        let mut pc = 0x57B540u32;
        loop {
            match pc {
            0x57B540 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B548);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57b820(&mut r) { self.gen_bt.push(0x57B548); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B540, 0x57B548);
                fl_a = (((self.m.r8(esp.wrapping_add(8)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x57B558; continue; }
                pc = 0x57B54F;
                continue;
            }
            0x57B54F => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B555);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x57B555); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B540, 0x57B555);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x57B558;
                continue;
            }
            0x57B558 => {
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

    /// WA 0x57b560 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57b560(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57B560, 0);
        let mut pc = 0x57B560u32;
        loop {
            match pc {
            0x57B560 => {
                eax = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60A5A8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x14));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B584);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57B584); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B560, 0x57B584);
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = 0;
                fl_a = 0; fl_b = 0;
                esi = eax;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B591);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x57B591); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B560, 0x57B591);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x20), (esi));
                fl_a = esi; fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x18), (ebp));
                if fl_a == fl_b { pc = 0x57B5B3; continue; }
                pc = 0x57B5A0;
                continue;
            }
            0x57B5A0 => {
                edi = self.m.r32(ebx.wrapping_add(0x914));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B5AB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f8030(&mut r) { self.gen_bt.push(0x57B5AB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B560, 0x57B5AB);
                self.m.w32(esi, (0x664118));
                pc = 0x57B5B5;
                continue;
            }
            0x57B5B3 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57B5B5;
                continue;
            }
            0x57B5B5 => {
                self.m.w32(esp.wrapping_add(0x18), (0xFFFFFFFF));
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebx.wrapping_add(0x914), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B5CA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57B5CA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B560, 0x57B5CA);
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B5D5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x57B5D5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B560, 0x57B5D5);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x20), (esi));
                fl_a = esi; fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x18), (1));
                if fl_a == fl_b { pc = 0x57B5FB; continue; }
                pc = 0x57B5E8;
                continue;
            }
            0x57B5E8 => {
                edi = self.m.r32(ebx.wrapping_add(0x910));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B5F3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f8030(&mut r) { self.gen_bt.push(0x57B5F3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B560, 0x57B5F3);
                self.m.w32(esi, (0x664144));
                pc = 0x57B5FD;
                continue;
            }
            0x57B5FB => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57B5FD;
                continue;
            }
            0x57B5FD => {
                self.m.w32(esp.wrapping_add(0x18), (0xFFFFFFFF));
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebx.wrapping_add(0x910), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B612);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57B612); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B560, 0x57B612);
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B61D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x57B61D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B560, 0x57B61D);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x20), (esi));
                fl_a = esi; fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x18), (2));
                if fl_a == fl_b { pc = 0x57B643; continue; }
                pc = 0x57B630;
                continue;
            }
            0x57B630 => {
                edi = self.m.r32(ebx.wrapping_add(0x908));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B63B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f8030(&mut r) { self.gen_bt.push(0x57B63B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B560, 0x57B63B);
                self.m.w32(esi, (0x664118));
                pc = 0x57B645;
                continue;
            }
            0x57B643 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57B645;
                continue;
            }
            0x57B645 => {
                self.m.w32(esp.wrapping_add(0x18), (0xFFFFFFFF));
                { let v = 0xBC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebx.wrapping_add(0x908), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B65D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57B65D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B560, 0x57B65D);
                { let v = 0x9C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B66B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x57B66B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B560, 0x57B66B);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = esi; fl_b = ebp;
                if fl_a == fl_b { pc = 0x57B69F; continue; }
                pc = 0x57B672;
                continue;
            }
            0x57B672 => {
                eax = self.m.r32(ebx.wrapping_add(0x914));
                self.m.w32(esi, (0x66B268));
                self.m.w32(esi.wrapping_add(4), (ebp));
                self.m.w32(esi.wrapping_add(8), (1));
                self.m.w32(esi.wrapping_add(0x14), (ebp));
                self.m.w32(esi.wrapping_add(0x18), (ebp));
                ecx = self.m.r32(eax.wrapping_add(0x14));
                self.m.w32(esi.wrapping_add(0xC), (ecx));
                edx = self.m.r32(eax.wrapping_add(0x18));
                self.m.w32(esi.wrapping_add(0x10), (edx));
                self.m.w32(esi.wrapping_add(0x1C), (eax));
                pc = 0x57B6A1;
                continue;
            }
            0x57B69F => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57B6A1;
                continue;
            }
            0x57B6A1 => {
                eax = self.m.r32(ebx.wrapping_add(4));
                self.m.w32(ebx.wrapping_add(0xC8), (esi));
                self.m.w32(eax.wrapping_add(0x468), (esi));
                ecx = self.m.r32(ebx.wrapping_add(4));
                eax = self.m.r32(ecx.wrapping_add(0x54C));
                edx = self.m.r32(eax.wrapping_add(0x38));
                ecx = self.m.r32(eax.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x464));
                self.m.w32(eax.wrapping_add(0xDC), (edx));
                eax = self.m.r32(ebx.wrapping_add(4));
                fl_a = self.m.r32(eax.wrapping_add(0x2C)); fl_b = ebp;
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x57B763; continue; }
                pc = 0x57B6DA;
                continue;
            }
            0x57B6DA => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B6DF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57B6DF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B560, 0x57B6DF);
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B6EA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x57B6EA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B560, 0x57B6EA);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x20), (esi));
                fl_a = esi; fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x18), (3));
                if fl_a == fl_b { pc = 0x57B710; continue; }
                pc = 0x57B6FD;
                continue;
            }
            0x57B6FD => {
                edi = self.m.r32(ebx.wrapping_add(0x91C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B708);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f8030(&mut r) { self.gen_bt.push(0x57B708); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B560, 0x57B708);
                self.m.w32(esi, (0x664144));
                pc = 0x57B712;
                continue;
            }
            0x57B710 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57B712;
                continue;
            }
            0x57B712 => {
                self.m.w32(esp.wrapping_add(0x18), (0xFFFFFFFF));
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebx.wrapping_add(0x91C), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B727);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57B727); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B560, 0x57B727);
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B732);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x57B732); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B560, 0x57B732);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x20), (esi));
                fl_a = esi; fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x18), (4));
                if fl_a == fl_b { pc = 0x57B758; continue; }
                pc = 0x57B745;
                continue;
            }
            0x57B745 => {
                edi = self.m.r32(ebx.wrapping_add(0x920));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B750);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f8030(&mut r) { self.gen_bt.push(0x57B750); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B560, 0x57B750);
                self.m.w32(esi, (0x664144));
                ebp = esi;
                pc = 0x57B758;
                continue;
            }
            0x57B758 => {
                self.m.w32(ebx.wrapping_add(0x920), (ebp));
                pc = 0x57B7FC;
                continue;
            }
            0x57B763 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B768);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57B768); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B560, 0x57B768);
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B773);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x57B773); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B560, 0x57B773);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = esi; fl_b = ebp;
                edi = 8;
                if fl_a == fl_b { pc = 0x57B7A9; continue; }
                pc = 0x57B77F;
                continue;
            }
            0x57B77F => {
                self.m.w32(esi.wrapping_add(0xC), (edi));
                self.m.w32(esi.wrapping_add(0x14), (ebp));
                self.m.w32(esi.wrapping_add(0x18), (ebp));
                self.m.w32(esi.wrapping_add(0x10), (ebp));
                self.m.w32(esi.wrapping_add(8), (ebp));
                self.m.w32(esi.wrapping_add(0x1C), (ebp));
                self.m.w32(esi.wrapping_add(0x20), (ebp));
                self.m.w32(esi.wrapping_add(0x24), (ebp));
                self.m.w32(esi.wrapping_add(0x28), (ebp));
                self.m.w32(esi.wrapping_add(4), (1));
                self.m.w32(esi, (0x66B1DC));
                pc = 0x57B7AB;
                continue;
            }
            0x57B7A9 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57B7AB;
                continue;
            }
            0x57B7AB => {
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebx.wrapping_add(0x91C), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B7B8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57B7B8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B560, 0x57B7B8);
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B7C3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x57B7C3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B560, 0x57B7C3);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = esi; fl_b = ebp;
                if fl_a == fl_b { pc = 0x57B7F4; continue; }
                pc = 0x57B7CA;
                continue;
            }
            0x57B7CA => {
                self.m.w32(esi.wrapping_add(0xC), (edi));
                self.m.w32(esi.wrapping_add(0x14), (ebp));
                self.m.w32(esi.wrapping_add(0x18), (ebp));
                self.m.w32(esi.wrapping_add(0x10), (ebp));
                self.m.w32(esi.wrapping_add(8), (ebp));
                self.m.w32(esi.wrapping_add(0x1C), (ebp));
                self.m.w32(esi.wrapping_add(0x20), (ebp));
                self.m.w32(esi.wrapping_add(0x24), (ebp));
                self.m.w32(esi.wrapping_add(0x28), (ebp));
                self.m.w32(esi.wrapping_add(4), (1));
                self.m.w32(esi, (0x66B1DC));
                pc = 0x57B7F6;
                continue;
            }
            0x57B7F4 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57B7F6;
                continue;
            }
            0x57B7F6 => {
                self.m.w32(ebx.wrapping_add(0x920), (esi));
                pc = 0x57B7FC;
                continue;
            }
            0x57B7FC => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebx.wrapping_add(0xB40), (1));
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

    /// WA 0x57b820 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57b820(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57B820, 0);
        let mut pc = 0x57B820u32;
        loop {
            match pc {
            0x57B820 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60A078; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                self.m.w32(esp.wrapping_add(4), (esi));
                self.m.w32(esi, (0x66B208));
                self.m.w32(esp.wrapping_add(0x10), (0));
                fl_a = self.m.r32(esi.wrapping_add(0xB40)); fl_b = 0;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57B93A; continue; }
                pc = 0x57B858;
                continue;
            }
            0x57B858 => {
                ecx = self.m.r32(esi.wrapping_add(0x914));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x57B86B; continue; }
                pc = 0x57B862;
                continue;
            }
            0x57B862 => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B86B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57B86B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B820, 0x57B86B);
                pc = 0x57B86B;
                continue;
            }
            0x57B86B => {
                ecx = self.m.r32(esi.wrapping_add(0x910));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x57B87E; continue; }
                pc = 0x57B875;
                continue;
            }
            0x57B875 => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B87E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57B87E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B820, 0x57B87E);
                pc = 0x57B87E;
                continue;
            }
            0x57B87E => {
                ecx = self.m.r32(esi.wrapping_add(0x91C));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x57B891; continue; }
                pc = 0x57B888;
                continue;
            }
            0x57B888 => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B891);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57B891); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B820, 0x57B891);
                pc = 0x57B891;
                continue;
            }
            0x57B891 => {
                ecx = self.m.r32(esi.wrapping_add(0x920));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x57B8A4; continue; }
                pc = 0x57B89B;
                continue;
            }
            0x57B89B => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B8A4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57B8A4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B820, 0x57B8A4);
                pc = 0x57B8A4;
                continue;
            }
            0x57B8A4 => {
                ecx = self.m.r32(esi.wrapping_add(0x908));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x57B8B7; continue; }
                pc = 0x57B8AE;
                continue;
            }
            0x57B8AE => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B8B7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57B8B7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B820, 0x57B8B7);
                pc = 0x57B8B7;
                continue;
            }
            0x57B8B7 => {
                ecx = self.m.r32(esi.wrapping_add(0xC8));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x57B8C9; continue; }
                pc = 0x57B8C1;
                continue;
            }
            0x57B8C1 => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B8C9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57B8C9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B820, 0x57B8C9);
                pc = 0x57B8C9;
                continue;
            }
            0x57B8C9 => {
                fl_a = self.m.r32(esi.wrapping_add(0xB40)); fl_b = 0;
                if fl_a != fl_b { pc = 0x57B93A; continue; }
                pc = 0x57B8D2;
                continue;
            }
            0x57B8D2 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B8D8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57cfe0(&mut r) { self.gen_bt.push(0x57B8D8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B820, 0x57B8D8);
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B8DF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57c2b0(&mut r) { self.gen_bt.push(0x57B8DF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B820, 0x57B8DF);
                ecx = self.m.r32(esi.wrapping_add(0xB34));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x57B8F2; continue; }
                pc = 0x57B8E9;
                continue;
            }
            0x57B8E9 => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B8F2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57B8F2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B820, 0x57B8F2);
                pc = 0x57B8F2;
                continue;
            }
            0x57B8F2 => {
                ecx = self.m.r32(esi.wrapping_add(0xB38));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x57B905; continue; }
                pc = 0x57B8FC;
                continue;
            }
            0x57B8FC => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B905);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57B905); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B820, 0x57B905);
                pc = 0x57B905;
                continue;
            }
            0x57B905 => {
                ecx = self.m.r32(esi.wrapping_add(0x90C));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x57B918; continue; }
                pc = 0x57B90F;
                continue;
            }
            0x57B90F => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B918);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57B918); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B820, 0x57B918);
                pc = 0x57B918;
                continue;
            }
            0x57B918 => {
                ecx = self.m.r32(esi.wrapping_add(0x918));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x57B92B; continue; }
                pc = 0x57B922;
                continue;
            }
            0x57B922 => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B92B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57B92B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B820, 0x57B92B);
                pc = 0x57B92B;
                continue;
            }
            0x57B92B => {
                eax = self.m.r32(esi.wrapping_add(0x8E0));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B937);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x57B937); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B820, 0x57B937);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x57B93A;
                continue;
            }
            0x57B93A => {
                ecx = self.m.r32(esp.wrapping_add(8));
                self.m.w32(esi, (0x667BA0));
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

    /// WA 0x57b950 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57b950(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57B950, 0);
        let mut pc = 0x57B950u32;
        loop {
            match pc {
            0x57B950 => {
                eax = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60AADB; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x970;
                esp = esp.wrapping_sub(0x970);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = ecx;
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(ebp.wrapping_add(0x8D8)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x57BCDC; continue; }
                pc = 0x57B97D;
                continue;
            }
            0x57B97D => {
                eax = self.m.r32(ebp);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(ebp.wrapping_add(0x8D8), ((ebx & 0xFF)) as u8);
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B98C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57B98C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B950, 0x57B98C);
                ecx = self.m.r32(ebp.wrapping_add(0x910));
                fl_a = ecx; fl_b = ebx;
                esi = ebp.wrapping_add(0x910);
                if fl_a == fl_b { pc = 0x57B9A5; continue; }
                pc = 0x57B99C;
                continue;
            }
            0x57B99C => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B9A5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57B9A5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B950, 0x57B9A5);
                pc = 0x57B9A5;
                continue;
            }
            0x57B9A5 => {
                ecx = self.m.r32(ebp.wrapping_add(0x914));
                fl_a = ecx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x57B9B8; continue; }
                pc = 0x57B9AF;
                continue;
            }
            0x57B9AF => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B9B8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57B9B8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B950, 0x57B9B8);
                pc = 0x57B9B8;
                continue;
            }
            0x57B9B8 => {
                ecx = self.m.r32(ebp.wrapping_add(0x908));
                fl_a = ecx; fl_b = ebx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebp.wrapping_add(0x908);
                if fl_a == fl_b { pc = 0x57B9D2; continue; }
                pc = 0x57B9C9;
                continue;
            }
            0x57B9C9 => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B9D2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57B9D2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B950, 0x57B9D2);
                pc = 0x57B9D2;
                continue;
            }
            0x57B9D2 => {
                ecx = self.m.r32(ebp.wrapping_add(0x91C));
                fl_a = ecx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x57B9E5; continue; }
                pc = 0x57B9DC;
                continue;
            }
            0x57B9DC => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B9E5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57B9E5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B950, 0x57B9E5);
                pc = 0x57B9E5;
                continue;
            }
            0x57B9E5 => {
                ecx = self.m.r32(ebp.wrapping_add(0xC8));
                fl_a = ecx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x57B9F7; continue; }
                pc = 0x57B9EF;
                continue;
            }
            0x57B9EF => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57B9F7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57B9F7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B950, 0x57B9F7);
                pc = 0x57B9F7;
                continue;
            }
            0x57B9F7 => {
                eax = self.m.r32(ebp.wrapping_add(4));
                ecx = ebp.wrapping_add(0xA24);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp.wrapping_add(0x924);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_add(0x914);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x34);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x34);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = eax.wrapping_add(0x7780);
                ecx = esp.wrapping_add(0x30);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebp.wrapping_add(0xCC));
                ecx = eax.wrapping_add(0x777C);
                eax = self.m.r32(eax.wrapping_add(0x24));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0xDAAC;
                eax = eax.wrapping_add(0xDAAC);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57BA43);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_575bc0(&mut r) { self.gen_bt.push(0x57BA43); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B950, 0x57BA43);
                ecx = self.m.r32(esi);
                edx = self.m.r32(ecx.wrapping_add(0x14));
                eax = self.m.r32(ebp.wrapping_add(4));
                self.m.w32(eax.wrapping_add(0x77C0), (edx));
                ecx = self.m.r32(ecx.wrapping_add(0x18));
                self.m.w32(eax.wrapping_add(0x77C4), (ecx));
                eax = self.m.r32(ebp.wrapping_add(4));
                edx = self.m.r32(eax.wrapping_add(0x77C4));
                edx = edx.wrapping_mul(self.m.r32(eax.wrapping_add(0x77C0)));
                self.m.w32(eax.wrapping_add(0x77C8), (edx));
                edi = self.m.r32(ebp.wrapping_add(4));
                eax = self.m.r32(edi.wrapping_add(0x77C4));
                ecx = 0x64;
                fl_a = ecx; fl_b = self.m.r32(edi.wrapping_add(0x7780));
                ecx = ecx.wrapping_sub(self.m.r32(edi.wrapping_add(0x7780)));
                ecx = ecx.wrapping_mul(eax);
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (5 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (5 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                esi = edx;
                fl_c = (esi >> (31 - 1)) & 1;
                esi = (esi >> (0x1F & 31));
                fl_a = esi; fl_b = 0;
                let addo = edx;
                esi = esi.wrapping_add(edx);
                fl_a = esi; fl_b = addo;
                if (fl_a as i32) >= 0 { pc = 0x57BAAB; continue; }
                pc = 0x57BA9A;
                continue;
            }
            0x57BA9A => {
                eax = self.m.r32(edi.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x17A;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57BAAB; continue; }
                pc = 0x57BAA9;
                continue;
            }
            0x57BAA9 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57BAAB;
                continue;
            }
            0x57BAAB => {
                eax = self.m.r32(edi.wrapping_add(0x77C4));
                ecx = self.m.r32(ebp.wrapping_add(0x908));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi.wrapping_add(0x77C0));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57BAC6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f66e0(&mut r) { self.gen_bt.push(0x57BAC6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B950, 0x57BAC6);
                eax = self.m.r32(ebp.wrapping_add(4));
                ecx = self.m.r32(eax.wrapping_add(0x77C4));
                eax = self.m.r32(eax.wrapping_add(0x77C0));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebp.wrapping_add(0x914));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57BAE4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f66e0(&mut r) { self.gen_bt.push(0x57BAE4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B950, 0x57BAE4);
                eax = self.m.r32(ebp.wrapping_add(4));
                edx = self.m.r32(eax.wrapping_add(0x77C4));
                eax = self.m.r32(eax.wrapping_add(0x77C0));
                ecx = self.m.r32(ebp.wrapping_add(0x910));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57BB02);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f66e0(&mut r) { self.gen_bt.push(0x57BB02); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B950, 0x57BB02);
                eax = self.m.r32(ebp.wrapping_add(4));
                fl_a = self.m.r32(eax.wrapping_add(0x2C)); fl_b = ebx;
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x57BBC8; continue; }
                pc = 0x57BB10;
                continue;
            }
            0x57BB10 => {
                eax = self.m.r32(eax.wrapping_add(0x24));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0xFFFFFFFF;
                eax = 0xFFFFFFFB;
                ecx = (ecx & !0xFF) | ((((fl_a as i32) < (fl_b as i32)) as u32) & 0xFF);
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                self.m.w32(esp.wrapping_add(0x14), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57BB2F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57BB2F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B950, 0x57BB2F);
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57BB3A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x57BB3A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B950, 0x57BB3A);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x18), (esi));
                fl_a = esi; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x988), (ebx));
                if fl_a == fl_b { pc = 0x57BB6E; continue; }
                pc = 0x57BB4C;
                continue;
            }
            0x57BB4C => {
                eax = self.m.r32(ebp.wrapping_add(4));
                edi = self.m.r32(eax.wrapping_add(0x77C4));
                eax = self.m.r32(eax.wrapping_add(0x77C0));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 8;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57BB66);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x57BB66); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B950, 0x57BB66);
                self.m.w32(esi, (0x664144));
                pc = 0x57BB70;
                continue;
            }
            0x57BB6E => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57BB70;
                continue;
            }
            0x57BB70 => {
                self.m.w32(esp.wrapping_add(0x988), (0xFFFFFFFF));
                ecx = self.m.r32(ebp.wrapping_add(4));
                edx = self.m.r32(ebp.wrapping_add(0x910));
                self.m.w32(ebp.wrapping_add(0x91C), (esi));
                edi = self.m.r32(esi.wrapping_add(8));
                eax = self.m.r32(edx.wrapping_add(8));
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0x77C8)); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x57BC61; continue; }
                pc = 0x57BB9E;
                continue;
            }
            0x57BB9E => {
                fl_a = edi; fl_b = eax;
                edi = edi.wrapping_sub(eax);
                pc = 0x57BBA0;
                continue;
            }
            0x57BBA0 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                edx = (edx & !0xFF) | (((ecx & 0xFF)) & 0xFF);
                fl_a = 0; fl_b = (((edx & 0xFF)) & 0xFF);
                edx = (edx & !0xFF) | ((0u32.wrapping_sub((edx & 0xFF))) & 0xFF);
                edx = (edx & !0xFF) | ((if fl_a < fl_b { 0xFFFF_FFFF } else { 0 }) & 0xFF);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                edx = edx & self.m.r32(esp.wrapping_add(0x10));
                fl_a = edx; fl_b = 0;
                let addo = (((ecx & 0xFF)) & 0xFF);
                edx = (edx & !0xFF) | (((edx & 0xFF).wrapping_add((ecx & 0xFF))) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = addo;
                self.m.w8(edi.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(1), ((edx & 0xFF)) as u8);
                ecx = self.m.r32(ebp.wrapping_add(4));
                fl_a = esi; fl_b = self.m.r32(ecx.wrapping_add(0x77C8));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57BBA0; continue; }
                pc = 0x57BBC3;
                continue;
            }
            0x57BBC3 => {
                pc = 0x57BC61;
                continue;
            }
            0x57BBC8 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57BBCD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57BBCD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B950, 0x57BBCD);
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57BBD8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x57BBD8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B950, 0x57BBD8);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = esi; fl_b = ebx;
                edi = 8;
                if fl_a == fl_b { pc = 0x57BC0E; continue; }
                pc = 0x57BBE4;
                continue;
            }
            0x57BBE4 => {
                self.m.w32(esi.wrapping_add(0xC), (edi));
                self.m.w32(esi.wrapping_add(0x14), (ebx));
                self.m.w32(esi.wrapping_add(0x18), (ebx));
                self.m.w32(esi.wrapping_add(0x10), (ebx));
                self.m.w32(esi.wrapping_add(8), (ebx));
                self.m.w32(esi.wrapping_add(0x1C), (ebx));
                self.m.w32(esi.wrapping_add(0x20), (ebx));
                self.m.w32(esi.wrapping_add(0x24), (ebx));
                self.m.w32(esi.wrapping_add(0x28), (ebx));
                self.m.w32(esi.wrapping_add(4), (1));
                self.m.w32(esi, (0x66B1DC));
                pc = 0x57BC10;
                continue;
            }
            0x57BC0E => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57BC10;
                continue;
            }
            0x57BC10 => {
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_add(0x91C), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57BC1D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57BC1D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B950, 0x57BC1D);
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57BC28);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x57BC28); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B950, 0x57BC28);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = esi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x57BC59; continue; }
                pc = 0x57BC2F;
                continue;
            }
            0x57BC2F => {
                self.m.w32(esi.wrapping_add(0xC), (edi));
                self.m.w32(esi.wrapping_add(0x14), (ebx));
                self.m.w32(esi.wrapping_add(0x18), (ebx));
                self.m.w32(esi.wrapping_add(0x10), (ebx));
                self.m.w32(esi.wrapping_add(8), (ebx));
                self.m.w32(esi.wrapping_add(0x1C), (ebx));
                self.m.w32(esi.wrapping_add(0x20), (ebx));
                self.m.w32(esi.wrapping_add(0x24), (ebx));
                self.m.w32(esi.wrapping_add(0x28), (ebx));
                self.m.w32(esi.wrapping_add(4), (1));
                self.m.w32(esi, (0x66B1DC));
                pc = 0x57BC5B;
                continue;
            }
            0x57BC59 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57BC5B;
                continue;
            }
            0x57BC5B => {
                self.m.w32(ebp.wrapping_add(0x920), (esi));
                pc = 0x57BC61;
                continue;
            }
            0x57BC61 => {
                eax = self.m.r32(ebp.wrapping_add(0x910));
                ecx = self.m.r32(ebp.wrapping_add(0x900));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x98));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0x914));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0x904));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57BC86);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57BC86); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B950, 0x57BC86);
                { let v = 0xBC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57BC90);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57BC90); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B950, 0x57BC90);
                { let v = 0x9C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57BC9E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x57BC9E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57B950, 0x57BC9E);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = esi; fl_b = ebx;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == fl_b { pc = 0x57BCD3; continue; }
                pc = 0x57BCA6;
                continue;
            }
            0x57BCA6 => {
                eax = self.m.r32(ebp.wrapping_add(0x914));
                self.m.w32(esi, (0x66B268));
                self.m.w32(esi.wrapping_add(4), (ebx));
                self.m.w32(esi.wrapping_add(8), (1));
                self.m.w32(esi.wrapping_add(0x14), (ebx));
                self.m.w32(esi.wrapping_add(0x18), (ebx));
                ecx = self.m.r32(eax.wrapping_add(0x14));
                self.m.w32(esi.wrapping_add(0xC), (ecx));
                edx = self.m.r32(eax.wrapping_add(0x18));
                self.m.w32(esi.wrapping_add(0x10), (edx));
                self.m.w32(esi.wrapping_add(0x1C), (eax));
                pc = 0x57BCD5;
                continue;
            }
            0x57BCD3 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57BCD5;
                continue;
            }
            0x57BCD5 => {
                self.m.w32(ebp.wrapping_add(0xC8), (esi));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x57BCDC;
                continue;
            }
            0x57BCDC => {
                ecx = self.m.r32(esp.wrapping_add(0x978));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x97C;
                esp = esp.wrapping_add(0x97C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x57bd00 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57bd00(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57BD00, 0);
        let mut pc = 0x57BD00u32;
        loop {
            match pc {
            0x57BD00 => {
                eax = self.m.r32(ecx.wrapping_add(0xC8));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x57bd10 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57bd10(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57BD10, 0);
        let mut pc = 0x57BD10u32;
        loop {
            match pc {
            0x57BD10 => {
                eax = self.m.r32(esp.wrapping_add(4));
                self.m.w32(ecx.wrapping_add(0xB3C), (eax));
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x57bd20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_57bd20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x57BD20, 0);
        let mut pc = 0x57BD20u32;
        loop {
            match pc {
            0x57BD20 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60A568; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x38; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57BD40);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57BD40); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57BD20, 0x57BD40);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax, (ecx));
                self.m.w32(eax.wrapping_add(4), (ecx));
                self.m.w32(eax.wrapping_add(8), (ecx));
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                self.m.w32(eax.wrapping_add(0x10), (ecx));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                ebp = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                self.m.w32(esp.wrapping_add(0xC), (eax));
                fl_a = eax; fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x18), (ebp));
                if fl_a == fl_b { pc = 0x57BD7A; continue; }
                pc = 0x57BD64;
                continue;
            }
            0x57BD64 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x2D; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x36; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x41; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x24; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x2E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_add(0x37);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57BD78);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57aac0(&mut r) { self.gen_bt.push(0x57BD78); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57BD20, 0x57BD78);
                pc = 0x57BD7C;
                continue;
            }
            0x57BD7A => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57BD7C;
                continue;
            }
            0x57BD7C => {
                ebx = ebx | 0xFFFFFFFF;
                fl_a = ebx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                edi = self.m.r32(esp.wrapping_add(0x20));
                { let v = 0x38; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(0x8C), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57BD94);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57BD94); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57BD20, 0x57BD94);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax, (ecx));
                self.m.w32(eax.wrapping_add(4), (ecx));
                self.m.w32(eax.wrapping_add(8), (ecx));
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                self.m.w32(eax.wrapping_add(0x10), (ecx));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                self.m.w32(esp.wrapping_add(0xC), (eax));
                fl_a = eax; fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x18), (1));
                if fl_a == fl_b { pc = 0x57BDD8; continue; }
                pc = 0x57BDBA;
                continue;
            }
            0x57BDBA => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x13; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1A; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xDB; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xC8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0xD1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57BDD6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57aac0(&mut r) { self.gen_bt.push(0x57BDD6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57BD20, 0x57BDD6);
                pc = 0x57BDDA;
                continue;
            }
            0x57BDD8 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57BDDA;
                continue;
            }
            0x57BDDA => {
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                { let v = 0x38; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(0x94), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57BDEB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57BDEB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57BD20, 0x57BDEB);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax, (ecx));
                self.m.w32(eax.wrapping_add(4), (ecx));
                self.m.w32(eax.wrapping_add(8), (ecx));
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                self.m.w32(eax.wrapping_add(0x10), (ecx));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                self.m.w32(esp.wrapping_add(0xC), (eax));
                fl_a = eax; fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x18), (2));
                if fl_a == fl_b { pc = 0x57BE29; continue; }
                pc = 0x57BE11;
                continue;
            }
            0x57BE11 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x13; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x22; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x68; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x71;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57BE27);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57aac0(&mut r) { self.gen_bt.push(0x57BE27); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57BD20, 0x57BE27);
                pc = 0x57BE2B;
                continue;
            }
            0x57BE29 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57BE2B;
                continue;
            }
            0x57BE2B => {
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                { let v = 0x38; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(0x90), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57BE3C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57BE3C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57BD20, 0x57BE3C);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax, (ecx));
                self.m.w32(eax.wrapping_add(4), (ecx));
                self.m.w32(eax.wrapping_add(8), (ecx));
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                self.m.w32(eax.wrapping_add(0x10), (ecx));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                self.m.w32(esp.wrapping_add(0xC), (eax));
                fl_a = eax; fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x18), (3));
                if fl_a == fl_b { pc = 0x57BE80; continue; }
                pc = 0x57BE62;
                continue;
            }
            0x57BE62 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x13; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x9B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x88; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x91;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57BE7E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57aac0(&mut r) { self.gen_bt.push(0x57BE7E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57BD20, 0x57BE7E);
                pc = 0x57BE82;
                continue;
            }
            0x57BE80 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57BE82;
                continue;
            }
            0x57BE82 => {
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                { let v = 0x38; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(0x98), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57BE93);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57BE93); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57BD20, 0x57BE93);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax, (ecx));
                self.m.w32(eax.wrapping_add(4), (ecx));
                self.m.w32(eax.wrapping_add(8), (ecx));
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                self.m.w32(eax.wrapping_add(0x10), (ecx));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                self.m.w32(esp.wrapping_add(0xC), (eax));
                fl_a = eax; fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x18), (4));
                if fl_a == fl_b { pc = 0x57BED7; continue; }
                pc = 0x57BEB9;
                continue;
            }
            0x57BEB9 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x11; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1D; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xBC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xA5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0xB0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57BED5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57aac0(&mut r) { self.gen_bt.push(0x57BED5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57BD20, 0x57BED5);
                pc = 0x57BED9;
                continue;
            }
            0x57BED7 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57BED9;
                continue;
            }
            0x57BED9 => {
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                { let v = 0x38; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(0x9C), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57BEEA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57BEEA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57BD20, 0x57BEEA);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax, (ecx));
                self.m.w32(eax.wrapping_add(4), (ecx));
                self.m.w32(eax.wrapping_add(8), (ecx));
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                self.m.w32(eax.wrapping_add(0x10), (ecx));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                self.m.w32(esp.wrapping_add(0xC), (eax));
                fl_a = eax; fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x18), (5));
                if fl_a == fl_b { pc = 0x57BF2D; continue; }
                pc = 0x57BF10;
                continue;
            }
            0x57BF10 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xE6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xE0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0xE3;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57BF2B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57aac0(&mut r) { self.gen_bt.push(0x57BF2B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57BD20, 0x57BF2B);
                pc = 0x57BF2F;
                continue;
            }
            0x57BF2D => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57BF2F;
                continue;
            }
            0x57BF2F => {
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                { let v = 0x38; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(0xB8), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57BF40);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57BF40); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57BD20, 0x57BF40);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax, (ecx));
                self.m.w32(eax.wrapping_add(4), (ecx));
                self.m.w32(eax.wrapping_add(8), (ecx));
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                self.m.w32(eax.wrapping_add(0x10), (ecx));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                self.m.w32(esp.wrapping_add(0xC), (eax));
                fl_a = eax; fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x18), (6));
                if fl_a == fl_b { pc = 0x57BF84; continue; }
                pc = 0x57BF66;
                continue;
            }
            0x57BF66 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xD; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xE5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xE0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0xE2;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57BF82);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57aac0(&mut r) { self.gen_bt.push(0x57BF82); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57BD20, 0x57BF82);
                pc = 0x57BF86;
                continue;
            }
            0x57BF84 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57BF86;
                continue;
            }
            0x57BF86 => {
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                { let v = 0x38; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(0xBC), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57BF97);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57BF97); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57BD20, 0x57BF97);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax, (ecx));
                self.m.w32(eax.wrapping_add(4), (ecx));
                self.m.w32(eax.wrapping_add(8), (ecx));
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                self.m.w32(eax.wrapping_add(0x10), (ecx));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                self.m.w32(esp.wrapping_add(0xC), (eax));
                fl_a = eax; fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x18), (7));
                if fl_a == fl_b { pc = 0x57BFDB; continue; }
                pc = 0x57BFBD;
                continue;
            }
            0x57BFBD => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x12; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xE4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xE0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0xE2;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57BFD9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57aac0(&mut r) { self.gen_bt.push(0x57BFD9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57BD20, 0x57BFD9);
                pc = 0x57BFDD;
                continue;
            }
            0x57BFDB => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57BFDD;
                continue;
            }
            0x57BFDD => {
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                { let v = 0x38; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(0xC0), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57BFEE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57BFEE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57BD20, 0x57BFEE);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax, (ecx));
                self.m.w32(eax.wrapping_add(4), (ecx));
                self.m.w32(eax.wrapping_add(8), (ecx));
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                self.m.w32(eax.wrapping_add(0x10), (ecx));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                self.m.w32(esp.wrapping_add(0xC), (eax));
                fl_a = eax; fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x18), (8));
                if fl_a == fl_b { pc = 0x57C032; continue; }
                pc = 0x57C014;
                continue;
            }
            0x57C014 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x19; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xE3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x18; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xE0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0xE1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57C030);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57aac0(&mut r) { self.gen_bt.push(0x57C030); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57BD20, 0x57C030);
                pc = 0x57C034;
                continue;
            }
            0x57C032 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57C034;
                continue;
            }
            0x57C034 => {
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                { let v = 0x38; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(0xC4), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57C045);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57C045); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57BD20, 0x57C045);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax, (ecx));
                self.m.w32(eax.wrapping_add(4), (ecx));
                self.m.w32(eax.wrapping_add(8), (ecx));
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                self.m.w32(eax.wrapping_add(0x10), (ecx));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                self.m.w32(esp.wrapping_add(0xC), (eax));
                fl_a = eax; fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x18), (9));
                if fl_a == fl_b { pc = 0x57C088; continue; }
                pc = 0x57C06B;
                continue;
            }
            0x57C06B => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x13; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x120; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x100; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x111;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57C086);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57aac0(&mut r) { self.gen_bt.push(0x57C086); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57BD20, 0x57C086);
                pc = 0x57C08A;
                continue;
            }
            0x57C088 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57C08A;
                continue;
            }
            0x57C08A => {
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                { let v = 0x38; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(0xA4), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57C09B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57C09B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57BD20, 0x57C09B);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax, (ecx));
                self.m.w32(eax.wrapping_add(4), (ecx));
                self.m.w32(eax.wrapping_add(8), (ecx));
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                self.m.w32(eax.wrapping_add(0x10), (ecx));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                self.m.w32(esp.wrapping_add(0xC), (eax));
                fl_a = eax; fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x18), (0xA));
                if fl_a == fl_b { pc = 0x57C0DE; continue; }
                pc = 0x57C0C1;
                continue;
            }
            0x57C0C1 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x13; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x140; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x120; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x131;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57C0DC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57aac0(&mut r) { self.gen_bt.push(0x57C0DC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57BD20, 0x57C0DC);
                pc = 0x57C0E0;
                continue;
            }
            0x57C0DE => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57C0E0;
                continue;
            }
            0x57C0E0 => {
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                { let v = 0x38; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(0xA8), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57C0F1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57C0F1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57BD20, 0x57C0F1);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax, (ecx));
                self.m.w32(eax.wrapping_add(4), (ecx));
                self.m.w32(eax.wrapping_add(8), (ecx));
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                self.m.w32(eax.wrapping_add(0x10), (ecx));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                self.m.w32(esp.wrapping_add(0xC), (eax));
                fl_a = eax; fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x18), (0xB));
                if fl_a == fl_b { pc = 0x57C134; continue; }
                pc = 0x57C117;
                continue;
            }
            0x57C117 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x13; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x160; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x140; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x151;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57C132);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57aac0(&mut r) { self.gen_bt.push(0x57C132); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57BD20, 0x57C132);
                pc = 0x57C136;
                continue;
            }
            0x57C134 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57C136;
                continue;
            }
            0x57C136 => {
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                self.m.w32(edi.wrapping_add(0xA0), (eax));
                self.m.w32(esp.wrapping_add(0xC), (ebp));
                pc = 0x57C144;
                continue;
            }
            0x57C144 => {
                ebp = 0;
                fl_a = 0; fl_b = 0;
                edi = 0x162;
                pc = 0x57C150;
                continue;
            }
            0x57C150 => {
                eax = self.m.r32(esp.wrapping_add(0xC));
                ebx = self.m.r32(esi);
                edx = self.m.r32(ebx.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_add(0x100);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57C165);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57C165); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57BD20, 0x57C165);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x10));
                let addo = 0x20;
                eax = eax.wrapping_add(0x20);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebx.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57C176);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57C176); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57BD20, 0x57C176);
                fl_a = edi; fl_b = 1;
                edi = edi.wrapping_sub(1);
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = edi; fl_b = 0x102;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x57C150; continue; }
                pc = 0x57C184;
                continue;
            }
            0x57C184 => {
                eax = self.m.r32(esp.wrapping_add(0xC));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x20;
                self.m.w32(esp.wrapping_add(0xC), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57C144; continue; }
                pc = 0x57C194;
                continue;
            }
            0x57C194 => {
                { let v = 0x38; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57C19B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57C19B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57BD20, 0x57C19B);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax, (ecx));
                self.m.w32(eax.wrapping_add(4), (ecx));
                self.m.w32(eax.wrapping_add(8), (ecx));
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                self.m.w32(eax.wrapping_add(0x10), (ecx));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                self.m.w32(esp.wrapping_add(0xC), (eax));
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (0xC));
                if fl_a == 0 { pc = 0x57C1DF; continue; }
                pc = 0x57C1C1;
                continue;
            }
            0x57C1C1 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x33; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x40; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x160; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x140; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x151;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57C1DD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57aac0(&mut r) { self.gen_bt.push(0x57C1DD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57BD20, 0x57C1DD);
                pc = 0x57C1E1;
                continue;
            }
            0x57C1DF => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57C1E1;
                continue;
            }
            0x57C1E1 => {
                ebx = ebx | 0xFFFFFFFF;
                fl_a = ebx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                edi = self.m.r32(esp.wrapping_add(0x20));
                { let v = 0x38; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(0xB0), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57C1F9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57C1F9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57BD20, 0x57C1F9);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax, (ecx));
                self.m.w32(eax.wrapping_add(4), (ecx));
                self.m.w32(eax.wrapping_add(8), (ecx));
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                self.m.w32(eax.wrapping_add(0x10), (ecx));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                self.m.w32(esp.wrapping_add(0x20), (eax));
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (0xD));
                if fl_a == 0 { pc = 0x57C23D; continue; }
                pc = 0x57C21F;
                continue;
            }
            0x57C21F => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x33; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x40; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x140; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x120; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x131;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57C23B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57aac0(&mut r) { self.gen_bt.push(0x57C23B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57BD20, 0x57C23B);
                pc = 0x57C23F;
                continue;
            }
            0x57C23D => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57C23F;
                continue;
            }
            0x57C23F => {
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                { let v = 0x38; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(0xB4), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57C250);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57C250); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57BD20, 0x57C250);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax, (ecx));
                self.m.w32(eax.wrapping_add(4), (ecx));
                self.m.w32(eax.wrapping_add(8), (ecx));
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                self.m.w32(eax.wrapping_add(0x10), (ecx));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                self.m.w32(esp.wrapping_add(0x20), (eax));
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (0xE));
                if fl_a == 0 { pc = 0x57C294; continue; }
                pc = 0x57C276;
                continue;
            }
            0x57C276 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x33; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x40; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x120; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x100; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x111;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57C292);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57aac0(&mut r) { self.gen_bt.push(0x57C292); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x57BD20, 0x57C292);
                pc = 0x57C296;
                continue;
            }
            0x57C294 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57C296;
                continue;
            }
            0x57C296 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(edi.wrapping_add(0xAC), (eax));
                edi = self.m.r32(esp);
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

}
