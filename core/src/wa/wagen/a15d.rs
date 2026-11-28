//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x5755d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5755d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5755D0, 0);
        let mut pc = 0x5755D0u32;
        loop {
            match pc {
            0x5755D0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(8));
                eax = self.m.r32(esi.wrapping_add(4));
                ecx = self.m.r32(esi);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5755E2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b35ea(&mut r) { self.gen_bt.push(0x5755E2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5755D0, 0x5755E2);
                edi = eax;
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x575638; continue; }
                pc = 0x5755E8;
                continue;
            }
            0x5755E8 => {
                if (fl_a as i32) >= 0 { pc = 0x575620; continue; }
                pc = 0x5755EA;
                continue;
            }
            0x5755EA => {
                edx = self.m.r32(esi);
                fl_c = (edi >> (1 - 1)) & 1;
                edi = (edi >> (1 & 31));
                fl_a = edi; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5755F5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x5755F5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5755D0, 0x5755F5);
                self.m.w32(esi, (eax));
                eax = self.m.r32(esi.wrapping_add(4));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575601);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x575601); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5755D0, 0x575601);
                ecx = eax;
                eax = self.m.r32(esi);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(esi, (eax));
                eax = ecx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(4), (eax));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0x7FFFFFFF;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x575620 => {
                ecx = self.m.r32(esi);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575629);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x575629); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5755D0, 0x575629);
                edx = self.m.r32(esi.wrapping_add(4));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi, (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575635);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x575635); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5755D0, 0x575635);
                self.m.w32(esi.wrapping_add(4), (eax));
                pc = 0x575638;
                continue;
            }
            0x575638 => {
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

    /// WA 0x575640 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_575640(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x575640, 0);
        let mut pc = 0x575640u32;
        loop {
            match pc {
            0x575640 => {
                ecx = eax;
                fl_c = (((eax as i32) >> (6 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (6 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                eax = eax & 0x3FF;
                fl_a = eax; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x6A1860));
                eax = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x6A1864));
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                ecx = ecx & 0x3F;
                fl_a = ecx; fl_b = 0;
                fl_c = ((ecx as u64) >> (32 - 10)) as u32 & 1;
                ecx = ecx.wrapping_shl(0xA & 31);
                fl_a = ecx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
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

    /// WA 0x575670 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_575670(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x575670, 0);
        let mut pc = 0x575670u32;
        loop {
            match pc {
            0x575670 => {
                ecx = eax;
                fl_c = (((eax as i32) >> (6 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (6 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                eax = eax & 0x3FF;
                fl_a = eax; fl_b = 0;
                let addo = 0x100;
                eax = eax.wrapping_add(0x100);
                fl_a = eax; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x6A1860));
                eax = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x6A1864));
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                ecx = ecx & 0x3F;
                fl_a = ecx; fl_b = 0;
                fl_c = ((ecx as u64) >> (32 - 10)) as u32 & 1;
                ecx = ecx.wrapping_shl(0xA & 31);
                fl_a = ecx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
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

    /// WA 0x5756b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5756b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5756B0, 0);
        let mut pc = 0x5756B0u32;
        loop {
            match pc {
            0x5756B0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                ecx = esi;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((esi as i32) >> (6 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (6 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                esi = esi & 0x3FF;
                fl_a = esi; fl_b = 0;
                edi = self.m.r32(esi.wrapping_mul(4).wrapping_add(0x6A1860));
                eax = self.m.r32(esi.wrapping_mul(4).wrapping_add(0x6A1864));
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                ecx = ecx & 0x3F;
                fl_a = ecx; fl_b = 0;
                fl_c = ((ecx as u64) >> (32 - 10)) as u32 & 1;
                ecx = ecx.wrapping_shl(0xA & 31);
                fl_a = ecx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                ebx = eax;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = edi;
                ebx = ebx.wrapping_add(edi);
                fl_a = ebx; fl_b = addo;
                eax = 0x48000;
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ebx = self.m.r32(esi.wrapping_mul(4).wrapping_add(0x6A1C60));
                edi = eax;
                eax = self.m.r32(esi.wrapping_mul(4).wrapping_add(0x6A1C64));
                edi = (edi >> 16) | (edx.wrapping_shl(16));
                fl_a = edi; fl_b = 0;
                let addo = 0x100;
                esi = esi.wrapping_add(0x100);
                fl_a = esi; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                ecx = eax;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = ebx;
                ecx = ecx.wrapping_add(ebx);
                fl_a = ecx; fl_b = addo;
                eax = 0x48000;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = edi;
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

    /// WA 0x575730 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_575730(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x575730, 0);
        let mut pc = 0x575730u32;
        loop {
            match pc {
            0x575730 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = eax;
                ecx = ecx ^ edx;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                eax = edi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = eax.wrapping_add(ecx.wrapping_mul(1));
                fl_a = edx; fl_b = 6;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x57574D; continue; }
                pc = 0x575749;
                continue;
            }
            0x575749 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x57574D => {
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x575795; continue; }
                pc = 0x575751;
                continue;
            }
            0x575751 => {
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x575768; continue; }
                pc = 0x575755;
                continue;
            }
            0x575755 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57575C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x57575C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575730, 0x57575C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575761);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_575840(&mut r) { self.gen_bt.push(0x575761); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575730, 0x575761);
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x575768 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57576F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x57576F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575730, 0x57576F);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575774);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_575840(&mut r) { self.gen_bt.push(0x575774); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575730, 0x575774);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                ecx = (ecx & !0xFF) | ((((fl_a as i32) >= 0) as u32) & 0xFF);
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                ecx = ecx & 0xFFFF8000;
                fl_a = ecx; fl_b = 0;
                let addo = 0x4000;
                ecx = ecx.wrapping_add(0x4000);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = ecx;
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x575795 => {
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5757B1; continue; }
                pc = 0x575799;
                continue;
            }
            0x575799 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5757A0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x5757A0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575730, 0x5757A0);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5757A5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_575840(&mut r) { self.gen_bt.push(0x5757A5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575730, 0x5757A5);
                let addo = 0x8000;
                eax = eax.wrapping_add(0x8000);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5757B1 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5757B8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x5757B8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575730, 0x5757B8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5757BD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_575840(&mut r) { self.gen_bt.push(0x5757BD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575730, 0x5757BD);
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) >= 0) as u32) & 0xFF);
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                edx = edx & 0xFFFF8000;
                fl_a = edx; fl_b = 0;
                let addo = 0x4000;
                edx = edx.wrapping_add(0x4000);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                eax = edx;
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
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

    /// WA 0x5757e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5757e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5757E0, 0);
        let mut pc = 0x5757E0u32;
        loop {
            match pc {
            0x5757E0 => {
                eax = esi;
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ecx = eax;
                ecx = (ecx >> 16) | (edx.wrapping_shl(16));
                fl_a = ecx; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = 0x555;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = eax; fl_b = 0x15CB;
                eax = eax.wrapping_sub(0x15CB);
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = 0x2E1D;
                eax = eax.wrapping_add(0x2E1D);
                fl_a = eax; fl_b = addo;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = eax; fl_b = 0x548E;
                eax = eax.wrapping_sub(0x548E);
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = 0xFFF7;
                eax = eax.wrapping_add(0xFFF7);
                fl_a = eax; fl_b = addo;
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                { let v = 0x6487E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57583E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x57583E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5757E0, 0x57583E);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x575840 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_575840(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x575840, 0);
        let mut pc = 0x575840u32;
        loop {
            match pc {
            0x575840 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                fl_a = esi; fl_b = 0x10000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x57586D; continue; }
                pc = 0x57584B;
                continue;
            }
            0x57584B => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575856);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x575856); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575840, 0x575856);
                esi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57585D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5757e0(&mut r) { self.gen_bt.push(0x57585D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575840, 0x57585D);
                ecx = 0x4000;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = ecx;
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x57586D => {
                fl_a = esi; fl_b = 0xFFFF0000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x575897; continue; }
                pc = 0x575875;
                continue;
            }
            0x575875 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575880);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x575880); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575840, 0x575880);
                esi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575887);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5757e0(&mut r) { self.gen_bt.push(0x575887); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575840, 0x575887);
                ecx = 0xFFFFC000;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = ecx;
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x575897 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57589C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5757e0(&mut r) { self.gen_bt.push(0x57589C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575840, 0x57589C);
                ecx = eax;
                eax = eax & 0xFFFF;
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

    /// WA 0x5758b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5758b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5758B0, 0);
        let mut pc = 0x5758B0u32;
        loop {
            match pc {
            0x5758B0 => {
                fl_a = ecx & ecx; fl_b = 0;
                eax = ecx.wrapping_add(edx.wrapping_mul(1));
                if (fl_a as i32) >= 0 { pc = 0x5758C7; continue; }
                pc = 0x5758B7;
                continue;
            }
            0x5758B7 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x5758C5; continue; }
                pc = 0x5758BB;
                continue;
            }
            0x5758BB => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5758C5; continue; }
                pc = 0x5758BF;
                continue;
            }
            0x5758BF => {
                eax = 0x80000000;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5758C5 => {
                fl_a = ecx & ecx; fl_b = 0;
                pc = 0x5758C7;
                continue;
            }
            0x5758C7 => {
                if (fl_a as i32) <= 0 { pc = 0x5758D6; continue; }
                pc = 0x5758C9;
                continue;
            }
            0x5758C9 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5758D6; continue; }
                pc = 0x5758CD;
                continue;
            }
            0x5758CD => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x5758D6; continue; }
                pc = 0x5758D1;
                continue;
            }
            0x5758D1 => {
                eax = 0x7FFFFFFF;
                pc = 0x5758D6;
                continue;
            }
            0x5758D6 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5758e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5758e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5758E0, 0);
        let mut pc = 0x5758E0u32;
        loop {
            match pc {
            0x5758E0 => {
                fl_a = esp; fl_b = 0x44;
                esp = esp.wrapping_sub(0x44);
                edx = self.m.r32(ecx.wrapping_add(8));
                eax = self.m.r32(ecx.wrapping_add(4));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ecx);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x20), (eax));
                ebp = edx;
                self.m.w32(esp.wrapping_add(0x24), (edx));
                eax = ebx;
                edx = 0x55555555;
                { let p = (eax as u64) * (edx as u64); eax = p as u32; edx = (p >> 32) as u32; fl_a = (edx != 0) as u32; fl_b = 0; }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x38), (eax));
                eax = self.m.r32(ecx.wrapping_add(4));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x55555555;
                edi = edx;
                { let p = (eax as u64) * (ecx as u64); eax = p as u32; edx = (p >> 32) as u32; fl_a = (edx != 0) as u32; fl_b = 0; }
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x24), (edx));
                eax = ebp;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebp;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((esi as i32) >> (31 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (0x1F & 31)) as u32);
                fl_a = esi; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57592C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db610(&mut r) { self.gen_bt.push(0x57592C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5758E0, 0x57592C);
                self.m.w32(esp.wrapping_add(0x34), (eax));
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebp = edx;
                edx = 0;
                fl_a = 0; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x1C));
                edi = edi.wrapping_add(self.m.r32(esp.wrapping_add(0x1C)));
                fl_a = edi; fl_b = addo;
                edx = edx.wrapping_add(eax).wrapping_add((fl_a < fl_b) as u32);
                eax = (edx & 0xFF);
                self.m.w32(esp.wrapping_add(0x18), (edx));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = edi;
                edi = eax;
                eax = 0;
                fl_a = 0; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x20));
                edi = edi.wrapping_add(self.m.r32(esp.wrapping_add(0x20)));
                fl_a = edi; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                edx = edx.wrapping_add(eax).wrapping_add((fl_a < fl_b) as u32);
                let addo = self.m.r32(esp.wrapping_add(0x34));
                edi = edi.wrapping_add(self.m.r32(esp.wrapping_add(0x34)));
                fl_a = edi; fl_b = addo;
                edx = edx.wrapping_add(eax).wrapping_add((fl_a < fl_b) as u32);
                eax = (edx & 0xFF);
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x50), (eax));
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x38), (edx));
                edx = 0;
                fl_a = 0; fl_b = 0;
                ebp = 0;
                fl_a = 0; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x3C));
                ebx = ebx.wrapping_add(self.m.r32(esp.wrapping_add(0x3C)));
                fl_a = ebx; fl_b = addo;
                edx = edx.wrapping_add(eax).wrapping_add((fl_a < fl_b) as u32);
                eax = (edx & 0xFF);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebx = eax;
                eax = 0;
                fl_a = 0; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x28));
                ebx = ebx.wrapping_add(self.m.r32(esp.wrapping_add(0x28)));
                fl_a = ebx; fl_b = addo;
                edx = edx.wrapping_add(eax).wrapping_add((fl_a < fl_b) as u32);
                let addo = ecx;
                ebx = ebx.wrapping_add(ecx);
                fl_a = ebx; fl_b = addo;
                edx = edx.wrapping_add(ebp).wrapping_add((fl_a < fl_b) as u32);
                eax = (edx & 0xFF);
                self.m.w32(esp.wrapping_add(0x38), (edx));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = 0;
                fl_a = 0; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x2C));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x2C)));
                fl_a = eax; fl_b = addo;
                edx = edx.wrapping_add(ecx).wrapping_add((fl_a < fl_b) as u32);
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                eax = ecx;
                edx = edx.wrapping_add(eax).wrapping_add((fl_a < fl_b) as u32);
                eax = (edx & 0xFF);
                self.m.w32(esp.wrapping_add(0x20), (edx));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                edx = edx.wrapping_add(ecx).wrapping_add((fl_a < fl_b) as u32);
                let addo = self.m.r32(esp.wrapping_add(0x50));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x50)));
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x24), (eax));
                edx = edx.wrapping_add(ebp).wrapping_add((fl_a < fl_b) as u32);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (edx & 0xFF);
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x30), (edx));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x44), (eax));
                ebp = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5759CD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db610(&mut r) { self.gen_bt.push(0x5759CD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5758E0, 0x5759CD);
                ecx = self.m.r32(esp.wrapping_add(0x34));
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                ebp = ebp.wrapping_add(edx).wrapping_add((fl_a < fl_b) as u32);
                self.m.w32(esp.wrapping_add(0x38), (ebp));
                edx = (self.m.r8(esp.wrapping_add(0x38)) as u32);
                self.m.w32(esp.wrapping_add(0x34), (ecx));
                ecx = edx.wrapping_add(esi.wrapping_mul(2));
                edx = 0;
                fl_a = 0; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x3C));
                ebx = ebx.wrapping_add(self.m.r32(esp.wrapping_add(0x3C)));
                fl_a = ebx; fl_b = addo;
                eax = edx;
                edx = edx.wrapping_add(eax).wrapping_add((fl_a < fl_b) as u32);
                eax = (edx & 0xFF);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebx = 0;
                fl_a = 0; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x1C));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x1C)));
                fl_a = eax; fl_b = addo;
                edx = edx.wrapping_add(ebx).wrapping_add((fl_a < fl_b) as u32);
                let addo = self.m.r32(esp.wrapping_add(0x14));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x14)));
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                eax = ebx;
                edx = edx.wrapping_add(eax).wrapping_add((fl_a < fl_b) as u32);
                eax = (edx & 0xFF);
                self.m.w32(esp.wrapping_add(0x20), (edx));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                let addo = self.m.r32(esp.wrapping_add(0x24));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x24)));
                fl_a = eax; fl_b = addo;
                edx = edx.wrapping_add(ebx).wrapping_add((fl_a < fl_b) as u32);
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x24), (eax));
                eax = ebx;
                edx = edx.wrapping_add(eax).wrapping_add((fl_a < fl_b) as u32);
                eax = (edx & 0xFF);
                self.m.w32(esp.wrapping_add(0x28), (edx));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                let addo = self.m.r32(esp.wrapping_add(0x34));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x34)));
                fl_a = eax; fl_b = addo;
                edx = edx.wrapping_add(ebx).wrapping_add((fl_a < fl_b) as u32);
                let addo = self.m.r32(esp.wrapping_add(0x50));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x50)));
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x34), (eax));
                eax = ebx;
                edx = edx.wrapping_add(eax).wrapping_add((fl_a < fl_b) as u32);
                eax = (edx & 0xFF);
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                eax = self.m.r32(esp.wrapping_add(0x1C));
                self.m.w32(esp.wrapping_add(0x38), (edx));
                edx = 0;
                fl_a = 0; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x3C));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x3C)));
                fl_a = eax; fl_b = addo;
                eax = edx;
                edx = edx.wrapping_add(eax).wrapping_add((fl_a < fl_b) as u32);
                eax = (edx & 0xFF);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                let addo = self.m.r32(esp.wrapping_add(0x24));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x24)));
                fl_a = eax; fl_b = addo;
                edx = edx.wrapping_add(ebx).wrapping_add((fl_a < fl_b) as u32);
                let addo = self.m.r32(esp.wrapping_add(0x14));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x14)));
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x3C), (eax));
                eax = ebx;
                edx = edx.wrapping_add(eax).wrapping_add((fl_a < fl_b) as u32);
                eax = (edx & 0xFF);
                self.m.w32(esp.wrapping_add(0x40), (edx));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebx = eax;
                eax = 0;
                fl_a = 0; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x34));
                ebx = ebx.wrapping_add(self.m.r32(esp.wrapping_add(0x34)));
                fl_a = ebx; fl_b = addo;
                edx = edx.wrapping_add(eax).wrapping_add((fl_a < fl_b) as u32);
                let addo = edi;
                ebx = ebx.wrapping_add(edi);
                fl_a = ebx; fl_b = addo;
                edx = edx.wrapping_add(eax).wrapping_add((fl_a < fl_b) as u32);
                self.m.w32(esp.wrapping_add(0x38), (edx));
                edx = (edx & 0xFF);
                let addo = self.m.r32(esp.wrapping_add(0x50));
                edx = edx.wrapping_add(self.m.r32(esp.wrapping_add(0x50)));
                fl_a = edx; fl_b = addo;
                esi = esi & 0x40000000;
                fl_a = esi; fl_b = 0;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = 0;
                fl_a = 0; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x3C));
                esi = esi.wrapping_add(self.m.r32(esp.wrapping_add(0x3C)));
                fl_a = esi; fl_b = addo;
                eax = eax.wrapping_add(edx).wrapping_add((fl_a < fl_b) as u32);
                self.m.w32(esp.wrapping_add(0x40), (eax));
                eax = (eax & 0xFF);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edi = 0;
                fl_a = 0; fl_b = 0;
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                edx = edx.wrapping_add(edi).wrapping_add((fl_a < fl_b) as u32);
                self.m.w32(esp.wrapping_add(0x40), (edx));
                edx = (edx & 0xFF);
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = eax;
                esi = (esi >> 30) | (edx.wrapping_shl(2));
                fl_a = esi; fl_b = 0;
                eax = (eax >> 30) | (ecx.wrapping_shl(2));
                fl_a = eax; fl_b = 0;
                fl_c = (edx >> (30 - 1)) & 1;
                edx = (edx >> (0x1E & 31));
                fl_a = edx; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edx = eax;
                eax = esi;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_c = (ecx >> (30 - 1)) & 1;
                ecx = (ecx >> (0x1E & 31));
                fl_a = ecx; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x44;
                esp = esp.wrapping_add(0x44);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x575ad0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_575ad0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x575AD0, 0);
        let mut pc = 0x575AD0u32;
        loop {
            match pc {
            0x575AD0 => {
                fl_a = esp; fl_b = 0x1C;
                esp = esp.wrapping_sub(0x1C);
                eax = self.m.r32(esp.wrapping_add(0x20));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x2C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x55555555; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebp;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((esi as i32) >> (31 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (0x1F & 31)) as u32);
                fl_a = esi; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575AF3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db610(&mut r) { self.gen_bt.push(0x575AF3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575AD0, 0x575AF3);
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = edx;
                eax = ebp;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = 0x55555555; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575B0A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db610(&mut r) { self.gen_bt.push(0x575B0A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575AD0, 0x575B0A);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                ebx = 0;
                fl_a = 0; fl_b = 0;
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                ecx = ecx.wrapping_add(ebx).wrapping_add((fl_a < fl_b) as u32);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = (ecx & 0xFF);
                let addo = edx;
                ebx = ebx.wrapping_add(edx);
                fl_a = ebx; fl_b = addo;
                edx = self.m.r32(esp.wrapping_add(0x1C));
                let addo = self.m.r32(esp.wrapping_add(0x30));
                edx = edx.wrapping_add(self.m.r32(esp.wrapping_add(0x30)));
                fl_a = edx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x28), (eax));
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                ecx = eax;
                ecx = ecx.wrapping_add(eax).wrapping_add((fl_a < fl_b) as u32);
                eax = (ecx & 0xFF);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = eax;
                eax = 0;
                fl_a = 0; fl_b = 0;
                let addo = ebp;
                ecx = ecx.wrapping_add(ebp);
                fl_a = ecx; fl_b = addo;
                edx = edx.wrapping_add(eax).wrapping_add((fl_a < fl_b) as u32);
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                edx = edx.wrapping_add(self.m.r32(esp.wrapping_add(0x28))).wrapping_add((fl_a < fl_b) as u32);
                self.m.w32(esp.wrapping_add(0x14), (edi));
                eax = (edx & 0xFF);
                self.m.w32(esp.wrapping_add(0x34), (edx));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edi = 0;
                fl_a = 0; fl_b = 0;
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                edx = edx.wrapping_add(edi).wrapping_add((fl_a < fl_b) as u32);
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                edx = edx.wrapping_add(edi).wrapping_add((fl_a < fl_b) as u32);
                self.m.w32(esp.wrapping_add(0x34), (edx));
                edx = (edx & 0xFF);
                edi = edx.wrapping_add(esi.wrapping_mul(2));
                edx = 0;
                fl_a = 0; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x1C));
                ecx = ecx.wrapping_add(self.m.r32(esp.wrapping_add(0x1C)));
                fl_a = ecx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x30), (eax));
                eax = edx;
                edx = edx.wrapping_add(eax).wrapping_add((fl_a < fl_b) as u32);
                eax = (edx & 0xFF);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = 0;
                fl_a = 0; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x30));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x30)));
                fl_a = eax; fl_b = addo;
                edx = edx.wrapping_add(ecx).wrapping_add((fl_a < fl_b) as u32);
                let addo = self.m.r32(esp.wrapping_add(0x14));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x14)));
                fl_a = eax; fl_b = addo;
                edx = edx.wrapping_add(self.m.r32(esp.wrapping_add(0x28))).wrapping_add((fl_a < fl_b) as u32);
                esi = esi & 0x4000;
                fl_a = esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x34), (edx));
                edx = (edx & 0xFF);
                let addo = ebx;
                edx = edx.wrapping_add(ebx);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                edi = edi.wrapping_add(edx);
                fl_a = edi; fl_b = addo;
                edx = 0;
                fl_a = 0; fl_b = 0;
                let addo = eax;
                esi = esi.wrapping_add(eax);
                fl_a = esi; fl_b = addo;
                ecx = ecx.wrapping_add(edx).wrapping_add((fl_a < fl_b) as u32);
                eax = (ecx & 0xFF);
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                eax = esi;
                self.m.w32(esp.wrapping_add(0x34), (ecx));
                eax = (eax >> 14) | (edi.wrapping_shl(18));
                fl_a = eax; fl_b = 0;
                fl_c = (edi >> (14 - 1)) & 1;
                edi = (edi >> (0xE & 31));
                fl_a = edi; fl_b = 0;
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

    /// WA 0x575bc0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_575bc0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x575BC0, 0);
        let mut pc = 0x575BC0u32;
        loop {
            match pc {
            0x575BC0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60A608; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x20;
                esp = esp.wrapping_sub(0x20);
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ebp.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x64EE58; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x28), (0x66B86C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575BFA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3271(&mut r) { self.gen_bt.push(0x575BFA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575BC0, 0x575BFA);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x24), (eax));
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x34), (0));
                if fl_a == 0 { pc = 0x575C47; continue; }
                pc = 0x575C0D;
                continue;
            }
            0x575C0D => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575C13);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3eb5(&mut r) { self.gen_bt.push(0x575C13); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575BC0, 0x575C13);
                ecx = self.m.r32(esp.wrapping_add(0x28));
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575C23);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d38a4(&mut r) { self.gen_bt.push(0x575C23); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575BC0, 0x575C23);
                edx = self.m.r32(esp.wrapping_add(0x34));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575C2D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3eb5(&mut r) { self.gen_bt.push(0x575C2D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575BC0, 0x575C2D);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                eax = self.m.r32(esp.wrapping_add(0x3C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575C3C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d38a4(&mut r) { self.gen_bt.push(0x575C3C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575BC0, 0x575C3C);
                eax = self.m.r32(esp.wrapping_add(0x44));
                let addo = 0x20;
                esp = esp.wrapping_add(0x20);
                fl_a = esp; fl_b = addo;
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x575C72; continue; }
                pc = 0x575C47;
                continue;
            }
            0x575C47 => {
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x20), (0x66B86C));
                if fl_a == 0 { pc = 0x575C5C; continue; }
                pc = 0x575C53;
                continue;
            }
            0x575C53 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575C59);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d399b(&mut r) { self.gen_bt.push(0x575C59); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575BC0, 0x575C59);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x575C5C;
                continue;
            }
            0x575C5C => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x34);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x575C72 => {
                fl_a = eax & eax; fl_b = 0;
                esi = 1;
                if fl_a == 0 { pc = 0x575D66; continue; }
                pc = 0x575C7F;
                continue;
            }
            0x575C7F => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x18);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575C8D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d4531(&mut r) { self.gen_bt.push(0x575C8D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575BC0, 0x575C8D);
                eax = self.m.r32(esp.wrapping_add(0x34));
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x575D66; continue; }
                pc = 0x575C9C;
                continue;
            }
            0x575C9C => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x1C);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575CAA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d4531(&mut r) { self.gen_bt.push(0x575CAA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575BC0, 0x575CAA);
                eax = self.m.r32(esp.wrapping_add(0x34));
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x575D66; continue; }
                pc = 0x575CB9;
                continue;
            }
            0x575CB9 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x20);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575CC7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d4531(&mut r) { self.gen_bt.push(0x575CC7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575BC0, 0x575CC7);
                eax = self.m.r32(esp.wrapping_add(0x34));
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x575D66; continue; }
                pc = 0x575CD6;
                continue;
            }
            0x575CD6 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x24);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575CE4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d4531(&mut r) { self.gen_bt.push(0x575CE4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575BC0, 0x575CE4);
                eax = self.m.r32(esp.wrapping_add(0x34));
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x575D66; continue; }
                pc = 0x575CEF;
                continue;
            }
            0x575CEF => {
                edx = self.m.r32(ebp.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575CFC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d4531(&mut r) { self.gen_bt.push(0x575CFC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575BC0, 0x575CFC);
                eax = self.m.r32(esp.wrapping_add(0x34));
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x575D66; continue; }
                pc = 0x575D07;
                continue;
            }
            0x575D07 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0x14));
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575D14);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d4531(&mut r) { self.gen_bt.push(0x575D14); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575BC0, 0x575D14);
                eax = self.m.r32(esp.wrapping_add(0x34));
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x575D66; continue; }
                pc = 0x575D1F;
                continue;
            }
            0x575D1F => {
                ecx = self.m.r32(ebp.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575D2C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d4531(&mut r) { self.gen_bt.push(0x575D2C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575BC0, 0x575D2C);
                eax = self.m.r32(esp.wrapping_add(0x34));
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x575D66; continue; }
                pc = 0x575D37;
                continue;
            }
            0x575D37 => {
                edi = self.m.r32(ebp.wrapping_add(0x1C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575D44);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d4531(&mut r) { self.gen_bt.push(0x575D44); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575BC0, 0x575D44);
                eax = self.m.r32(esp.wrapping_add(0x34));
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x575D66; continue; }
                pc = 0x575D4F;
                continue;
            }
            0x575D4F => {
                edx = self.m.r32(edi);
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0x20));
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575D63);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d4531(&mut r) { self.gen_bt.push(0x575D63); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575BC0, 0x575D63);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x575D66;
                continue;
            }
            0x575D66 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x24);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575D73);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f5f80(&mut r) { self.gen_bt.push(0x575D73); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575BC0, 0x575D73);
                edx = self.m.r32(ebp.wrapping_add(0x2C));
                self.m.w32(edx, (eax));
                edi = 0;
                fl_a = 0; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x24);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575D86);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f5f80(&mut r) { self.gen_bt.push(0x575D86); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575BC0, 0x575D86);
                ecx = self.m.r32(ebp.wrapping_add(0x28));
                self.m.w32(ecx, (eax));
                fl_a = self.m.r32(eax.wrapping_add(0xC)); fl_b = esi;
                if fl_a == fl_b { pc = 0x575D92; continue; }
                pc = 0x575D90;
                continue;
            }
            0x575D90 => {
                self.m.w32(ecx, (edi));
                pc = 0x575D92;
                continue;
            }
            0x575D92 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x24);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575D9E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f5f80(&mut r) { self.gen_bt.push(0x575D9E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575BC0, 0x575D9E);
                ecx = self.m.r32(ebp.wrapping_add(0x24));
                self.m.w32(ecx, (eax));
                fl_a = self.m.r32(eax.wrapping_add(0xC)); fl_b = esi;
                if fl_a == fl_b { pc = 0x575DAA; continue; }
                pc = 0x575DA8;
                continue;
            }
            0x575DA8 => {
                self.m.w32(ecx, (edi));
                pc = 0x575DAA;
                continue;
            }
            0x575DAA => {
                eax = self.m.r32(esp.wrapping_add(0x24));
                fl_a = eax; fl_b = edi;
                self.m.w32(esp.wrapping_add(0xC), (edi));
                if fl_a == fl_b { pc = 0x575DE1; continue; }
                pc = 0x575DB6;
                continue;
            }
            0x575DB6 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x14);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575DC3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d4531(&mut r) { self.gen_bt.push(0x575DC3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575BC0, 0x575DC3);
                eax = self.m.r32(esp.wrapping_add(0x34));
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x575DE1; continue; }
                pc = 0x575DCE;
                continue;
            }
            0x575DCE => {
                ecx = self.m.r32(ebp.wrapping_add(0x30));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575DDE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d4531(&mut r) { self.gen_bt.push(0x575DDE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575BC0, 0x575DDE);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x575DE1;
                continue;
            }
            0x575DE1 => {
                edx = self.m.r32(esp.wrapping_add(0xC));
                eax = self.m.r32(ebp.wrapping_add(0x30));
                self.m.w8(edx.wrapping_add(eax.wrapping_mul(1)), (0) as u8);
                eax = self.m.r32(esp.wrapping_add(0x24));
                fl_a = eax; fl_b = edi;
                self.m.w32(esp.wrapping_add(0xC), (edi));
                if fl_a == fl_b { pc = 0x575E23; continue; }
                pc = 0x575DF8;
                continue;
            }
            0x575DF8 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x14);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575E05);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d4531(&mut r) { self.gen_bt.push(0x575E05); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575BC0, 0x575E05);
                eax = self.m.r32(esp.wrapping_add(0x34));
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x575E23; continue; }
                pc = 0x575E10;
                continue;
            }
            0x575E10 => {
                edx = self.m.r32(esp.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0x34));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575E20);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d4531(&mut r) { self.gen_bt.push(0x575E20); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575BC0, 0x575E20);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x575E23;
                continue;
            }
            0x575E23 => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                edx = self.m.r32(ebp.wrapping_add(0x34));
                self.m.w8(ecx.wrapping_add(edx.wrapping_mul(1)), (0) as u8);
                eax = self.m.r32(esp.wrapping_add(0x24));
                fl_a = eax; fl_b = edi;
                self.m.w32(esp.wrapping_add(0x20), (0x66B86C));
                if fl_a == fl_b { pc = 0x575E47; continue; }
                pc = 0x575E3E;
                continue;
            }
            0x575E3E => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575E44);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d399b(&mut r) { self.gen_bt.push(0x575E44); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575BC0, 0x575E44);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x575E47;
                continue;
            }
            0x575E47 => {
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x34);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x575e60 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_575e60(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x575E60, 0);
        let mut pc = 0x575E60u32;
        loop {
            match pc {
            0x575E60 => {
                fl_a = esp; fl_b = 0x14;
                esp = esp.wrapping_sub(0x14);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x34));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x64DA70; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575E74);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3271(&mut r) { self.gen_bt.push(0x575E74); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575E60, 0x575E74);
                esi = eax;
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x575E85; continue; }
                pc = 0x575E7D;
                continue;
            }
            0x575E7D => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x2C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x575E85 => {
                eax = self.m.r32(esp.wrapping_add(0x40));
                edx = eax.wrapping_add(1);
                pc = 0x575E90;
                continue;
            }
            0x575E90 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x575E90; continue; }
                pc = 0x575E99;
                continue;
            }
            0x575E99 => {
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                self.m.w32(esp.wrapping_add(0x38), (eax));
                eax = self.m.r32(esp.wrapping_add(0x44));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = eax.wrapping_add(1);
                pc = 0x575EA7;
                continue;
            }
            0x575EA7 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x575EA7; continue; }
                pc = 0x575EB0;
                continue;
            }
            0x575EB0 => {
                ecx = self.m.r32(esp.wrapping_add(0x24));
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                ebp = eax;
                eax = self.m.r32(esp.wrapping_add(0x40));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x10), (ebp));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575EC6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57a830(&mut r) { self.gen_bt.push(0x575EC6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575E60, 0x575EC6);
                ecx = eax;
                eax = self.m.r32(ebx.wrapping_add(0x14));
                eax = eax.wrapping_mul(self.m.r32(ebx.wrapping_add(0xC)));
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
                eax = eax.wrapping_mul(self.m.r32(ebx.wrapping_add(0x18)));
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                eax = self.m.r32(edi.wrapping_add(0x14));
                eax = eax.wrapping_mul(self.m.r32(edi.wrapping_add(0xC)));
                let addo = 7;
                eax = eax.wrapping_add(7);
                fl_a = eax; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = self.m.r32(esp.wrapping_add(0x34));
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_mul(self.m.r32(edi.wrapping_add(0x18)));
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                ecx = self.m.r32(esp.wrapping_add(0x3C));
                eax = eax.wrapping_add(edx.wrapping_mul(8));
                edx = eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x3E);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x14), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575F15);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d5155(&mut r) { self.gen_bt.push(0x575F15); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575E60, 0x575F15);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575F1B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d7273(&mut r) { self.gen_bt.push(0x575F1B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575E60, 0x575F1B);
                ebp = eax;
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = ebp; fl_b = 0xFFFFFFFF;
                if fl_a == fl_b { pc = 0x575F49; continue; }
                pc = 0x575F25;
                continue;
            }
            0x575F25 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A360);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575F35);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x575F35); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575E60, 0x575F35);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A120);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575F3C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x575F3C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575E60, 0x575F3C);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A360);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575F49);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x575F49); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575E60, 0x575F49);
                pc = 0x575F49;
                continue;
            }
            0x575F49 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x66AF88; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575F58);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3b76(&mut r) { self.gen_bt.push(0x575F58); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575E60, 0x575F58);
                ebp = self.m.r32(esp.wrapping_add(0x50));
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(ebp.wrapping_add(0x18));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x2C);
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x34), (ecx));
                self.m.w32(esp.wrapping_add(0x38), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575F79);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3b76(&mut r) { self.gen_bt.push(0x575F79); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575E60, 0x575F79);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x40);
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575F88);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3b76(&mut r) { self.gen_bt.push(0x575F88); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575E60, 0x575F88);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x60);
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575F97);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3b76(&mut r) { self.gen_bt.push(0x575F97); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575E60, 0x575F97);
                let addo = 0x40;
                esp = esp.wrapping_add(0x40);
                fl_a = esp; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x34);
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575FA9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3b76(&mut r) { self.gen_bt.push(0x575FA9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575E60, 0x575FA9);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x48);
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575FB8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3b76(&mut r) { self.gen_bt.push(0x575FB8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575E60, 0x575FB8);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x5C);
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575FC7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3b76(&mut r) { self.gen_bt.push(0x575FC7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575E60, 0x575FC7);
                eax = self.m.r32(esp.wrapping_add(0x64));
                edx = self.m.r32(esp.wrapping_add(0x68));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax.wrapping_mul(8);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575FE0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3b76(&mut r) { self.gen_bt.push(0x575FE0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575E60, 0x575FE0);
                eax = self.m.r32(esp.wrapping_add(0x64));
                let addo = 0x40;
                esp = esp.wrapping_add(0x40);
                fl_a = esp; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575FF0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57a520(&mut r) { self.gen_bt.push(0x575FF0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575E60, 0x575FF0);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x575FFA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57a520(&mut r) { self.gen_bt.push(0x575FFA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575E60, 0x575FFA);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x576004);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57a520(&mut r) { self.gen_bt.push(0x576004); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575E60, 0x576004);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x44);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x576013);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3b76(&mut r) { self.gen_bt.push(0x576013); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575E60, 0x576013);
                edx = self.m.r32(esp.wrapping_add(0x4C));
                eax = self.m.r32(esp.wrapping_add(0x54));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x576025);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3b76(&mut r) { self.gen_bt.push(0x576025); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575E60, 0x576025);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x34);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x576034);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3b76(&mut r) { self.gen_bt.push(0x576034); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575E60, 0x576034);
                edx = self.m.r32(esp.wrapping_add(0x3C));
                eax = self.m.r32(esp.wrapping_add(0x78));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x576046);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3b76(&mut r) { self.gen_bt.push(0x576046); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575E60, 0x576046);
                let addo = 0x40;
                esp = esp.wrapping_add(0x40);
                fl_a = esp; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57604F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3eb5(&mut r) { self.gen_bt.push(0x57604F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575E60, 0x57604F);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x24), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x576059);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3792(&mut r) { self.gen_bt.push(0x576059); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575E60, 0x576059);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x576063);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d38a4(&mut r) { self.gen_bt.push(0x576063); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575E60, 0x576063);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x38);
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x576072);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3b76(&mut r) { self.gen_bt.push(0x576072); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575E60, 0x576072);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x576078);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3792(&mut r) { self.gen_bt.push(0x576078); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575E60, 0x576078);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57607E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d399b(&mut r) { self.gen_bt.push(0x57607E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x575E60, 0x57607E);
                let addo = 0x2C;
                esp = esp.wrapping_add(0x2C);
                fl_a = esp; fl_b = addo;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x2C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x576090 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_576090(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x576090, 0);
        let mut pc = 0x576090u32;
        loop {
            match pc {
            0x576090 => {
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ecx = eax;
                ecx = (ecx >> 16) | (edx.wrapping_shl(16));
                fl_a = ecx; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = ecx;
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ebx = eax;
                ebx = (ebx >> 16) | (edx.wrapping_shl(16));
                fl_a = ebx; fl_b = 0;
                eax = ecx;
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                ebp = eax.wrapping_add(eax.wrapping_mul(2));
                eax = ecx.wrapping_add(ecx.wrapping_mul(1));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = eax;
                fl_a = ecx; fl_b = ebx;
                ecx = ecx.wrapping_sub(ebx);
                eax = ebx;
                let addo = esi;
                ecx = ecx.wrapping_add(esi);
                fl_a = ecx; fl_b = addo;
                esi = self.m.r32(esp.wrapping_add(0x20));
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = ebp; fl_b = ebx;
                ebp = ebp.wrapping_sub(ebx);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = eax.wrapping_add(eax.wrapping_mul(2)).wrapping_add(0x40000);
                ecx = ecx.wrapping_add(ecx.wrapping_mul(2)).wrapping_add(0x10000);
                let addo = 0x10000;
                ebp = ebp.wrapping_add(0x10000);
                fl_a = ebp; fl_b = addo;
                edi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                let addo = 0x10;
                esi = esi.wrapping_add(0x10);
                fl_a = esi; fl_b = addo;
                pc = 0x5760EC;
                continue;
            }
            0x5760EC => {
                eax = self.m.r32(esi.wrapping_sub(8));
                { let p = (eax as i32 as i64) * (self.m.r32(esp.wrapping_add(0x14)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                ecx = eax;
                eax = self.m.r32(esi.wrapping_sub(0x10));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ebp as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(8));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                eax = self.m.r32(esi);
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (self.m.r32(esp.wrapping_add(0x18)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = 0x2AAAAAAB;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ecx = self.m.r32(esp.wrapping_add(0x28));
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(edi.wrapping_mul(4)), (eax));
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                fl_a = edi; fl_b = 2;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5760EC; continue; }
                pc = 0x576147;
                continue;
            }
            0x576147 => {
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
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x576160 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_576160(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x576160, 0);
        let mut pc = 0x576160u32;
        loop {
            match pc {
            0x576160 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x14));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx;
                edi = eax;
                eax = esi;
                let addo = 0x7F;
                esi = esi.wrapping_add(0x7F);
                fl_a = esi; fl_b = addo;
                let addo = 0x7F;
                ecx = ecx.wrapping_add(0x7F);
                fl_a = ecx; fl_b = addo;
                fl_c = (((esi as i32) >> (8 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (8 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                fl_c = (((ecx as i32) >> (8 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (8 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                fl_a = esi; fl_b = ecx;
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                self.m.w32(esp.wrapping_add(0x18), (edx));
                if fl_a != fl_b { pc = 0x576193; continue; }
                pc = 0x57618A;
                continue;
            }
            0x57618A => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x576193 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = edx;
                fl_a = ebp; fl_b = eax;
                ebp = ebp.wrapping_sub(eax);
                fl_c = ((ebx as u64) >> (32 - 8)) as u32 & 1;
                ebx = ebx.wrapping_shl(8 & 31);
                fl_a = ebx; fl_b = 0;
                fl_c = ((edi as u64) >> (32 - 8)) as u32 & 1;
                edi = edi.wrapping_shl(8 & 31);
                fl_a = edi; fl_b = 0;
                eax = ebx;
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ebp as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5761A3)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                ebp = ecx;
                fl_c = ((ecx as u64) >> (32 - 8)) as u32 & 1;
                ecx = ecx.wrapping_shl(8 & 31);
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                ecx = ecx.wrapping_sub(self.m.r32(esp.wrapping_add(0x1C)));
                edx = esi;
                fl_c = ((edx as u64) >> (32 - 8)) as u32 & 1;
                edx = edx.wrapping_shl(8 & 31);
                fl_a = edx; fl_b = 0;
                fl_a = edx; fl_b = self.m.r32(esp.wrapping_add(0x20));
                edx = edx.wrapping_sub(self.m.r32(esp.wrapping_add(0x20)));
                let addo = 0x80;
                ecx = ecx.wrapping_add(0x80);
                fl_a = ecx; fl_b = addo;
                let addo = 0x80;
                edx = edx.wrapping_add(0x80);
                fl_a = edx; fl_b = addo;
                fl_a = ebp; fl_b = esi;
                ebp = ebp.wrapping_sub(esi);
                edx = edx.wrapping_mul(eax);
                ecx = ecx.wrapping_mul(eax);
                let addo = edx;
                edi = edi.wrapping_add(edx);
                fl_a = edi; fl_b = addo;
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                let addo = ebx;
                ecx = ecx.wrapping_add(ebx);
                fl_a = ecx; fl_b = addo;
                eax = ebp;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebx = eax;
                ebx = ebx ^ edx;
                fl_a = ebx; fl_b = 0;
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebx; fl_b = edx;
                ebx = ebx.wrapping_sub(edx);
                fl_a = ebp & ebp; fl_b = 0;
                eax = (eax & !0xFF) | ((((fl_a as i32) >= 0) as u32) & 0xFF);
                let addo = 0x8000;
                edi = edi.wrapping_add(0x8000);
                fl_a = edi; fl_b = addo;
                eax = eax.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(1);
                ebp = eax;
                eax = ecx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ebx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5761F0)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = self.m.r32(esp.wrapping_add(0x24)); fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (ebp));
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                if fl_a == fl_b { pc = 0x576236; continue; }
                pc = 0x576201;
                continue;
            }
            0x576201 => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x57622C; continue; }
                pc = 0x576205;
                continue;
            }
            0x576205 => {
                eax = self.m.r32(esp.wrapping_add(0x28));
                ecx = self.m.r32(esp.wrapping_add(0x18));
                ecx = self.m.r32(ecx.wrapping_add(0x18));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = ebx; fl_b = 1;
                ebx = ebx.wrapping_sub(1);
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x576222);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x576222); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x576160, 0x576222);
                let addo = self.m.r32(esp.wrapping_add(0x1C));
                edi = edi.wrapping_add(self.m.r32(esp.wrapping_add(0x1C)));
                fl_a = edi; fl_b = addo;
                let addo = ebp;
                esi = esi.wrapping_add(ebp);
                fl_a = esi; fl_b = addo;
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a != 0 { pc = 0x576205; continue; }
                pc = 0x57622C;
                continue;
            }
            0x57622C => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x576236 => {
                fl_a = ebx & ebx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x20), (0));
                if fl_a == 0 { pc = 0x57628D; continue; }
                pc = 0x576242;
                continue;
            }
            0x576242 => {
                ebp = edi;
                fl_c = (((ebp as i32) >> (16 - 1)) as u32) & 1;
                ebp = (((ebp as i32) >> (0x10 & 31)) as u32);
                fl_a = ebp; fl_b = 0;
                pc = 0x576247;
                continue;
            }
            0x576247 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                ecx = self.m.r32(eax.wrapping_add(0x18));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x10));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = ebx; fl_b = 1;
                ebx = ebx.wrapping_sub(1);
                self.m.w32(esp.wrapping_add(0x2C), (ebp));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57625E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57625E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x576160, 0x57625E);
                let addo = self.m.r32(esp.wrapping_add(0x1C));
                edi = edi.wrapping_add(self.m.r32(esp.wrapping_add(0x1C)));
                fl_a = edi; fl_b = addo;
                let addo = eax;
                { let v = (self.m.r32(esp.wrapping_add(0x20)).wrapping_add(eax)); self.m.w32(esp.wrapping_add(0x20), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x20)); fl_b = addo;
                ebp = edi;
                fl_c = (((ebp as i32) >> (16 - 1)) as u32) & 1;
                ebp = (((ebp as i32) >> (0x10 & 31)) as u32);
                fl_a = ebp; fl_b = 0;
                fl_a = ebp; fl_b = self.m.r32(esp.wrapping_add(0x24));
                if fl_a == fl_b { pc = 0x576285; continue; }
                pc = 0x576271;
                continue;
            }
            0x576271 => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                ecx = self.m.r32(ecx.wrapping_add(0x18));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x10));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x576281);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x576281); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x576160, 0x576281);
                let addo = eax;
                { let v = (self.m.r32(esp.wrapping_add(0x20)).wrapping_add(eax)); self.m.w32(esp.wrapping_add(0x20), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x20)); fl_b = addo;
                pc = 0x576285;
                continue;
            }
            0x576285 => {
                let addo = self.m.r32(esp.wrapping_add(0x10));
                esi = esi.wrapping_add(self.m.r32(esp.wrapping_add(0x10)));
                fl_a = esi; fl_b = addo;
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a != 0 { pc = 0x576247; continue; }
                pc = 0x57628D;
                continue;
            }
            0x57628D => {
                eax = self.m.r32(esp.wrapping_add(0x20));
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
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5762a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5762a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5762A0, 0);
        let mut pc = 0x5762A0u32;
        loop {
            match pc {
            0x5762A0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x14));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x14));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                edi = ecx;
                ecx = ebx;
                let addo = 0x7F;
                esi = esi.wrapping_add(0x7F);
                fl_a = esi; fl_b = addo;
                let addo = 0x7F;
                ebx = ebx.wrapping_add(0x7F);
                fl_a = ebx; fl_b = addo;
                fl_c = (((esi as i32) >> (8 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (8 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                fl_c = (((ebx as i32) >> (8 - 1)) as u32) & 1;
                ebx = (((ebx as i32) >> (8 & 31)) as u32);
                fl_a = ebx; fl_b = 0;
                fl_a = esi; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x20), (eax));
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                if fl_a == fl_b { pc = 0x576369; continue; }
                pc = 0x5762CF;
                continue;
            }
            0x5762CF => {
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_c = ((ebp as u64) >> (32 - 8)) as u32 & 1;
                ebp = ebp.wrapping_shl(8 & 31);
                fl_a = ebp; fl_b = 0;
                fl_c = ((edi as u64) >> (32 - 8)) as u32 & 1;
                edi = edi.wrapping_shl(8 & 31);
                fl_a = edi; fl_b = 0;
                eax = ebp;
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5762DC)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                ecx = esi;
                fl_c = ((ecx as u64) >> (32 - 8)) as u32 & 1;
                ecx = ecx.wrapping_shl(8 & 31);
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x20));
                ecx = ecx.wrapping_sub(self.m.r32(esp.wrapping_add(0x20)));
                edx = ebx;
                let addo = 0x80;
                ecx = ecx.wrapping_add(0x80);
                fl_a = ecx; fl_b = addo;
                fl_c = ((edx as u64) >> (32 - 8)) as u32 & 1;
                edx = edx.wrapping_shl(8 & 31);
                fl_a = edx; fl_b = 0;
                fl_a = ebx; fl_b = esi;
                ebx = ebx.wrapping_sub(esi);
                ecx = ecx.wrapping_mul(eax);
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                ecx = edx;
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                ecx = ecx.wrapping_sub(self.m.r32(esp.wrapping_add(0x1C)));
                let addo = 0x80;
                ecx = ecx.wrapping_add(0x80);
                fl_a = ecx; fl_b = addo;
                ecx = ecx.wrapping_mul(eax);
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                let addo = ebp;
                ecx = ecx.wrapping_add(ebp);
                fl_a = ecx; fl_b = addo;
                ebp = ebx;
                eax = ebp;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebx = eax;
                ebx = ebx ^ edx;
                fl_a = ebx; fl_b = 0;
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebx; fl_b = edx;
                ebx = ebx.wrapping_sub(edx);
                fl_a = ebp & ebp; fl_b = 0;
                eax = (eax & !0xFF) | ((((fl_a as i32) >= 0) as u32) & 0xFF);
                let addo = 0x8000;
                edi = edi.wrapping_add(0x8000);
                fl_a = edi; fl_b = addo;
                eax = eax.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(1);
                ebp = eax;
                eax = ecx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ebx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x57632D)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = self.m.r32(esp.wrapping_add(0x24)); fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (ebp));
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                if fl_a == fl_b { pc = 0x576373; continue; }
                pc = 0x57633E;
                continue;
            }
            0x57633E => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x576369; continue; }
                pc = 0x576342;
                continue;
            }
            0x576342 => {
                eax = self.m.r32(esp.wrapping_add(0x28));
                ecx = self.m.r32(esp.wrapping_add(0x18));
                ecx = self.m.r32(ecx.wrapping_add(0x18));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = ebx; fl_b = 1;
                ebx = ebx.wrapping_sub(1);
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57635F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57635F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5762A0, 0x57635F);
                let addo = self.m.r32(esp.wrapping_add(0x1C));
                edi = edi.wrapping_add(self.m.r32(esp.wrapping_add(0x1C)));
                fl_a = edi; fl_b = addo;
                let addo = ebp;
                esi = esi.wrapping_add(ebp);
                fl_a = esi; fl_b = addo;
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a != 0 { pc = 0x576342; continue; }
                pc = 0x576369;
                continue;
            }
            0x576369 => {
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
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x576373 => {
                fl_a = ebx & ebx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x20), (0));
                if fl_a == 0 { pc = 0x5763CA; continue; }
                pc = 0x57637F;
                continue;
            }
            0x57637F => {
                ebp = edi;
                fl_c = (((ebp as i32) >> (16 - 1)) as u32) & 1;
                ebp = (((ebp as i32) >> (0x10 & 31)) as u32);
                fl_a = ebp; fl_b = 0;
                pc = 0x576384;
                continue;
            }
            0x576384 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                ecx = self.m.r32(eax.wrapping_add(0x18));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x10));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = ebx; fl_b = 1;
                ebx = ebx.wrapping_sub(1);
                self.m.w32(esp.wrapping_add(0x2C), (ebp));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57639B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57639B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5762A0, 0x57639B);
                let addo = self.m.r32(esp.wrapping_add(0x1C));
                edi = edi.wrapping_add(self.m.r32(esp.wrapping_add(0x1C)));
                fl_a = edi; fl_b = addo;
                let addo = eax;
                { let v = (self.m.r32(esp.wrapping_add(0x20)).wrapping_add(eax)); self.m.w32(esp.wrapping_add(0x20), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x20)); fl_b = addo;
                ebp = edi;
                fl_c = (((ebp as i32) >> (16 - 1)) as u32) & 1;
                ebp = (((ebp as i32) >> (0x10 & 31)) as u32);
                fl_a = ebp; fl_b = 0;
                fl_a = ebp; fl_b = self.m.r32(esp.wrapping_add(0x24));
                if fl_a == fl_b { pc = 0x5763C2; continue; }
                pc = 0x5763AE;
                continue;
            }
            0x5763AE => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                ecx = self.m.r32(ecx.wrapping_add(0x18));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x10));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5763BE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5763BE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5762A0, 0x5763BE);
                let addo = eax;
                { let v = (self.m.r32(esp.wrapping_add(0x20)).wrapping_add(eax)); self.m.w32(esp.wrapping_add(0x20), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x20)); fl_b = addo;
                pc = 0x5763C2;
                continue;
            }
            0x5763C2 => {
                let addo = self.m.r32(esp.wrapping_add(0x10));
                esi = esi.wrapping_add(self.m.r32(esp.wrapping_add(0x10)));
                fl_a = esi; fl_b = addo;
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a != 0 { pc = 0x576384; continue; }
                pc = 0x5763CA;
                continue;
            }
            0x5763CA => {
                eax = self.m.r32(esp.wrapping_add(0x20));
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
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5763e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5763e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5763E0, 0);
        let mut pc = 0x5763E0u32;
        loop {
            match pc {
            0x5763E0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x10));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                fl_c = (((ebx as i32) >> (8 - 1)) as u32) & 1;
                ebx = (((ebx as i32) >> (8 & 31)) as u32);
                fl_a = ebx; fl_b = 0;
                fl_c = (((esi as i32) >> (8 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (8 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                eax = ebx;
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebp = eax;
                fl_c = (((edi as i32) >> (8 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (8 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                ebp = ebp ^ edx;
                fl_a = ebp; fl_b = 0;
                fl_c = (((ecx as i32) >> (8 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (8 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                eax = edi;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_a = ebp; fl_b = edx;
                ebp = ebp.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = ebp;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x576433; continue; }
                pc = 0x576412;
                continue;
            }
            0x576412 => {
                eax = self.m.r32(esp.wrapping_add(0x24));
                edx = self.m.r32(esp.wrapping_add(0x20));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x18));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57642C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_576160(&mut r) { self.gen_bt.push(0x57642C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5763E0, 0x57642C);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x576433 => {
                edx = self.m.r32(esp.wrapping_add(0x24));
                eax = self.m.r32(esp.wrapping_add(0x20));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57644B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5762a0(&mut r) { self.gen_bt.push(0x57644B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5763E0, 0x57644B);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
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

    /// WA 0x576460 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_576460(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x576460, 0);
        let mut pc = 0x576460u32;
        loop {
            match pc {
            0x576460 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x10));
                esi = eax;
                fl_c = (((edi as i32) >> (8 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (8 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                fl_c = (((ebp as i32) >> (8 - 1)) as u32) & 1;
                ebp = (((ebp as i32) >> (8 & 31)) as u32);
                fl_a = ebp; fl_b = 0;
                fl_c = (((esi as i32) >> (8 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (8 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                fl_c = (((ecx as i32) >> (8 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (8 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                fl_a = edi; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x576489; continue; }
                pc = 0x57647D;
                continue;
            }
            0x57647D => {
                eax = edi;
                edi = ebp;
                ebp = eax;
                eax = esi;
                esi = ecx;
                ecx = eax;
                pc = 0x576489;
                continue;
            }
            0x576489 => {
                eax = edi;
                edx = ebp;
                let addo = 0x7F;
                edi = edi.wrapping_add(0x7F);
                fl_a = edi; fl_b = addo;
                let addo = 0x7F;
                ebp = ebp.wrapping_add(0x7F);
                fl_a = ebp; fl_b = addo;
                fl_c = (((edi as i32) >> (8 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (8 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                fl_c = (((ebp as i32) >> (8 - 1)) as u32) & 1;
                ebp = (((ebp as i32) >> (8 & 31)) as u32);
                fl_a = ebp; fl_b = 0;
                fl_a = edi; fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                self.m.w32(esp.wrapping_add(0x10), (edx));
                if fl_a == fl_b { pc = 0x576540; continue; }
                pc = 0x5764A9;
                continue;
            }
            0x5764A9 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = edx;
                fl_a = ebx; fl_b = eax;
                ebx = ebx.wrapping_sub(eax);
                fl_c = ((ecx as u64) >> (32 - 8)) as u32 & 1;
                ecx = ecx.wrapping_shl(8 & 31);
                fl_a = ecx; fl_b = 0;
                fl_c = ((esi as u64) >> (32 - 8)) as u32 & 1;
                esi = esi.wrapping_shl(8 & 31);
                fl_a = esi; fl_b = 0;
                eax = ecx;
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ebx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5764B9)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                ebx = ebp;
                fl_a = ebx; fl_b = edi;
                ebx = ebx.wrapping_sub(edi);
                edx = eax;
                eax = edi;
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x18));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x18)));
                let addo = 0x80;
                eax = eax.wrapping_add(0x80);
                fl_a = eax; fl_b = addo;
                eax = eax.wrapping_mul(edx);
                let addo = eax;
                esi = esi.wrapping_add(eax);
                fl_a = esi; fl_b = addo;
                eax = ebp;
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x14));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x14)));
                let addo = 0x8000;
                esi = esi.wrapping_add(0x8000);
                fl_a = esi; fl_b = addo;
                let addo = 0x80;
                eax = eax.wrapping_add(0x80);
                fl_a = eax; fl_b = addo;
                eax = eax.wrapping_mul(edx);
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ebx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5764F0)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = ebx & ebx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                if fl_a == 0 { pc = 0x57653F; continue; }
                pc = 0x5764FA;
                continue;
            }
            0x5764FA => {
                pc = 0x576500;
                continue;
            }
            0x576500 => {
                ebp = esi;
                fl_a = ebx; fl_b = 1;
                ebx = ebx.wrapping_sub(1);
                fl_c = (((ebp as i32) >> (16 - 1)) as u32) & 1;
                ebp = (((ebp as i32) >> (0x10 & 31)) as u32);
                fl_a = ebp; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x57650C; continue; }
                pc = 0x57650A;
                continue;
            }
            0x57650A => {
                ebp = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57650C;
                continue;
            }
            0x57650C => {
                ecx = self.m.r32(0x7749C8);
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x10));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x20), (eax));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57651F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57651F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x576460, 0x57651F);
                ecx = self.m.r32(0x7749C8);
                eax = eax ^ 1;
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x1C));
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x576534);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x576534); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x576460, 0x576534);
                let addo = self.m.r32(esp.wrapping_add(0x14));
                esi = esi.wrapping_add(self.m.r32(esp.wrapping_add(0x14)));
                fl_a = esi; fl_b = addo;
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a != 0 { pc = 0x576500; continue; }
                pc = 0x57653F;
                continue;
            }
            0x57653F => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x576540;
                continue;
            }
            0x576540 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x576550 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_576550(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x576550, 0);
        let mut pc = 0x576550u32;
        loop {
            match pc {
            0x576550 => {
                eax = self.m.r32(0x7749C8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(eax.wrapping_add(8));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(eax.wrapping_add(0x10));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(0x7749F0);
                fl_a = esi; fl_b = 3;
                esi = esi.wrapping_sub(3);
                fl_a = 0; fl_b = esi;
                esi = 0u32.wrapping_sub(esi);
                esi = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                esi = esi & 0xFFFFFFF1;
                fl_a = esi; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                let addo = 0x10;
                esi = esi.wrapping_add(0x10);
                fl_a = esi; fl_b = addo;
                fl_a = self.m.r32(0x7749C0); fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5765A9; continue; }
                pc = 0x57657C;
                continue;
            }
            0x57657C => {
                pc = 0x576580;
                continue;
            }
            0x576580 => {
                eax = self.m.r32(0x7749B0);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(0x7749C4);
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
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi.wrapping_add(ebx.wrapping_mul(1));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57659F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3670(&mut r) { self.gen_bt.push(0x57659F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x576550, 0x57659F);
                let addo = esi;
                edi = edi.wrapping_add(esi);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(0x7749C0);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x576580; continue; }
                pc = 0x5765A9;
                continue;
            }
            0x5765A9 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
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

    /// WA 0x5765b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5765b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5765B0, 0);
        let mut pc = 0x5765B0u32;
        loop {
            match pc {
            0x5765B0 => {
                fl_a = esp; fl_b = 0x78;
                esp = esp.wrapping_sub(0x78);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(0x778C0C);
                fl_a = esi & esi; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x10), (1));
                if fl_a == 0 { pc = 0x576689; continue; }
                pc = 0x5765CD;
                continue;
            }
            0x5765CD => {
                { let v = 0x66AF94; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5765D8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d692d(&mut r) { self.gen_bt.push(0x5765D8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5765B0, 0x5765D8);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = self.m.r32(0x7749B0); fl_b = 0;
                if fl_a == fl_b { pc = 0x576683; continue; }
                pc = 0x5765E8;
                continue;
            }
            0x5765E8 => {
                fl_a = (((self.m.r8(0x6B39C2) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                eax = self.m.r32(0x7749C4);
                ecx = self.m.r32(0x778C0C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(0x7749C0);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                { let v = 0x66AFD4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x576620; continue; }
                pc = 0x576614;
                continue;
            }
            0x576614 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x64946C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57661B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57661B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5765B0, 0x57661B);
                let addo = 0x28;
                esp = esp.wrapping_add(0x28);
                fl_a = esp; fl_b = addo;
                pc = 0x576683;
                continue;
            }
            0x576620 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x3FFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x576631);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d12f1(&mut r) { self.gen_bt.push(0x576631); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5765B0, 0x576631);
                eax = self.m.r32(0x7A0ED8);
                let addo = 0x30;
                esp = esp.wrapping_add(0x30);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x57664D; continue; }
                pc = 0x57663D;
                continue;
            }
            0x57663D => {
                let tgt = self.m.r32(0x61A2EC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x576643);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x576643); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5765B0, 0x576643);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x576648);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_592280(&mut r) { self.gen_bt.push(0x576648); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5765B0, 0x576648);
                self.m.w32(0x7A0ED8, (eax));
                pc = 0x57664D;
                continue;
            }
            0x57664D => {
                fl_a = (((self.m.r8(0x779428) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                ecx = 0x779428;
                if fl_a == fl_b { pc = 0x576674; continue; }
                pc = 0x57665B;
                continue;
            }
            0x57665B => {
                pc = 0x576660;
                continue;
            }
            0x576660 => {
                edx = (self.m.r8(ecx) as u32);
                edx = (edx & !0xFF) | (((self.m.r8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x100)) as u32)) & 0xFF);
                self.m.w8(ecx, ((edx & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x576660; continue; }
                pc = 0x576674;
                continue;
            }
            0x576674 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x649468);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x576680);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x576680); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5765B0, 0x576680);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x576683;
                continue;
            }
            0x576683 => {
                esi = self.m.r32(0x778C0C);
                pc = 0x576689;
                continue;
            }
            0x576689 => {
                ecx = self.m.r32(0x7749B8);
                ebp = self.m.r32(esp.wrapping_add(0x1C));
                eax = ecx.wrapping_sub(4);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5769FE; continue; }
                pc = 0x57669E;
                continue;
            }
            0x57669E => {
                { let v = ({ let a = 0x679780; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                ebx = 3;
                self.m.w32(esp.wrapping_add(0x14), (ebx));
                pc = 0x5766B5;
                continue;
            }
            0x5766AF => {
                esi = self.m.r32(0x778C0C);
                pc = 0x5766B5;
                continue;
            }
            0x5766B5 => {
                eax = ebx.wrapping_sub(3);
                { let v = ({ let a = 0x679778; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5766BF)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                edi = ebx.wrapping_sub(2);
                eax = self.m.r32(edx.wrapping_mul(8).wrapping_add(0x774BFC));
                edx = self.m.r32(edx.wrapping_mul(8).wrapping_add(0x774C00));
                self.m.w32(esp.wrapping_add(0x68), (eax));
                self.m.w32(esp.wrapping_add(0x6C), (edx));
                eax = edi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5766DD)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                eax = self.m.r32(edx.wrapping_mul(8).wrapping_add(0x774BFC));
                edx = self.m.r32(edx.wrapping_mul(8).wrapping_add(0x774C00));
                self.m.w32(esp.wrapping_add(0x70), (eax));
                self.m.w32(esp.wrapping_add(0x74), (edx));
                eax = ebx.wrapping_sub(1);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5766F9)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                eax = self.m.r32(edx.wrapping_mul(8).wrapping_add(0x774BFC));
                edx = self.m.r32(edx.wrapping_mul(8).wrapping_add(0x774C00));
                self.m.w32(esp.wrapping_add(0x78), (eax));
                self.m.w32(esp.wrapping_add(0x7C), (edx));
                eax = ebx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x576714)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = esi & esi; fl_b = 0;
                eax = self.m.r32(edx.wrapping_mul(8).wrapping_add(0x774BFC));
                ecx = self.m.r32(edx.wrapping_mul(8).wrapping_add(0x774C00));
                self.m.w32(esp.wrapping_add(0x80), (eax));
                self.m.w32(esp.wrapping_add(0x84), (ecx));
                if fl_a == 0 { pc = 0x57696B; continue; }
                pc = 0x57673A;
                continue;
            }
            0x57673A => {
                { let v = (self.m.r32(esp.wrapping_add(0x70)) as i32 as f64); self.fpu.push(v); }
                fl_a = esp; fl_b = 0x30;
                esp = esp.wrapping_sub(0x30);
                fl_a = (((self.m.r8(0x6B39C2) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                { let v = self.fpu[self.fpu.len() - 1 - 2] * self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 2] = v; }
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp.wrapping_add(0x70); self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                { let v = (self.m.r32(esp.wrapping_add(0xA4)) as i32 as f64); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 3] * self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 3] = v; }
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp.wrapping_add(0x88); self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                { let v = (self.m.r32(esp.wrapping_add(0xA8)) as i32 as f64); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 4] * self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 4] = v; }
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp.wrapping_add(0x68); self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                { let v = (self.m.r32(esp.wrapping_add(0xAC)) as i32 as f64); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 5] * self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 5] = v; }
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp.wrapping_add(0x80); self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                { let v = (self.m.r32(esp.wrapping_add(0xB0)) as i32 as f64); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 6] * self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 6] = v; }
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp.wrapping_add(0x78); self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                { let v = (self.m.r32(esp.wrapping_add(0xB4)) as i32 as f64); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 6] * self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 6] = v; }
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp.wrapping_add(0x90); self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                { let v = (self.m.r32(esp.wrapping_add(0x98)) as i32 as f64); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 6] * self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 6] = v; }
                { let v = self.fpu[self.fpu.len() - 1 - 4]; self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 6] * self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 6] = v; }
                { let v = self.fpu[self.fpu.len() - 1 - 1] + self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                self.fpu.pop();
                { let v = self.fpu[self.fpu.len() - 1 - 2] + self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 2] = v; }
                { let v = ({ let a = 0x679770; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 1] * self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                { let n = self.fpu.len(); self.fpu.swap(n - 1, n - 1 - 1); }
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp.wrapping_add(0x60); self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                { let v = (self.m.r32(esp.wrapping_add(0x9C)) as i32 as f64); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 7] * self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 7] = v; }
                self.fpu.pop();
                { let v = self.fpu[self.fpu.len() - 1 - 3]; self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 6] * self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 6] = v; }
                self.fpu.pop();
                { let n = self.fpu.len(); self.fpu.swap(n - 1, n - 1 - 6); }
                { let v = self.fpu[self.fpu.len() - 1 - 5] + self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 5] = v; }
                self.fpu.pop();
                { let v = self.fpu[self.fpu.len() - 1 - 4] + self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 4] = v; }
                { let n = self.fpu.len(); self.fpu.swap(n - 1, n - 1 - 4); }
                { let v = self.fpu[self.fpu.len() - 1 - 5] * self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 5] = v; }
                self.fpu.pop();
                { let v = self.fpu[self.fpu.len() - 1 - 2]; self.fpu.push(v); }
                { let v = ({ let a = 0x6796B0; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 1] * self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                { let n = self.fpu.len(); self.fpu.swap(n - 1, n - 1 - 1); }
                { let v = self.fpu[self.fpu.len() - 1 - 2] + self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 2] = v; }
                { let v = ({ let a = 0x679768; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 1] * self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                { let n = self.fpu.len(); self.fpu.swap(n - 1, n - 1 - 1); }
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp.wrapping_add(0x58); self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                { let v = self.fpu[self.fpu.len() - 1 - 3]; self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 2] * self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 2] = v; }
                { let v = self.fpu[self.fpu.len() - 1 - 6] + self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 6] = v; }
                { let v = self.fpu[self.fpu.len() - 1 - 1] * self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                { let n = self.fpu.len(); self.fpu.swap(n - 1, n - 1 - 3); }
                { let v = self.fpu[self.fpu.len() - 1 - 2] * self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 2] = v; }
                { let v = self.fpu[self.fpu.len() - 1 - 5] + self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 5] = v; }
                self.fpu.pop();
                { let v = self.fpu[self.fpu.len() - 1 - 4] * self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 4] = v; }
                { let n = self.fpu.len(); self.fpu.swap(n - 1, n - 1 - 5); }
                { let v = self.fpu[self.fpu.len() - 1 - 1] * self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                self.fpu.pop();
                { let v = self.fpu[self.fpu.len() - 1 - 2] + self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 2] = v; }
                self.fpu.pop();
                { let n = self.fpu.len(); self.fpu.swap(n - 1, n - 1 - 1); }
                { let v = self.fpu[self.fpu.len() - 1 - 3] * self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 3] = v; }
                self.fpu.pop();
                { let n = self.fpu.len(); self.fpu.swap(n - 1, n - 1 - 2); }
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp.wrapping_add(0x28); self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp.wrapping_add(0x20); self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp.wrapping_add(0x18); self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                { let v = ({ let a = esp.wrapping_add(0x58); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp.wrapping_add(0x10); self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp.wrapping_add(8); self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                { let v = ({ let a = esp.wrapping_add(0x60); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp; self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                { let v = 0x66AFF4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x576838; continue; }
                pc = 0x57682C;
                continue;
            }
            0x57682C => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x64946C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x576833);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x576833); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5765B0, 0x576833);
                let addo = 0x38;
                esp = esp.wrapping_add(0x38);
                fl_a = esp; fl_b = addo;
                pc = 0x576896;
                continue;
            }
            0x576838 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x3FFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x576849);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d12f1(&mut r) { self.gen_bt.push(0x576849); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5765B0, 0x576849);
                eax = self.m.r32(0x7A0ED8);
                let addo = 0x40;
                esp = esp.wrapping_add(0x40);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x576865; continue; }
                pc = 0x576855;
                continue;
            }
            0x576855 => {
                let tgt = self.m.r32(0x61A2EC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57685B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57685B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5765B0, 0x57685B);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x576860);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_592280(&mut r) { self.gen_bt.push(0x576860); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5765B0, 0x576860);
                self.m.w32(0x7A0ED8, (eax));
                pc = 0x576865;
                continue;
            }
            0x576865 => {
                fl_a = (((self.m.r8(0x779428) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                ecx = 0x779428;
                if fl_a == fl_b { pc = 0x576887; continue; }
                pc = 0x576873;
                continue;
            }
            0x576873 => {
                edx = (self.m.r8(ecx) as u32);
                edx = (edx & !0xFF) | (((self.m.r8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x100)) as u32)) & 0xFF);
                self.m.w8(ecx, ((edx & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x576873; continue; }
                pc = 0x576887;
                continue;
            }
            0x576887 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x649468);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x576893);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x576893); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5765B0, 0x576893);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x576896;
                continue;
            }
            0x576896 => {
                eax = self.m.r32(0x7749B8);
                let addo = 0xFFFFFFFC;
                eax = eax.wrapping_add(0xFFFFFFFC);
                fl_a = eax; fl_b = addo;
                fl_a = edi; fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5768FD; continue; }
                pc = 0x5768A2;
                continue;
            }
            0x5768A2 => {
                { let v = ({ let a = esp.wrapping_add(0x38); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                eax = self.m.r32(0x778C0C);
                { let v = ({ let a = 0x679778; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                fl_a = (((self.m.r8(0x6B39C2) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                { let v = self.fpu[self.fpu.len() - 1 - 1] * self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                { let n = self.fpu.len(); self.fpu.swap(n - 1, n - 1 - 1); }
                esi = eax;
                { let v = self.fpu[self.fpu.len() - 1 - 0] + ({ let a = esp.wrapping_add(0x50); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                { let v = self.fpu[self.fpu.len() - 1 - 0] + ({ let a = esp.wrapping_add(0x58); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                { let v = ({ let a = 0x679770; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 1] * self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                { let v = ({ let a = esp.wrapping_add(0x60); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 3] * self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 3] = v; }
                self.fpu.pop();
                { let n = self.fpu.len(); self.fpu.swap(n - 1, n - 1 - 2); }
                { let v = self.fpu[self.fpu.len() - 1 - 0] + ({ let a = esp.wrapping_add(0x68); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                { let v = self.fpu[self.fpu.len() - 1 - 0] + ({ let a = esp.wrapping_add(0x70); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                { let v = self.fpu[self.fpu.len() - 1 - 2] * self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 2] = v; }
                self.fpu.pop();
                { let n = self.fpu.len(); self.fpu.swap(n - 1, n - 1 - 1); }
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp.wrapping_add(8); self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp; self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                { let v = 0x66B020; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x576905; continue; }
                pc = 0x5768F3;
                continue;
            }
            0x5768F3 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x64946C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5768FA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5768FA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5765B0, 0x5768FA);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                pc = 0x5768FD;
                continue;
            }
            0x5768FD => {
                { let v = ({ let a = 0x679780; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                pc = 0x57696D;
                continue;
            }
            0x576905 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x3FFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x576916);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d12f1(&mut r) { self.gen_bt.push(0x576916); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5765B0, 0x576916);
                eax = self.m.r32(0x7A0ED8);
                let addo = 0x20;
                esp = esp.wrapping_add(0x20);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x576932; continue; }
                pc = 0x576922;
                continue;
            }
            0x576922 => {
                let tgt = self.m.r32(0x61A2EC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x576928);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x576928); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5765B0, 0x576928);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57692D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_592280(&mut r) { self.gen_bt.push(0x57692D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5765B0, 0x57692D);
                self.m.w32(0x7A0ED8, (eax));
                pc = 0x576932;
                continue;
            }
            0x576932 => {
                fl_a = (((self.m.r8(0x779428) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                ecx = 0x779428;
                if fl_a == fl_b { pc = 0x576954; continue; }
                pc = 0x576940;
                continue;
            }
            0x576940 => {
                edx = (self.m.r8(ecx) as u32);
                edx = (edx & !0xFF) | (((self.m.r8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x100)) as u32)) & 0xFF);
                self.m.w8(ecx, ((edx & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x576940; continue; }
                pc = 0x576954;
                continue;
            }
            0x576954 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x649468);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x576960);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x576960); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5765B0, 0x576960);
                { let v = ({ let a = 0x679780; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x57696D;
                continue;
            }
            0x57696B => {
                { let v = self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 0] = v; }
                self.fpu.pop();
                pc = 0x57696D;
                continue;
            }
            0x57696D => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57696F;
                continue;
            }
            0x57696F => {
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 0;
                ecx = esp.wrapping_add(0x68);
                if fl_a == fl_b { pc = 0x5769A1; continue; }
                pc = 0x57697A;
                continue;
            }
            0x57697A => {
                eax = esp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                self.m.w32(esp.wrapping_add(0x18), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57698F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_576090(&mut r) { self.gen_bt.push(0x57698F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5765B0, 0x57698F);
                edx = self.m.r32(esp.wrapping_add(0x20));
                ebp = self.m.r32(esp.wrapping_add(0x24));
                self.m.w32(esp.wrapping_add(0x18), (edx));
                self.m.w32(esp.wrapping_add(0x1C), (ebp));
                pc = 0x5769D3;
                continue;
            }
            0x5769A1 => {
                edi = self.m.r32(esp.wrapping_add(0x18));
                { let v = self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 0] = v; }
                self.fpu.pop();
                eax = esp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                ebx = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5769B6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_576090(&mut r) { self.gen_bt.push(0x5769B6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5765B0, 0x5769B6);
                edx = self.m.r32(esp.wrapping_add(0x18));
                ebp = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5769C9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_576460(&mut r) { self.gen_bt.push(0x5769C9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5765B0, 0x5769C9);
                { let v = ({ let a = 0x679780; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                ebx = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x5769D3;
                continue;
            }
            0x5769D3 => {
                let addo = 0x3333;
                esi = esi.wrapping_add(0x3333);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57696F; continue; }
                pc = 0x5769E1;
                continue;
            }
            0x5769E1 => {
                ecx = self.m.r32(0x7749B8);
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                eax = ebx.wrapping_sub(3);
                edx = ecx.wrapping_sub(4);
                fl_a = eax; fl_b = edx;
                self.m.w32(esp.wrapping_add(0x14), (ebx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5766AF; continue; }
                pc = 0x5769FC;
                continue;
            }
            0x5769FC => {
                { let v = self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 0] = v; }
                self.fpu.pop();
                pc = 0x5769FE;
                continue;
            }
            0x5769FE => {
                fl_a = self.m.r32(esp.wrapping_add(0x8C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x576A1D; continue; }
                pc = 0x576A08;
                continue;
            }
            0x576A08 => {
                eax = self.m.r32(esp.wrapping_add(0x20));
                ecx = self.m.r32(esp.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x576A1D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_576460(&mut r) { self.gen_bt.push(0x576A1D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5765B0, 0x576A1D);
                pc = 0x576A1D;
                continue;
            }
            0x576A1D => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x576A22);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_576550(&mut r) { self.gen_bt.push(0x576A22); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5765B0, 0x576A22);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x78;
                esp = esp.wrapping_add(0x78);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x576a30 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_576a30(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x576A30, 0);
        let mut pc = 0x576A30u32;
        loop {
            match pc {
            0x576A30 => {
                fl_a = esp; fl_b = 0x41C;
                esp = esp.wrapping_sub(0x41C);
                ecx = self.m.r32(0x7749E0);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(ecx.wrapping_add(0x18));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x10), (ebp));
                self.m.w32(esp.wrapping_add(0x14), (ebp));
                self.m.w32(esp.wrapping_add(0x18), (0xFFFFFFFF));
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x576A55;
                continue;
            }
            0x576A55 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebp & ebp; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x576A80; continue; }
                pc = 0x576A5B;
                continue;
            }
            0x576A5B => {
                pc = 0x576A66;
                continue;
            }
            0x576A60 => {
                ecx = self.m.r32(0x7749E0);
                pc = 0x576A66;
                continue;
            }
            0x576A66 => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x10));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x576A6F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x576A6F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x576A30, 0x576A6F);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x576A7A; continue; }
                pc = 0x576A73;
                continue;
            }
            0x576A73 => {
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = ebp;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x576A60; continue; }
                pc = 0x576A7A;
                continue;
            }
            0x576A7A => {
                ecx = self.m.r32(0x7749E0);
                pc = 0x576A80;
                continue;
            }
            0x576A80 => {
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(esp.wrapping_add(esi.wrapping_mul(8)).wrapping_add(0x2C), (ebx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x576A8E; continue; }
                pc = 0x576A8A;
                continue;
            }
            0x576A8A => {
                self.m.w32(esp.wrapping_add(0x14), (ebx));
                pc = 0x576A8E;
                continue;
            }
            0x576A8E => {
                edi = ebp.wrapping_sub(1);
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x576ABE; continue; }
                pc = 0x576A95;
                continue;
            }
            0x576A95 => {
                pc = 0x576AA6;
                continue;
            }
            0x576AA0 => {
                ecx = self.m.r32(0x7749E0);
                pc = 0x576AA6;
                continue;
            }
            0x576AA6 => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x576AAF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x576AAF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x576A30, 0x576AAF);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x576AB8; continue; }
                pc = 0x576AB3;
                continue;
            }
            0x576AB3 => {
                fl_a = edi; fl_b = 1;
                edi = edi.wrapping_sub(1);
                if (fl_a.wrapping_sub(fl_b) as i32) >= 0 { pc = 0x576AA0; continue; }
                pc = 0x576AB8;
                continue;
            }
            0x576AB8 => {
                ecx = self.m.r32(0x7749E0);
                pc = 0x576ABE;
                continue;
            }
            0x576ABE => {
                self.m.w32(esp.wrapping_add(esi.wrapping_mul(8)).wrapping_add(0x30), (edi));
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = 0x40;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x576A55; continue; }
                pc = 0x576ACA;
                continue;
            }
            0x576ACA => {
                fl_a = esi; fl_b = 0x80;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x576B47; continue; }
                pc = 0x576AD2;
                continue;
            }
            0x576AD2 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebp & ebp; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x576B00; continue; }
                pc = 0x576AD8;
                continue;
            }
            0x576AD8 => {
                pc = 0x576AE6;
                continue;
            }
            0x576AE0 => {
                ecx = self.m.r32(0x7749E0);
                pc = 0x576AE6;
                continue;
            }
            0x576AE6 => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x576AEF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x576AEF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x576A30, 0x576AEF);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x576AFA; continue; }
                pc = 0x576AF3;
                continue;
            }
            0x576AF3 => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = ebp;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x576AE0; continue; }
                pc = 0x576AFA;
                continue;
            }
            0x576AFA => {
                ecx = self.m.r32(0x7749E0);
                pc = 0x576B00;
                continue;
            }
            0x576B00 => {
                ebx = ebp.wrapping_sub(1);
                fl_a = ebx & ebx; fl_b = 0;
                self.m.w32(esp.wrapping_add(esi.wrapping_mul(8)).wrapping_add(0x2C), (edi));
                if (fl_a as i32) < 0 { pc = 0x576B2E; continue; }
                pc = 0x576B0B;
                continue;
            }
            0x576B0B => {
                pc = 0x576B16;
                continue;
            }
            0x576B10 => {
                ecx = self.m.r32(0x7749E0);
                pc = 0x576B16;
                continue;
            }
            0x576B16 => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x10));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x576B1F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x576B1F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x576A30, 0x576B1F);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x576B28; continue; }
                pc = 0x576B23;
                continue;
            }
            0x576B23 => {
                fl_a = ebx; fl_b = 1;
                ebx = ebx.wrapping_sub(1);
                if (fl_a.wrapping_sub(fl_b) as i32) >= 0 { pc = 0x576B10; continue; }
                pc = 0x576B28;
                continue;
            }
            0x576B28 => {
                ecx = self.m.r32(0x7749E0);
                pc = 0x576B2E;
                continue;
            }
            0x576B2E => {
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x18));
                self.m.w32(esp.wrapping_add(esi.wrapping_mul(8)).wrapping_add(0x30), (ebx));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x576B3C; continue; }
                pc = 0x576B38;
                continue;
            }
            0x576B38 => {
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                pc = 0x576B3C;
                continue;
            }
            0x576B3C => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = 0x80;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x576AD2; continue; }
                pc = 0x576B47;
                continue;
            }
            0x576B47 => {
                ecx = ecx | 0xFFFFFFFF;
                fl_a = ecx; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x430)); fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x576B96; continue; }
                pc = 0x576B53;
                continue;
            }
            0x576B53 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x576B60;
                continue;
            }
            0x576B60 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                fl_a = self.m.r32(esp.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x2C)); fl_b = ecx;
                { let v = (self.m.r32(esp.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x2C)).wrapping_sub(ecx)); self.m.w32(esp.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x2C), v); }
                fl_a = self.m.r32(esp.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x30)); fl_b = ecx;
                { let v = (self.m.r32(esp.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x30)).wrapping_sub(ecx)); self.m.w32(esp.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x30), v); }
                ecx = self.m.r32(esp.wrapping_add(0x18));
                edx = ebp;
                fl_a = edx; fl_b = ecx;
                edx = edx.wrapping_sub(ecx);
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                let addo = edx;
                { let v = (self.m.r32(esp.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x22C)).wrapping_add(edx)); self.m.w32(esp.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x22C), v); }
                fl_a = self.m.r32(esp.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x22C)); fl_b = addo;
                edx = ebp;
                fl_a = edx; fl_b = ecx;
                edx = edx.wrapping_sub(ecx);
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                let addo = edx;
                { let v = (self.m.r32(esp.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x230)).wrapping_add(edx)); self.m.w32(esp.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x230), v); }
                fl_a = self.m.r32(esp.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x230)); fl_b = addo;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x40;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x576B60; continue; }
                pc = 0x576B94;
                continue;
            }
            0x576B94 => {
                pc = 0x576BC2;
                continue;
            }
            0x576B96 => {
                let addo = 0xFFFFFFFF;
                ebp = ebp.wrapping_add(0xFFFFFFFF);
                fl_a = ebp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (0));
                self.m.w32(esp.wrapping_add(0x18), (ebp));
                eax = 0x40;
                pc = 0x576BB0;
                continue;
            }
            0x576BB0 => {
                let addo = ecx;
                { let v = (self.m.r32(esp.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x2C)).wrapping_add(ecx)); self.m.w32(esp.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x2C), v); }
                fl_a = self.m.r32(esp.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x2C)); fl_b = addo;
                let addo = ecx;
                { let v = (self.m.r32(esp.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x30)).wrapping_add(ecx)); self.m.w32(esp.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x30), v); }
                fl_a = self.m.r32(esp.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x30)); fl_b = addo;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x80;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x576BB0; continue; }
                pc = 0x576BC2;
                continue;
            }
            0x576BC2 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(0x7749C0); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x576DD6; continue; }
                pc = 0x576BD0;
                continue;
            }
            0x576BD0 => {
                ebp = self.m.r32(0x7749C4);
                let addo = 0xFFFFFFFF;
                ebp = ebp.wrapping_add(0xFFFFFFFF);
                fl_a = ebp; fl_b = addo;
                fl_a = ebp & ebp; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x576DC7; continue; }
                pc = 0x576BE1;
                continue;
            }
            0x576BE1 => {
                ecx = self.m.r32(0x7749C8);
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x10));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x576BF0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x576BF0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x576A30, 0x576BF0);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x576C0E; continue; }
                pc = 0x576BF4;
                continue;
            }
            0x576BF4 => {
                fl_a = ebp & ebp; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x576C0E; continue; }
                pc = 0x576BF8;
                continue;
            }
            0x576BF8 => {
                ecx = self.m.r32(0x7749C8);
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x10));
                fl_a = ebp; fl_b = 1;
                ebp = ebp.wrapping_sub(1);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x576C0A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x576C0A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x576A30, 0x576C0A);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x576BF4; continue; }
                pc = 0x576C0E;
                continue;
            }
            0x576C0E => {
                ecx = self.m.r32(0x7749C8);
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x10));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebp;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x24), (edi));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x576C23);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x576C23); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x576A30, 0x576C23);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x576C45; continue; }
                pc = 0x576C27;
                continue;
            }
            0x576C27 => {
                fl_a = ebp & ebp; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x576CE4; continue; }
                pc = 0x576C2F;
                continue;
            }
            0x576C2F => {
                ecx = self.m.r32(0x7749C8);
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x10));
                fl_a = ebp; fl_b = 1;
                ebp = ebp.wrapping_sub(1);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x576C41);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x576C41); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x576A30, 0x576C41);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x576C27; continue; }
                pc = 0x576C45;
                continue;
            }
            0x576C45 => {
                fl_a = ebp & ebp; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x576CE4; continue; }
                pc = 0x576C4D;
                continue;
            }
            0x576C4D => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x576CE4; continue; }
                pc = 0x576C59;
                continue;
            }
            0x576C59 => {
                eax = edi;
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x20), (eax));
                pc = 0x576C74;
                continue;
            }
            0x576C70 => {
                eax = self.m.r32(esp.wrapping_add(0x20));
                pc = 0x576C74;
                continue;
            }
            0x576C74 => {
                fl_a = esi; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x576CE4; continue; }
                pc = 0x576C78;
                continue;
            }
            0x576C78 => {
                eax = ebx;
                eax = eax & 0x3F;
                fl_a = eax; fl_b = 0;
                fl_a = esi; fl_b = self.m.r32(esp.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x2C));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x576C9A; continue; }
                pc = 0x576C83;
                continue;
            }
            0x576C83 => {
                ecx = self.m.r32(0x7749C8);
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x14));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esi.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(1);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x576C98);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x576C98); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x576A30, 0x576C98);
                pc = 0x576CDB;
                continue;
            }
            0x576C9A => {
                fl_a = esi; fl_b = self.m.r32(esp.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x30));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x576CDB; continue; }
                pc = 0x576CA0;
                continue;
            }
            0x576CA0 => {
                ecx = self.m.r32(0x7749C8);
                edi = self.m.r32(ecx);
                ecx = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(0x7749E0);
                edx = self.m.r32(edx);
                edx = self.m.r32(edx.wrapping_add(0x10));
                let addo = esi;
                ecx = ecx.wrapping_add(esi);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(0x7749E0);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x14;
                edi = edi.wrapping_add(0x14);
                fl_a = edi; fl_b = addo;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x576CC6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x576CC6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x576A30, 0x576CC6);
                ecx = self.m.r32(0x7749C8);
                edx = self.m.r32(edi);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(1);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x576CD7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x576CD7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x576A30, 0x576CD7);
                edi = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x576CDB;
                continue;
            }
            0x576CDB => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = self.m.r32(esp.wrapping_add(0x10));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x576C70; continue; }
                pc = 0x576CE4;
                continue;
            }
            0x576CE4 => {
                eax = self.m.r32(0x7749C4);
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                fl_a = edi; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x576DBF; continue; }
                pc = 0x576CF4;
                continue;
            }
            0x576CF4 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = ecx;
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x576DBF; continue; }
                pc = 0x576D04;
                continue;
            }
            0x576D04 => {
                esi = self.m.r32(esp.wrapping_add(0x10));
                eax = edi;
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = eax;
                eax = self.m.r32(esp.wrapping_add(0x18));
                fl_c = (((edx as i32) >> (1 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (1 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = 0xFFFFFFFF;
                esi = esi.wrapping_add(0xFFFFFFFF);
                fl_a = esi; fl_b = addo;
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                self.m.w32(esp.wrapping_add(0x24), (edx));
                self.m.w32(esp.wrapping_add(0x20), (esi));
                self.m.w32(esp.wrapping_add(0x28), (eax));
                pc = 0x576D34;
                continue;
            }
            0x576D30 => {
                edx = self.m.r32(esp.wrapping_add(0x24));
                pc = 0x576D34;
                continue;
            }
            0x576D34 => {
                fl_a = ecx; fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x576DBF; continue; }
                pc = 0x576D3C;
                continue;
            }
            0x576D3C => {
                eax = ebx;
                eax = eax & 0x3F;
                fl_a = eax; fl_b = 0;
                fl_a = esi; fl_b = self.m.r32(esp.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x230));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x576D5D; continue; }
                pc = 0x576D4A;
                continue;
            }
            0x576D4A => {
                ecx = self.m.r32(0x7749C8);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x576D5B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x576D5B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x576A30, 0x576D5B);
                pc = 0x576DA0;
                continue;
            }
            0x576D5D => {
                fl_a = esi; fl_b = self.m.r32(esp.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x22C));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x576DA0; continue; }
                pc = 0x576D66;
                continue;
            }
            0x576D66 => {
                ecx = self.m.r32(0x7749C8);
                esi = self.m.r32(ecx);
                ecx = self.m.r32(esp.wrapping_add(0x28));
                edx = self.m.r32(0x7749E0);
                edx = self.m.r32(edx);
                edx = self.m.r32(edx.wrapping_add(0x10));
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(0x7749E0);
                let addo = 0x40;
                eax = eax.wrapping_add(0x40);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x14;
                esi = esi.wrapping_add(0x14);
                fl_a = esi; fl_b = addo;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x576D8F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x576D8F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x576A30, 0x576D8F);
                ecx = self.m.r32(0x7749C8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x576D9C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x576D9C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x576A30, 0x576D9C);
                esi = self.m.r32(esp.wrapping_add(0x20));
                pc = 0x576DA0;
                continue;
            }
            0x576DA0 => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = esi; fl_b = 1;
                esi = esi.wrapping_sub(1);
                fl_a = edi; fl_b = 1;
                edi = edi.wrapping_sub(1);
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                self.m.w32(esp.wrapping_add(0x20), (esi));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x576D30; continue; }
                pc = 0x576DBF;
                continue;
            }
            0x576DBF => {
                fl_a = ebp & ebp; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x576BE1; continue; }
                pc = 0x576DC7;
                continue;
            }
            0x576DC7 => {
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = self.m.r32(0x7749C0);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x576BD0; continue; }
                pc = 0x576DD6;
                continue;
            }
            0x576DD6 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x41C;
                esp = esp.wrapping_add(0x41C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x576df0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_576df0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x576DF0, 0);
        let mut pc = 0x576DF0u32;
        loop {
            match pc {
            0x576DF0 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                eax = self.m.r32(0x7749D8);
                ecx = self.m.r32(eax.wrapping_add(8));
                eax = self.m.r32(0x7749C8);
                edx = self.m.r32(eax.wrapping_add(0x10));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(eax.wrapping_add(8));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(0x7749C4); fl_b = ebp;
                self.m.w32(esp.wrapping_add(8), (ecx));
                self.m.w32(esp.wrapping_add(0xC), (edx));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x576E80; continue; }
                pc = 0x576E1A;
                continue;
            }
            0x576E1A => {
                eax = self.m.r32(0x7749C0);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x576E21;
                continue;
            }
            0x576E21 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x576E6F; continue; }
                pc = 0x576E27;
                continue;
            }
            0x576E27 => {
                esi = self.m.r32(esp.wrapping_add(0x10));
                edx = ebp;
                edx = edx & 0xFF;
                fl_a = edx; fl_b = 0;
                fl_c = ((edx as u64) >> (32 - 8)) as u32 & 1;
                edx = edx.wrapping_shl(8 & 31);
                fl_a = edx; fl_b = 0;
                edi = edx.wrapping_add(esi.wrapping_mul(1));
                pc = 0x576E40;
                continue;
            }
            0x576E40 => {
                esi = ecx.wrapping_add(0x100);
                fl_a = esi; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x576E4C; continue; }
                pc = 0x576E4A;
                continue;
            }
            0x576E4A => {
                esi = eax;
                pc = 0x576E4C;
                continue;
            }
            0x576E4C => {
                eax = esi;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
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
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx.wrapping_add(ecx.wrapping_mul(1));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x576E64);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b36b8(&mut r) { self.gen_bt.push(0x576E64); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x576DF0, 0x576E64);
                eax = self.m.r32(0x7749C0);
                fl_a = esi; fl_b = eax;
                ecx = esi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x576E40; continue; }
                pc = 0x576E6F;
                continue;
            }
            0x576E6F => {
                let addo = self.m.r32(esp.wrapping_add(0x14));
                ebx = ebx.wrapping_add(self.m.r32(esp.wrapping_add(0x14)));
                fl_a = ebx; fl_b = addo;
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = ebp; fl_b = self.m.r32(0x7749C4);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x576E21; continue; }
                pc = 0x576E7E;
                continue;
            }
            0x576E7E => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x576E80;
                continue;
            }
            0x576E80 => {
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

    /// WA 0x576e90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_576e90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x576E90, 0);
        let mut pc = 0x576E90u32;
        loop {
            match pc {
            0x576E90 => {
                fl_a = esp; fl_b = 0x1C;
                esp = esp.wrapping_sub(0x1C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x2C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ecx;
                pc = 0x576EA0;
                continue;
            }
            0x576EA0 => {
                edi = self.m.r32(esp.wrapping_add(0x3C));
                esi = self.m.r32(esp.wrapping_add(0x38));
                fl_a = esi; fl_b = self.m.r32(esp.wrapping_add(0x30));
                esi = esi.wrapping_sub(self.m.r32(esp.wrapping_add(0x30)));
                fl_a = edi; fl_b = ebp;
                edi = edi.wrapping_sub(ebp);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x2C), (esi));
                self.m.w32(esp.wrapping_add(0x30), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x576EBD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b35ea(&mut r) { self.gen_bt.push(0x576EBD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x576E90, 0x576EBD);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x34), (eax));
                if fl_a == 0 { pc = 0x576EE3; continue; }
                pc = 0x576EC5;
                continue;
            }
            0x576EC5 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x576ECC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x576ECC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x576E90, 0x576ECC);
                self.m.w32(esp.wrapping_add(0x24), (eax));
                eax = self.m.r32(esp.wrapping_add(0x34));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x576EDB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x576EDB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x576E90, 0x576EDB);
                self.m.w32(esp.wrapping_add(0x28), (eax));
                eax = self.m.r32(esp.wrapping_add(0x34));
                pc = 0x576EE3;
                continue;
            }
            0x576EE3 => {
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x40));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5770C9; continue; }
                pc = 0x576EF0;
                continue;
            }
            0x576EF0 => {
                edi = self.m.r32(esp.wrapping_add(0x3C));
                esi = self.m.r32(esp.wrapping_add(0x30));
                eax = self.m.r32(esp.wrapping_add(0x38));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x576F0A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5763e0(&mut r) { self.gen_bt.push(0x576F0A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x576E90, 0x576F0A);
                ecx = self.m.r32(esp.wrapping_add(0x38));
                eax = esi.wrapping_add(ecx.wrapping_mul(1));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                esi = eax;
                eax = edi.wrapping_add(ebp.wrapping_mul(1));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (eax));
                edi = eax;
                eax = esi;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x10;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57705D; continue; }
                pc = 0x576F38;
                continue;
            }
            0x576F38 => {
                edx = edi;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = edx; fl_b = 0x10;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57705D; continue; }
                pc = 0x576F46;
                continue;
            }
            0x576F46 => {
                ecx = self.m.r32(ebx.wrapping_add(0x10));
                let addo = 0xFFFFFFF0;
                ecx = ecx.wrapping_add(0xFFFFFFF0);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = ecx;
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x57705D; continue; }
                pc = 0x576F58;
                continue;
            }
            0x576F58 => {
                eax = self.m.r32(ebx.wrapping_add(0x14));
                let addo = 0xFFFFFFF0;
                eax = eax.wrapping_add(0xFFFFFFF0);
                fl_a = eax; fl_b = addo;
                fl_a = edx; fl_b = eax;
                self.m.w32(esp.wrapping_add(0x20), (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x57705D; continue; }
                pc = 0x576F6A;
                continue;
            }
            0x576F6A => {
                esi = self.m.r32(esp.wrapping_add(0x34));
                eax = esi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = self.m.r32(ebx.wrapping_add(0x10)) as i32 as i64; if d == 0 { return Err(Gap::Insn(0x576F71)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x576F7C; continue; }
                pc = 0x576F78;
                continue;
            }
            0x576F78 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x576F8A;
                continue;
            }
            0x576F7C => {
                fl_a = eax; fl_b = 0x10000;
                edx = 0x10000;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x576F8A; continue; }
                pc = 0x576F88;
                continue;
            }
            0x576F88 => {
                edx = eax;
                pc = 0x576F8A;
                continue;
            }
            0x576F8A => {
                ecx = self.m.r32(ebx.wrapping_add(0x424C));
                eax = self.m.r32(ebx.wrapping_add(0x4250));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ecx = eax;
                eax = self.m.r32(esp.wrapping_add(0x44));
                ecx = (ecx >> 16) | (edx.wrapping_shl(16));
                fl_a = ecx; fl_b = 0;
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = eax; fl_b = 0x8000;
                eax = eax.wrapping_sub(0x8000);
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ecx = eax;
                eax = self.m.r32(esp.wrapping_add(0x28));
                ecx = (ecx >> 16) | (edx.wrapping_shl(16));
                fl_a = ecx; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                esi = self.m.r32(esp.wrapping_add(0x14));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (self.m.r32(ebx.wrapping_add(0x4254)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                eax = self.m.r32(esp.wrapping_add(0x24));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (self.m.r32(ebx.wrapping_add(0x4258)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                edi = eax;
                let addo = self.m.r32(esp.wrapping_add(0x18));
                edi = edi.wrapping_add(self.m.r32(esp.wrapping_add(0x18)));
                fl_a = edi; fl_b = addo;
                eax = esi;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = eax; fl_b = 0x10;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x577055; continue; }
                pc = 0x577011;
                continue;
            }
            0x577011 => {
                ecx = edi;
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = 0x10;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x577055; continue; }
                pc = 0x57701B;
                continue;
            }
            0x57701B => {
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x577055; continue; }
                pc = 0x577021;
                continue;
            }
            0x577021 => {
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x20));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x577055; continue; }
                pc = 0x577027;
                continue;
            }
            0x577027 => {
                ecx = self.m.r32(esp.wrapping_add(0x30));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x577039);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5763e0(&mut r) { self.gen_bt.push(0x577039); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x576E90, 0x577039);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x577055; continue; }
                pc = 0x57703D;
                continue;
            }
            0x57703D => {
                edx = self.m.r32(esp.wrapping_add(0x3C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x40));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x577051);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5763e0(&mut r) { self.gen_bt.push(0x577051); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x576E90, 0x577051);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x57705D; continue; }
                pc = 0x577055;
                continue;
            }
            0x577055 => {
                esi = self.m.r32(esp.wrapping_add(0x14));
                edi = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x57705D;
                continue;
            }
            0x57705D => {
                ecx = self.m.r32(esp.wrapping_add(0x30));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57706F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5763e0(&mut r) { self.gen_bt.push(0x57706F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x576E90, 0x57706F);
                eax = self.m.r32(esp.wrapping_add(0x3C));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x44));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x577085);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5763e0(&mut r) { self.gen_bt.push(0x577085); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x576E90, 0x577085);
                ecx = self.m.r32(esp.wrapping_add(0x44));
                edx = self.m.r32(esp.wrapping_add(0x40));
                ecx = ecx.wrapping_mul(0x19660D);
                eax = self.m.r32(esp.wrapping_add(0x30));
                let addo = 0x3C6EF35F;
                ecx = ecx.wrapping_add(0x3C6EF35F);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5770AA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_576e90(&mut r) { self.gen_bt.push(0x5770AA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x576E90, 0x5770AA);
                ecx = self.m.r32(esp.wrapping_add(0x44));
                ecx = ecx.wrapping_mul(0x11C4ED);
                fl_a = ecx; fl_b = 0x4C5B78A1;
                ecx = ecx.wrapping_sub(0x4C5B78A1);
                self.m.w32(esp.wrapping_add(0x44), (ecx));
                ebp = edi;
                self.m.w32(esp.wrapping_add(0x30), (esi));
                pc = 0x576EA0;
                continue;
            }
            0x5770C9 => {
                edx = self.m.r32(ebx.wrapping_add(8));
                eax = self.m.r32(esp.wrapping_add(0x30));
                self.m.w32(ebx.wrapping_add(edx.wrapping_mul(8)).wrapping_add(0x24C), (eax));
                ecx = self.m.r32(ebx.wrapping_add(8));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebx.wrapping_add(ecx.wrapping_mul(8)).wrapping_add(0x250), (ebp));
                let addo = 1;
                { let v = (self.m.r32(ebx.wrapping_add(8)).wrapping_add(1)); self.m.w32(ebx.wrapping_add(8), v); }
                fl_a = self.m.r32(ebx.wrapping_add(8)); fl_b = addo;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x1C;
                esp = esp.wrapping_add(0x1C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x1C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5770f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5770f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5770F0, 0);
        let mut pc = 0x5770F0u32;
        loop {
            match pc {
            0x5770F0 => {
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x20)); fl_b = edx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x20));
                esi = eax;
                self.m.w32(0x7749B8, (edx));
                if fl_a == fl_b { pc = 0x577252; continue; }
                pc = 0x57710F;
                continue;
            }
            0x57710F => {
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi; fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x57714E; continue; }
                pc = 0x577115;
                continue;
            }
            0x577115 => {
                ecx = edi.wrapping_mul(8).wrapping_sub(8);
                pc = 0x577120;
                continue;
            }
            0x577120 => {
                edx = self.m.r32(ecx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(4));
                ecx = self.m.r32(ecx.wrapping_add(esi.wrapping_mul(1)));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ebp.wrapping_mul(8);
                eax = self.m.r32(ebx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(4));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebx.wrapping_add(esi.wrapping_mul(1)));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7749B0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x577145);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5763e0(&mut r) { self.gen_bt.push(0x577145); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5770F0, 0x577145);
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = ebp; fl_b = edi;
                ecx = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x577120; continue; }
                pc = 0x57714E;
                continue;
            }
            0x57714E => {
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5771A4; continue; }
                pc = 0x577154;
                continue;
            }
            0x577154 => {
                ecx = edi.wrapping_mul(8).wrapping_sub(8);
                pc = 0x577160;
                continue;
            }
            0x577160 => {
                eax = self.m.r32(0x7749BC);
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(0x7749BC, (eax));
                { let v = 0x40; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ebp.wrapping_mul(8);
                eax = self.m.r32(ebx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(4));
                edx = self.m.r32(ebx.wrapping_add(esi.wrapping_mul(1)));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ecx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(4));
                ecx = self.m.r32(ecx.wrapping_add(esi.wrapping_mul(1)));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x7749B0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57719B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_576e90(&mut r) { self.gen_bt.push(0x57719B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5770F0, 0x57719B);
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = ebp; fl_b = edi;
                ecx = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x577160; continue; }
                pc = 0x5771A4;
                continue;
            }
            0x5771A4 => {
                eax = self.m.r32(0x7749B8);
                edx = self.m.r32(0x774BFC);
                self.m.w32(eax.wrapping_mul(8).wrapping_add(0x774BFC), (edx));
                ecx = self.m.r32(0x7749B8);
                edx = self.m.r32(0x774C00);
                self.m.w32(ecx.wrapping_mul(8).wrapping_add(0x774C00), (edx));
                eax = self.m.r32(0x7749B8);
                ecx = self.m.r32(0x774C04);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                self.m.w32(0x7749B8, (eax));
                self.m.w32(eax.wrapping_mul(8).wrapping_add(0x774BFC), (ecx));
                edx = self.m.r32(0x7749B8);
                eax = self.m.r32(0x774C08);
                self.m.w32(edx.wrapping_mul(8).wrapping_add(0x774C00), (eax));
                eax = self.m.r32(0x7749B8);
                ecx = self.m.r32(0x774C0C);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                self.m.w32(0x7749B8, (eax));
                self.m.w32(eax.wrapping_mul(8).wrapping_add(0x774BFC), (ecx));
                edx = self.m.r32(0x7749B8);
                eax = self.m.r32(0x774C10);
                self.m.w32(edx.wrapping_mul(8).wrapping_add(0x774C00), (eax));
                eax = self.m.r32(0x7749B8);
                ecx = self.m.r32(0x774C14);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                self.m.w32(0x7749B8, (eax));
                self.m.w32(eax.wrapping_mul(8).wrapping_add(0x774BFC), (ecx));
                edx = self.m.r32(0x7749B8);
                eax = self.m.r32(0x774C18);
                self.m.w32(edx.wrapping_mul(8).wrapping_add(0x774C00), (eax));
                pc = 0x577423;
                continue;
            }
            0x577252 => {
                ecx = self.m.r32(esi);
                self.m.w32(0x774BFC, (ecx));
                eax = self.m.r32(esi.wrapping_add(4));
                self.m.w32(0x774C00, (eax));
                eax = 1;
                fl_a = edi; fl_b = eax;
                self.m.w32(0x7749B8, (eax));
                ecx = self.m.r32(esi);
                self.m.w32(0x774C04, (ecx));
                ecx = self.m.r32(esi.wrapping_add(4));
                self.m.w32(0x7749B8, (2));
                self.m.w32(0x774C08, (ecx));
                ecx = self.m.r32(esi);
                self.m.w32(0x774C0C, (ecx));
                ecx = self.m.r32(esi.wrapping_add(4));
                self.m.w32(0x774C10, (ecx));
                self.m.w32(0x7749B8, (3));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x577330; continue; }
                pc = 0x5772AE;
                continue;
            }
            0x5772AE => {
                pc = 0x5772B0;
                continue;
            }
            0x5772B0 => {
                edi = self.m.r32(edx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(4));
                ecx = self.m.r32(edx.wrapping_add(esi.wrapping_mul(1)));
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                ebx = self.m.r32(eax.wrapping_add(esi.wrapping_mul(1)));
                eax = self.m.r32(esi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4));
                fl_c = (((eax as i32) >> (8 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (8 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                fl_c = (((edi as i32) >> (8 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (8 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebp = eax;
                fl_c = (((ebx as i32) >> (8 - 1)) as u32) & 1;
                ebx = (((ebx as i32) >> (8 & 31)) as u32);
                fl_a = ebx; fl_b = 0;
                ebp = ebp ^ edx;
                fl_a = ebp; fl_b = 0;
                fl_c = (((ecx as i32) >> (8 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (8 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                eax = ebx;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_a = ebp; fl_b = edx;
                ebp = ebp.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = ebp;
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) < (fl_b as i32) { pc = 0x577304; continue; }
                pc = 0x5772EE;
                continue;
            }
            0x5772EE => {
                edx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7749B0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x577302);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_576160(&mut r) { self.gen_bt.push(0x577302); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5770F0, 0x577302);
                pc = 0x577316;
                continue;
            }
            0x577304 => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7749B0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x577316);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5762a0(&mut r) { self.gen_bt.push(0x577316); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5770F0, 0x577316);
                pc = 0x577316;
                continue;
            }
            0x577316 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                edi = self.m.r32(esp.wrapping_add(0x20));
                edx = eax.wrapping_mul(8);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = edi;
                self.m.w32(esp.wrapping_add(0x18), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5772B0; continue; }
                pc = 0x577330;
                continue;
            }
            0x577330 => {
                ebp = 1;
                fl_a = edi; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x577384; continue; }
                pc = 0x577339;
                continue;
            }
            0x577339 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x577340;
                continue;
            }
            0x577340 => {
                eax = self.m.r32(0x7749BC);
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(0x7749BC, (eax));
                edx = self.m.r32(esi.wrapping_add(ebp.wrapping_mul(8)).wrapping_add(4));
                { let v = 0x40; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ebp.wrapping_mul(8);
                eax = self.m.r32(ebx.wrapping_add(esi.wrapping_mul(1)));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ecx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(4));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ecx.wrapping_add(esi.wrapping_mul(1)));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x7749B0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57737B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_576e90(&mut r) { self.gen_bt.push(0x57737B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5770F0, 0x57737B);
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = ebp; fl_b = edi;
                ecx = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x577340; continue; }
                pc = 0x577384;
                continue;
            }
            0x577384 => {
                ecx = self.m.r32(esi.wrapping_add(edi.wrapping_mul(8)).wrapping_sub(8));
                edx = self.m.r32(0x7749B8);
                self.m.w32(edx.wrapping_mul(8).wrapping_add(0x774BFC), (ecx));
                ecx = self.m.r32(esi.wrapping_add(edi.wrapping_mul(8)).wrapping_sub(4));
                edx = self.m.r32(0x7749B8);
                self.m.w32(edx.wrapping_mul(8).wrapping_add(0x774C00), (ecx));
                ecx = self.m.r32(0x7749B8);
                eax = esi.wrapping_add(edi.wrapping_mul(8)).wrapping_sub(8);
                esi = esi.wrapping_add(edi.wrapping_mul(8)).wrapping_sub(4);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w32(0x7749B8, (ecx));
                edx = self.m.r32(eax);
                self.m.w32(ecx.wrapping_mul(8).wrapping_add(0x774BFC), (edx));
                ecx = self.m.r32(esi);
                edx = self.m.r32(0x7749B8);
                self.m.w32(edx.wrapping_mul(8).wrapping_add(0x774C00), (ecx));
                ecx = self.m.r32(0x7749B8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w32(0x7749B8, (ecx));
                edx = self.m.r32(eax);
                self.m.w32(ecx.wrapping_mul(8).wrapping_add(0x774BFC), (edx));
                ecx = self.m.r32(esi);
                edx = self.m.r32(0x7749B8);
                self.m.w32(edx.wrapping_mul(8).wrapping_add(0x774C00), (ecx));
                ecx = self.m.r32(0x7749B8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w32(0x7749B8, (ecx));
                eax = self.m.r32(eax);
                self.m.w32(ecx.wrapping_mul(8).wrapping_add(0x774BFC), (eax));
                ecx = self.m.r32(esi);
                edx = self.m.r32(0x7749B8);
                self.m.w32(edx.wrapping_mul(8).wrapping_add(0x774C00), (ecx));
                pc = 0x577423;
                continue;
            }
            0x577423 => {
                eax = self.m.r32(0x7749C8);
                let addo = 1;
                { let v = (self.m.r32(0x7749B8).wrapping_add(1)); self.m.w32(0x7749B8, v); }
                fl_a = self.m.r32(0x7749B8); fl_b = addo;
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0x18)); fl_b = esi;
                edi = eax.wrapping_add(0x18);
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x577463; continue; }
                pc = 0x577439;
                continue;
            }
            0x577439 => {
                ebx = eax.wrapping_add(0x10);
                ebp = eax.wrapping_add(8);
                pc = 0x577440;
                continue;
            }
            0x577440 => {
                ecx = self.m.r32(ebx);
                eax = ecx;
                ecx = ecx.wrapping_mul(esi);
                let addo = self.m.r32(ebp);
                ecx = ecx.wrapping_add(self.m.r32(ebp));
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
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57745C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b2a4a(&mut r) { self.gen_bt.push(0x57745C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5770F0, 0x57745C);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = self.m.r32(edi);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x577440; continue; }
                pc = 0x577463;
                continue;
            }
            0x577463 => {
                eax = self.m.r32(esp.wrapping_add(0x24));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57746D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5765b0(&mut r) { self.gen_bt.push(0x57746D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5770F0, 0x57746D);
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
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x577480 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_577480(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x577480, 0);
        let mut pc = 0x577480u32;
        loop {
            match pc {
            0x577480 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = self.m.r32(0x7749F0); fl_b = 3;
                if fl_a == fl_b { pc = 0x5774DB; continue; }
                pc = 0x57748A;
                continue;
            }
            0x57748A => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(eax.wrapping_add(8));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(eax.wrapping_add(0x10));
                eax = self.m.r32(0x7749C8);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(eax.wrapping_add(8));
                eax = self.m.r32(eax.wrapping_add(0x10));
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(0x7749C4); fl_b = esi;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5774D7; continue; }
                pc = 0x5774AD;
                continue;
            }
            0x5774AD => {
                pc = 0x5774B0;
                continue;
            }
            0x5774B0 => {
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
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5774C6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b36da(&mut r) { self.gen_bt.push(0x5774C6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x577480, 0x5774C6);
                let addo = self.m.r32(esp.wrapping_add(0x10));
                edi = edi.wrapping_add(self.m.r32(esp.wrapping_add(0x10)));
                fl_a = edi; fl_b = addo;
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = ebp;
                ebx = ebx.wrapping_add(ebp);
                fl_a = ebx; fl_b = addo;
                fl_a = esi; fl_b = self.m.r32(0x7749C4);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5774B0; continue; }
                pc = 0x5774D7;
                continue;
            }
            0x5774D7 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5774DB;
                continue;
            }
            0x5774DB => {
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

    /// WA 0x5774e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5774e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5774E0, 0);
        let mut pc = 0x5774E0u32;
        loop {
            match pc {
            0x5774E0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = self.m.r32(0x7749B0); fl_b = 0;
                if fl_a != fl_b { pc = 0x57753A; continue; }
                pc = 0x5774EA;
                continue;
            }
            0x5774EA => {
                fl_a = eax; fl_b = 3;
                if fl_a > fl_b { pc = 0x577584; continue; }
                pc = 0x5774F3;
                continue;
            }
            0x5774F3 => {
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x577588));
                continue;
            }
            0x5774FA => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x6A68EC;
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x577508);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5770f0(&mut r) { self.gen_bt.push(0x577508); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5774E0, 0x577508);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x57750A => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x6A6910;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x577518);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5770f0(&mut r) { self.gen_bt.push(0x577518); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5774E0, 0x577518);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x57751A => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x6A6950;
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x577528);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5770f0(&mut r) { self.gen_bt.push(0x577528); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5774E0, 0x577528);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x57752A => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x6A6970;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x577538);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5770f0(&mut r) { self.gen_bt.push(0x577538); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5774E0, 0x577538);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x57753A => {
                fl_a = eax; fl_b = 3;
                if fl_a > fl_b { pc = 0x577584; continue; }
                pc = 0x57753F;
                continue;
            }
            0x57753F => {
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x577598));
                continue;
            }
            0x577546 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x6A6998;
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x577554);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5770f0(&mut r) { self.gen_bt.push(0x577554); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5774E0, 0x577554);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x577556 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x6A69B8;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x577564);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5770f0(&mut r) { self.gen_bt.push(0x577564); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5774E0, 0x577564);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x577566 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x6A69F8;
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x577574);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5770f0(&mut r) { self.gen_bt.push(0x577574); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5774E0, 0x577574);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x577576 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x6A6A18;
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x577584);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5770f0(&mut r) { self.gen_bt.push(0x577584); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5774E0, 0x577584);
                pc = 0x577584;
                continue;
            }
            0x577584 => {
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

    /// WA 0x5775b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5775b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5775B0, 0);
        let mut pc = 0x5775B0u32;
        loop {
            match pc {
            0x5775B0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFC0;
                fl_a = esp; fl_b = 0;
                eax = 0x12F4;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5775C0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9540(&mut r) { self.gen_bt.push(0x5775C0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5775B0, 0x5775C0);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = ebx; fl_b = 1;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                self.m.w32(esp.wrapping_add(0x3C), (0));
                if fl_a == fl_b { pc = 0x5775E4; continue; }
                pc = 0x5775D5;
                continue;
            }
            0x5775D5 => {
                fl_a = ebx; fl_b = 3;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5775DF; continue; }
                pc = 0x5775DA;
                continue;
            }
            0x5775DA => {
                fl_a = ebx; fl_b = 5;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5775E4; continue; }
                pc = 0x5775DF;
                continue;
            }
            0x5775DF => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5775E4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f65c0(&mut r) { self.gen_bt.push(0x5775E4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5775B0, 0x5775E4);
                pc = 0x5775E4;
                continue;
            }
            0x5775E4 => {
                eax = self.m.r32(edi.wrapping_add(0x14));
                edx = self.m.r32(ebp.wrapping_add(0x44));
                self.m.w32(0x7749C0, (eax));
                ecx = self.m.r32(edi.wrapping_add(0x18));
                { let v = 0x65; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(0x7749C4, (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x577600);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8786(&mut r) { self.gen_bt.push(0x577600); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5775B0, 0x577600);
                esi = eax;
                ecx = edx;
                eax = 0x288DF0CB;
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (4 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (4 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = self.m.r32(ebp.wrapping_add(0x54));
                eax = eax.wrapping_mul(0x65);
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                eax = self.m.r32(ebp.wrapping_add(0x40));
                self.m.w32(0x7749B0, (edx));
                edx = self.m.r32(ebp.wrapping_add(0x10));
                self.m.w32(0x7749B4, (eax));
                eax = self.m.r32(ebp.wrapping_add(0x14));
                self.m.w32(0x7749CC, (edx));
                edx = self.m.r32(ebp.wrapping_add(0x18));
                self.m.w32(0x7749D0, (eax));
                eax = self.m.r32(ebp.wrapping_add(0x1C));
                self.m.w32(0x7749D4, (edx));
                edx = self.m.r32(ebp.wrapping_add(0x20));
                self.m.w32(0x7749D8, (eax));
                eax = self.m.r32(ebp.wrapping_add(0x28));
                self.m.w32(0x7749DC, (edx));
                edx = 0;
                fl_a = 0; fl_b = 0;
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = edx;
                self.m.w32(0x778BFC, (ecx));
                self.m.w32(0x778C00, (esi));
                self.m.w32(0x7749C8, (edi));
                if fl_a == fl_b { pc = 0x57768F; continue; }
                pc = 0x577674;
                continue;
            }
            0x577674 => {
                edx = self.m.r32(eax);
                self.m.w32(0x7749E4, (edx));
                edx = self.m.r32(eax.wrapping_add(4));
                self.m.w32(0x7749E8, (edx));
                eax = self.m.r32(eax.wrapping_add(8));
                self.m.w32(0x7749EC, (eax));
                pc = 0x5776A1;
                continue;
            }
            0x57768F => {
                self.m.w32(0x7749E4, (edx));
                self.m.w32(0x7749E8, (edx));
                self.m.w32(0x7749EC, (edx));
                pc = 0x5776A1;
                continue;
            }
            0x5776A1 => {
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                edx = self.m.r32(ebp.wrapping_add(0x24));
                self.m.w32(0x7749F4, (eax));
                eax = self.m.r32(ebp.wrapping_add(0x44));
                self.m.w32(0x7749E0, (edx));
                edx = self.m.r32(ebp.wrapping_add(0x30));
                self.m.w32(0x7749BC, (eax));
                self.m.w32(0x7749F8, (edx));
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (4 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (4 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ecx = edx;
                fl_c = (ecx >> (31 - 1)) & 1;
                ecx = (ecx >> (0x1F & 31));
                fl_a = ecx; fl_b = 0;
                edx = edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x8000);
                self.m.w32(0x778BFC, (edx));
                fl_c = ((esi as u64) >> (32 - 16)) as u32 & 1;
                esi = esi.wrapping_shl(0x10 & 31);
                fl_a = esi; fl_b = 0;
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (4 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (4 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                ecx = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x8000);
                { let v = 0x64D638; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x66B034; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(0x778C00, (ecx));
                self.m.w32(0x7749F0, (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x577716);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3271(&mut r) { self.gen_bt.push(0x577716); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5775B0, 0x577716);
                edi = eax;
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = edi & edi; fl_b = 0;
                self.m.w32(0x778C0C, (edi));
                if fl_a == 0 { pc = 0x5777F6; continue; }
                pc = 0x577729;
                continue;
            }
            0x577729 => {
                fl_a = self.m.r32(0x7749B0); fl_b = 0;
                eax = self.m.r32(0x7749C4);
                if fl_a != fl_b { pc = 0x57778D; continue; }
                pc = 0x577737;
                continue;
            }
            0x577737 => {
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                ecx = 0x66B050;
                pc = 0x57773F;
                continue;
            }
            0x57773F => {
                { let v = (self.m.r32(0x778BFC) as i32 as f64); self.fpu.push(v); }
                edx = self.m.r32(0x7749BC);
                { let v = ({ let a = 0x679780; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                fl_a = (((self.m.r8(0x6B39C2) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                { let v = self.fpu[self.fpu.len() - 1 - 1] * self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                { let v = self.fpu[self.fpu.len() - 1 - 0] * (self.m.r32(0x778C00) as i32 as f64); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp.wrapping_add(8); self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp; self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebp.wrapping_add(0x58));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(0x7749C0);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x66B058; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x577794; continue; }
                pc = 0x577781;
                continue;
            }
            0x577781 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x64946C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x577788);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x577788); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5775B0, 0x577788);
                let addo = 0x34;
                esp = esp.wrapping_add(0x34);
                fl_a = esp; fl_b = addo;
                pc = 0x5777F6;
                continue;
            }
            0x57778D => {
                ecx = 0x66B048;
                pc = 0x57773F;
                continue;
            }
            0x577794 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x3FFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5777A5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d12f1(&mut r) { self.gen_bt.push(0x5777A5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5775B0, 0x5777A5);
                esi = self.m.r32(0x7A0ED8);
                let addo = 0x3C;
                esp = esp.wrapping_add(0x3C);
                fl_a = esp; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5777C5; continue; }
                pc = 0x5777B2;
                continue;
            }
            0x5777B2 => {
                let tgt = self.m.r32(0x61A2EC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5777B8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5777B8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5775B0, 0x5777B8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5777BD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_592280(&mut r) { self.gen_bt.push(0x5777BD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5775B0, 0x5777BD);
                esi = eax;
                self.m.w32(0x7A0ED8, (esi));
                pc = 0x5777C5;
                continue;
            }
            0x5777C5 => {
                fl_a = (((self.m.r8(0x779428) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                ecx = 0x779428;
                if fl_a == fl_b { pc = 0x5777E7; continue; }
                pc = 0x5777D3;
                continue;
            }
            0x5777D3 => {
                eax = (self.m.r8(ecx) as u32);
                edx = (edx & !0xFF) | (((self.m.r8(eax.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x100)) as u32)) & 0xFF);
                self.m.w8(ecx, ((edx & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x5777D3; continue; }
                pc = 0x5777E7;
                continue;
            }
            0x5777E7 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x649468);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5777F3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5777F3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5775B0, 0x5777F3);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x5777F6;
                continue;
            }
            0x5777F6 => {
                eax = self.m.r32(0x7749BC);
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                ecx = eax;
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(0x7749BC, (eax));
                fl_c = (eax >> (1 - 1)) & 1;
                eax = (eax >> (1 & 31));
                fl_a = eax; fl_b = 0;
                ecx = ecx & 0xFFFF;
                fl_a = ecx; fl_b = 0;
                eax = eax & 0x7FFF;
                fl_a = eax; fl_b = 0;
                let addo = 0x10000;
                ecx = ecx.wrapping_add(0x10000);
                fl_a = ecx; fl_b = addo;
                let addo = 0x10000;
                eax = eax.wrapping_add(0x10000);
                fl_a = eax; fl_b = addo;
                fl_a = ebx & ebx; fl_b = 0;
                self.m.w32(0x778C04, (ecx));
                self.m.w32(0x778C08, (eax));
                if fl_a == 0 { pc = 0x577849; continue; }
                pc = 0x57783F;
                continue;
            }
            0x57783F => {
                fl_a = ebx; fl_b = 2;
                if fl_a == fl_b { pc = 0x577849; continue; }
                pc = 0x577844;
                continue;
            }
            0x577844 => {
                fl_a = ebx; fl_b = 3;
                if fl_a != fl_b { pc = 0x577851; continue; }
                pc = 0x577849;
                continue;
            }
            0x577849 => {
                eax = self.m.r32(ebp.wrapping_add(0x58));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x577851);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5774e0(&mut r) { self.gen_bt.push(0x577851); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5775B0, 0x577851);
                pc = 0x577851;
                continue;
            }
            0x577851 => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x57785A; continue; }
                pc = 0x577855;
                continue;
            }
            0x577855 => {
                fl_a = ebx; fl_b = 1;
                if fl_a != fl_b { pc = 0x577878; continue; }
                pc = 0x57785A;
                continue;
            }
            0x57785A => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57785F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_576df0(&mut r) { self.gen_bt.push(0x57785F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5775B0, 0x57785F);
                edx = self.m.r32(ebp.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x577868);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_576a30(&mut r) { self.gen_bt.push(0x577868); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5775B0, 0x577868);
                eax = self.m.r32(ebp.wrapping_add(0x14));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x577870);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_577480(&mut r) { self.gen_bt.push(0x577870); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5775B0, 0x577870);
                eax = self.m.r32(ebp.wrapping_add(0x10));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x577878);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_577480(&mut r) { self.gen_bt.push(0x577878); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5775B0, 0x577878);
                pc = 0x577878;
                continue;
            }
            0x577878 => {
                eax = ebx;
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                if fl_a == fl_b { pc = 0x577886; continue; }
                pc = 0x57787F;
                continue;
            }
            0x57787F => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x57788E; continue; }
                pc = 0x577884;
                continue;
            }
            0x577884 => {
                pc = 0x577896;
                continue;
            }
            0x577886 => {
                eax = self.m.r32(ebp.wrapping_add(0x14));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57788E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_577480(&mut r) { self.gen_bt.push(0x57788E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5775B0, 0x57788E);
                pc = 0x57788E;
                continue;
            }
            0x57788E => {
                eax = self.m.r32(ebp.wrapping_add(0x10));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x577896);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_577480(&mut r) { self.gen_bt.push(0x577896); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5775B0, 0x577896);
                pc = 0x577896;
                continue;
            }
            0x577896 => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x5778AD; continue; }
                pc = 0x57789A;
                continue;
            }
            0x57789A => {
                fl_a = ebx; fl_b = 1;
                if fl_a == fl_b { pc = 0x5778AD; continue; }
                pc = 0x57789F;
                continue;
            }
            0x57789F => {
                fl_a = ebx; fl_b = 4;
                if fl_a == fl_b { pc = 0x5778AD; continue; }
                pc = 0x5778A4;
                continue;
            }
            0x5778A4 => {
                fl_a = ebx; fl_b = 5;
                if fl_a != fl_b { pc = 0x577946; continue; }
                pc = 0x5778AD;
                continue;
            }
            0x5778AD => {
                eax = self.m.r32(ebp.wrapping_add(0x50));
                esi = self.m.r32(ebp.wrapping_add(0x48));
                fl_c = ((eax as u64) >> (32 - 5)) as u32 & 1;
                eax = eax.wrapping_shl(5 & 31);
                fl_a = eax; fl_b = 0;
                ecx = eax;
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (5 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (5 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(0x7749BC, (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5778D5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_578c00(&mut r) { self.gen_bt.push(0x5778D5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5775B0, 0x5778D5);
                eax = self.m.r32(ebp.wrapping_add(0x4C));
                fl_c = ((eax as u64) >> (32 - 5)) as u32 & 1;
                eax = eax.wrapping_shl(5 & 31);
                fl_a = eax; fl_b = 0;
                ecx = eax;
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
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(0x7749BC, (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5778FA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_577e70(&mut r) { self.gen_bt.push(0x5778FA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5775B0, 0x5778FA);
                eax = self.m.r32(0x7749C4);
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
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x577921);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_577a00(&mut r) { self.gen_bt.push(0x577921); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5775B0, 0x577921);
                edx = self.m.r32(ebp.wrapping_add(0x34));
                edi = self.m.r32(ebp.wrapping_add(0x3C));
                esi = self.m.r32(ebp.wrapping_add(0x38));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x44);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x44);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57793C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_578570(&mut r) { self.gen_bt.push(0x57793C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5775B0, 0x57793C);
                eax = self.m.r32(esi);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x577944);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_578520(&mut r) { self.gen_bt.push(0x577944); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5775B0, 0x577944);
                pc = 0x577949;
                continue;
            }
            0x577946 => {
                esi = self.m.r32(ebp.wrapping_add(0x38));
                pc = 0x577949;
                continue;
            }
            0x577949 => {
                fl_a = ebx; fl_b = 2;
                if fl_a == fl_b { pc = 0x577953; continue; }
                pc = 0x57794E;
                continue;
            }
            0x57794E => {
                fl_a = ebx; fl_b = 3;
                if fl_a != fl_b { pc = 0x577961; continue; }
                pc = 0x577953;
                continue;
            }
            0x577953 => {
                eax = self.m.r32(ebp.wrapping_add(0x10));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57795B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_577480(&mut r) { self.gen_bt.push(0x57795B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5775B0, 0x57795B);
                self.m.w32(esi, (0));
                pc = 0x577961;
                continue;
            }
            0x577961 => {
                esi = self.m.r32(0x778C0C);
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5779F1; continue; }
                pc = 0x57796F;
                continue;
            }
            0x57796F => {
                fl_a = (((self.m.r8(0x6B39C2) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x577980; continue; }
                pc = 0x577978;
                continue;
            }
            0x577978 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x66B128; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5779DA;
                continue;
            }
            0x577980 => {
                { let v = 0x3FFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x66B128; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x577994);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d34f0(&mut r) { self.gen_bt.push(0x577994); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5775B0, 0x577994);
                eax = self.m.r32(0x7A0ED8);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5779B0; continue; }
                pc = 0x5779A0;
                continue;
            }
            0x5779A0 => {
                let tgt = self.m.r32(0x61A2EC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5779A6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5779A6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5775B0, 0x5779A6);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5779AB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_592280(&mut r) { self.gen_bt.push(0x5779AB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5775B0, 0x5779AB);
                self.m.w32(0x7A0ED8, (eax));
                pc = 0x5779B0;
                continue;
            }
            0x5779B0 => {
                fl_a = (((self.m.r8(0x779428) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                ecx = 0x779428;
                if fl_a == fl_b { pc = 0x5779D4; continue; }
                pc = 0x5779BE;
                continue;
            }
            0x5779BE => {
                pc = 0x5779C0;
                continue;
            }
            0x5779C0 => {
                edx = (self.m.r8(ecx) as u32);
                edx = (edx & !0xFF) | (((self.m.r8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x100)) as u32)) & 0xFF);
                self.m.w8(ecx, ((edx & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x5779C0; continue; }
                pc = 0x5779D4;
                continue;
            }
            0x5779D4 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5779DA;
                continue;
            }
            0x5779DA => {
                let tgt = self.m.r32(0x649468);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5779E0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5779E0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5775B0, 0x5779E0);
                eax = self.m.r32(0x778C0C);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5779EE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d399b(&mut r) { self.gen_bt.push(0x5779EE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5775B0, 0x5779EE);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x5779F1;
                continue;
            }
            0x5779F1 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x58);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x577a00 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_577a00(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x577A00, 0);
        let mut pc = 0x577A00u32;
        loop {
            match pc {
            0x577A00 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(0x7749C8);
                edx = self.m.r32(ecx.wrapping_add(8));
                ecx = self.m.r32(ecx.wrapping_add(0x10));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(8), (ecx));
                edi = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x577AF5; continue; }
                pc = 0x577A25;
                continue;
            }
            0x577A25 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx.wrapping_mul(8);
                ecx = ecx.wrapping_mul(eax);
                self.m.w32(esp.wrapping_add(0x14), (esi));
                esi = self.m.r32(esp.wrapping_add(0x1C));
                let addo = esi;
                ecx = ecx.wrapping_add(esi);
                fl_a = ecx; fl_b = addo;
                edx = edx.wrapping_add(ecx.wrapping_mul(8));
                self.m.w32(esp.wrapping_add(0x20), (edx));
                pc = 0x577A42;
                continue;
            }
            0x577A42 => {
                fl_a = esi; fl_b = ebp;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x577ADA; continue; }
                pc = 0x577A4A;
                continue;
            }
            0x577A4A => {
                ebx = edx;
                pc = 0x577A50;
                continue;
            }
            0x577A50 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                eax = ebx;
                edx = ecx.wrapping_add(8);
                pc = 0x577A57;
                continue;
            }
            0x577A57 => {
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x577A5F; continue; }
                pc = 0x577A5C;
                continue;
            }
            0x577A5C => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                pc = 0x577A5F;
                continue;
            }
            0x577A5F => {
                fl_a = (((self.m.r8(eax.wrapping_add(1)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x577A68; continue; }
                pc = 0x577A65;
                continue;
            }
            0x577A65 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                pc = 0x577A68;
                continue;
            }
            0x577A68 => {
                fl_a = (((self.m.r8(eax.wrapping_add(2)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x577A71; continue; }
                pc = 0x577A6E;
                continue;
            }
            0x577A6E => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                pc = 0x577A71;
                continue;
            }
            0x577A71 => {
                fl_a = (((self.m.r8(eax.wrapping_add(3)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x577A7A; continue; }
                pc = 0x577A77;
                continue;
            }
            0x577A77 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                pc = 0x577A7A;
                continue;
            }
            0x577A7A => {
                fl_a = (((self.m.r8(eax.wrapping_add(4)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x577A83; continue; }
                pc = 0x577A80;
                continue;
            }
            0x577A80 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                pc = 0x577A83;
                continue;
            }
            0x577A83 => {
                fl_a = (((self.m.r8(eax.wrapping_add(5)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x577A8C; continue; }
                pc = 0x577A89;
                continue;
            }
            0x577A89 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                pc = 0x577A8C;
                continue;
            }
            0x577A8C => {
                fl_a = (((self.m.r8(eax.wrapping_add(6)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x577A95; continue; }
                pc = 0x577A92;
                continue;
            }
            0x577A92 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                pc = 0x577A95;
                continue;
            }
            0x577A95 => {
                fl_a = (((self.m.r8(eax.wrapping_add(7)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x577A9E; continue; }
                pc = 0x577A9B;
                continue;
            }
            0x577A9B => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                pc = 0x577A9E;
                continue;
            }
            0x577A9E => {
                let addo = self.m.r32(esp.wrapping_add(0x10));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x10)));
                fl_a = eax; fl_b = addo;
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x577A57; continue; }
                pc = 0x577AA7;
                continue;
            }
            0x577AA7 => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x577AAE; continue; }
                pc = 0x577AAB;
                continue;
            }
            0x577AAB => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x577AB9;
                continue;
            }
            0x577AAE => {
                fl_a = ecx; fl_b = 0x40;
                if fl_a != fl_b { pc = 0x577AB7; continue; }
                pc = 0x577AB3;
                continue;
            }
            0x577AB3 => {
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x577AB9;
                continue;
            }
            0x577AB7 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x577AB9;
                continue;
            }
            0x577AB9 => {
                ecx = self.m.r32(0x7749D4);
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x577AC8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x577AC8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x577A00, 0x577AC8);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 8;
                ebx = ebx.wrapping_add(8);
                fl_a = ebx; fl_b = addo;
                fl_a = esi; fl_b = ebp;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x577A50; continue; }
                pc = 0x577AD6;
                continue;
            }
            0x577AD6 => {
                esi = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x577ADA;
                continue;
            }
            0x577ADA => {
                edx = self.m.r32(esp.wrapping_add(0x20));
                let addo = self.m.r32(esp.wrapping_add(0x14));
                edx = edx.wrapping_add(self.m.r32(esp.wrapping_add(0x14)));
                fl_a = edx; fl_b = addo;
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x24));
                self.m.w32(esp.wrapping_add(0x20), (edx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x577A42; continue; }
                pc = 0x577AF3;
                continue;
            }
            0x577AF3 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x577AF5;
                continue;
            }
            0x577AF5 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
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

    /// WA 0x577b00 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_577b00(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x577B00, 0);
        let mut pc = 0x577B00u32;
        loop {
            match pc {
            0x577B00 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edi.wrapping_add(0x1C)); fl_b = ebx;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(edi.wrapping_add(0x24));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x577B6F; continue; }
                pc = 0x577B12;
                continue;
            }
            0x577B12 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edi.wrapping_add(0x18)); fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x577B63; continue; }
                pc = 0x577B19;
                continue;
            }
            0x577B19 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                let addo = eax;
                ebx = ebx.wrapping_add(eax);
                fl_a = ebx; fl_b = addo;
                pc = 0x577B20;
                continue;
            }
            0x577B20 => {
                ecx = self.m.r32(0x7749D4);
                eax = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x10));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x577B35);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x577B35); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x577B00, 0x577B35);
                fl_a = eax; fl_b = 3;
                if fl_a == fl_b { pc = 0x577B7B; continue; }
                pc = 0x577B3A;
                continue;
            }
            0x577B3A => {
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if (fl_a as u8 as i8) < 0 { pc = 0x577B7B; continue; }
                pc = 0x577B3E;
                continue;
            }
            0x577B3E => {
                ecx = (ecx & !0xFF) | (((self.m.r8(ebp) as u32)) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = ((0x30) & 0xFF);
                if fl_a != fl_b { pc = 0x577B4A; continue; }
                pc = 0x577B46;
                continue;
            }
            0x577B46 => {
                fl_a = eax & eax; fl_b = 0;
                pc = 0x577B52;
                continue;
            }
            0x577B4A => {
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = ((0x32) & 0xFF);
                if fl_a != fl_b { pc = 0x577B54; continue; }
                pc = 0x577B4F;
                continue;
            }
            0x577B4F => {
                fl_a = eax; fl_b = 2;
                pc = 0x577B52;
                continue;
            }
            0x577B52 => {
                if fl_a != fl_b { pc = 0x577B7B; continue; }
                pc = 0x577B54;
                continue;
            }
            0x577B54 => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = esi; fl_b = self.m.r32(edi.wrapping_add(0x18));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x577B20; continue; }
                pc = 0x577B5F;
                continue;
            }
            0x577B5F => {
                ebx = self.m.r32(esp.wrapping_add(0xC));
                pc = 0x577B63;
                continue;
            }
            0x577B63 => {
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = self.m.r32(edi.wrapping_add(0x1C));
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x577B12; continue; }
                pc = 0x577B6F;
                continue;
            }
            0x577B6F => {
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
            0x577B7B => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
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

    /// WA 0x577b90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_577b90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x577B90, 0);
        let mut pc = 0x577B90u32;
        loop {
            match pc {
            0x577B90 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                ecx = self.m.r32(esp.wrapping_add(0x10));
                eax = self.m.r32(edi.wrapping_add(0x28));
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(eax.wrapping_add(0x14));
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                edx = 0;
                fl_a = 0; fl_b = 0;
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(edi.wrapping_add(4)); fl_b = edx;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x14));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(eax.wrapping_add(0x18));
                edx = (edx & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                self.m.w32(esp.wrapping_add(0xC), (esi));
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(1);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(0x7749C8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_mul(8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x577BDB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6910(&mut r) { self.gen_bt.push(0x577BDB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x577B90, 0x577BDB);
                fl_a = self.m.r32(edi.wrapping_add(0xC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x577C11; continue; }
                pc = 0x577BE1;
                continue;
            }
            0x577BE1 => {
                eax = self.m.r32(edi.wrapping_add(0x28));
                ecx = self.m.r32(esp.wrapping_add(0xC));
                esi = self.m.r32(0x7749CC);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x30));
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_mul(8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x577C11);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6910(&mut r) { self.gen_bt.push(0x577C11); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x577B90, 0x577C11);
                pc = 0x577C11;
                continue;
            }
            0x577C11 => {
                fl_a = self.m.r32(edi.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x577C47; continue; }
                pc = 0x577C17;
                continue;
            }
            0x577C17 => {
                edx = self.m.r32(edi.wrapping_add(0x28));
                eax = self.m.r32(esp.wrapping_add(0xC));
                esi = self.m.r32(0x7749D0);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x34));
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_mul(8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x577C47);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6910(&mut r) { self.gen_bt.push(0x577C47); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x577B90, 0x577C47);
                pc = 0x577C47;
                continue;
            }
            0x577C47 => {
                fl_a = self.m.r32(edi.wrapping_add(0x10)); fl_b = 0;
                if fl_a == fl_b { pc = 0x577CA0; continue; }
                pc = 0x577C4D;
                continue;
            }
            0x577C4D => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edi.wrapping_add(0x1C)); fl_b = ebx;
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x577CB6; continue; }
                pc = 0x577C58;
                continue;
            }
            0x577C58 => {
                eax = self.m.r32(edi.wrapping_add(0x18));
                pc = 0x577C5B;
                continue;
            }
            0x577C5B => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x577C92; continue; }
                pc = 0x577C61;
                continue;
            }
            0x577C61 => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                let addo = ecx;
                ebx = ebx.wrapping_add(ecx);
                fl_a = ebx; fl_b = addo;
                pc = 0x577C70;
                continue;
            }
            0x577C70 => {
                ecx = self.m.r32(0x7749D4);
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x14));
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(ebp.wrapping_mul(1));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x577C84);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x577C84); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x577B90, 0x577C84);
                eax = self.m.r32(edi.wrapping_add(0x18));
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x577C70; continue; }
                pc = 0x577C8E;
                continue;
            }
            0x577C8E => {
                ebx = self.m.r32(esp.wrapping_add(0xC));
                pc = 0x577C92;
                continue;
            }
            0x577C92 => {
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = self.m.r32(edi.wrapping_add(0x1C));
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x577C5B; continue; }
                pc = 0x577C9E;
                continue;
            }
            0x577C9E => {
                pc = 0x577CB6;
                continue;
            }
            0x577CA0 => {
                ecx = self.m.r32(edi.wrapping_add(0x1C));
                eax = self.m.r32(esp.wrapping_add(0x1C));
                edx = self.m.r32(edi.wrapping_add(0x18));
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = ebp;
                edx = edx.wrapping_add(ebp);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x577CB6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_577a00(&mut r) { self.gen_bt.push(0x577CB6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x577B90, 0x577CB6);
                pc = 0x577CB6;
                continue;
            }
            0x577CB6 => {
                fl_a = self.m.r32(edi.wrapping_add(0x2C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x577D32; continue; }
                pc = 0x577CBC;
                continue;
            }
            0x577CBC => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edi.wrapping_add(0x1C)); fl_b = ebx;
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x577D32; continue; }
                pc = 0x577CC7;
                continue;
            }
            0x577CC7 => {
                eax = self.m.r32(edi.wrapping_add(0x18));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (edx));
                if (fl_a as i32) <= 0 { pc = 0x577D26; continue; }
                pc = 0x577CD4;
                continue;
            }
            0x577CD4 => {
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                eax = eax.wrapping_mul(ebx);
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_a = (((self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF); fl_b = ((0x31) & 0xFF);
                if fl_a != fl_b { pc = 0x577D18; continue; }
                pc = 0x577CE2;
                continue;
            }
            0x577CE2 => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                ecx = self.m.r32(0x7749D4);
                esi = self.m.r32(ecx);
                let addo = eax;
                ebx = ebx.wrapping_add(eax);
                fl_a = ebx; fl_b = addo;
                let addo = edx;
                ebp = ebp.wrapping_add(edx);
                fl_a = ebp; fl_b = addo;
                edx = self.m.r32(esi.wrapping_add(0x10));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x577CF9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x577CF9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x577B90, 0x577CF9);
                ecx = self.m.r32(0x7749D4);
                eax = eax | 0x80;
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x14));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x577D0C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x577D0C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x577B90, 0x577D0C);
                edx = self.m.r32(esp.wrapping_add(0x10));
                ebx = self.m.r32(esp.wrapping_add(0xC));
                ebp = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x577D18;
                continue;
            }
            0x577D18 => {
                eax = self.m.r32(edi.wrapping_add(0x18));
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = eax;
                self.m.w32(esp.wrapping_add(0x10), (edx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x577CD4; continue; }
                pc = 0x577D26;
                continue;
            }
            0x577D26 => {
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = self.m.r32(edi.wrapping_add(0x1C));
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x577CC7; continue; }
                pc = 0x577D32;
                continue;
            }
            0x577D32 => {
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
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x577d40 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_577d40(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x577D40, 0);
        let mut pc = 0x577D40u32;
        loop {
            match pc {
            0x577D40 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0xC));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                eax = self.m.r32(edi.wrapping_add(0x18));
                ecx = self.m.r32(edi.wrapping_add(0x1C));
                if (fl_a as i32) < 0 { pc = 0x577DCB; continue; }
                pc = 0x577D57;
                continue;
            }
            0x577D57 => {
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                ebp = ecx.wrapping_add(ebx.wrapping_mul(1));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                pc = 0x577D60;
                continue;
            }
            0x577D60 => {
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x577DCB; continue; }
                pc = 0x577D64;
                continue;
            }
            0x577D64 => {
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
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = eax;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x577DCB; continue; }
                pc = 0x577D78;
                continue;
            }
            0x577D78 => {
                eax = self.m.r32(0x7749C4);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = ebp; fl_b = eax;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x577DCB; continue; }
                pc = 0x577D8A;
                continue;
            }
            0x577D8A => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x577D91);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_577b00(&mut r) { self.gen_bt.push(0x577D91); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x577D40, 0x577D91);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x577DD5; continue; }
                pc = 0x577D95;
                continue;
            }
            0x577D95 => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = eax; fl_b = 3;
                if fl_a > fl_b { pc = 0x577DC7; continue; }
                pc = 0x577D9E;
                continue;
            }
            0x577D9E => {
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x577DEC));
                continue;
            }
            0x577DA5 => {
                fl_a = esi; fl_b = 1;
                esi = esi.wrapping_sub(1);
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x18)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x18), v); }
                pc = 0x577DC7;
                continue;
            }
            0x577DAF => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x18)).wrapping_add(1)); self.m.w32(esp.wrapping_add(0x18), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = addo;
                pc = 0x577DC7;
                continue;
            }
            0x577DB9 => {
                fl_a = ebx; fl_b = 1;
                ebx = ebx.wrapping_sub(1);
                fl_a = ebp; fl_b = 1;
                ebp = ebp.wrapping_sub(1);
                pc = 0x577DC7;
                continue;
            }
            0x577DC1 => {
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                pc = 0x577DC7;
                continue;
            }
            0x577DC7 => {
                fl_a = esi & esi; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x577D60; continue; }
                pc = 0x577DCB;
                continue;
            }
            0x577DCB => {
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
            0x577DD5 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x577DDC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_577b90(&mut r) { self.gen_bt.push(0x577DDC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x577D40, 0x577DDC);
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

    /// WA 0x577e00 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_577e00(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x577E00, 0);
        let mut pc = 0x577E00u32;
        loop {
            match pc {
            0x577E00 => {
                ecx = self.m.r32(0x7749F4);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x577E23; continue; }
                pc = 0x577E11;
                continue;
            }
            0x577E11 => {
                edx = self.m.r32(0x7749F8);
                pc = 0x577E17;
                continue;
            }
            0x577E17 => {
                esi = self.m.r32(edx.wrapping_add(eax.wrapping_mul(4)));
                let addo = self.m.r32(esi);
                edi = edi.wrapping_add(self.m.r32(esi));
                fl_a = edi; fl_b = addo;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x577E17; continue; }
                pc = 0x577E23;
                continue;
            }
            0x577E23 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x577E5E; continue; }
                pc = 0x577E2B;
                continue;
            }
            0x577E2B => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = 0x774A00;
                pc = 0x577E31;
                continue;
            }
            0x577E31 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x577E38);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x577E38); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x577E00, 0x577E38);
                self.m.w32(ebp.wrapping_sub(4), (eax));
                eax = self.m.r32(0x7749F8);
                ecx = self.m.r32(eax.wrapping_add(ebx.wrapping_mul(4)));
                let addo = self.m.r32(ecx);
                esi = esi.wrapping_add(self.m.r32(ecx));
                fl_a = esi; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x577E4C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x577E4C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x577E00, 0x577E4C);
                self.m.w32(ebp, (eax));
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                let addo = 8;
                ebp = ebp.wrapping_add(8);
                fl_a = ebp; fl_b = addo;
                fl_a = ebx; fl_b = self.m.r32(0x7749F4);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x577E31; continue; }
                pc = 0x577E5D;
                continue;
            }
            0x577E5D => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x577E5E;
                continue;
            }
            0x577E5E => {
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

    /// WA 0x577e70 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_577e70(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x577E70, 0);
        let mut pc = 0x577E70u32;
        loop {
            match pc {
            0x577E70 => {
                fl_a = self.m.r32(esp.wrapping_add(4)); fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x577F90; continue; }
                pc = 0x577E7F;
                continue;
            }
            0x577E7F => {
                fl_a = self.m.r32(0x7749F4); fl_b = 0;
                if fl_a == fl_b { pc = 0x577F90; continue; }
                pc = 0x577E8C;
                continue;
            }
            0x577E8C => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x577E91);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_577e00(&mut r) { self.gen_bt.push(0x577E91); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x577E70, 0x577E91);
                pc = 0x577E91;
                continue;
            }
            0x577E91 => {
                eax = self.m.r32(0x7749BC);
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x14)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x14), v); }
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                ecx = eax;
                esi = 0;
                fl_a = 0; fl_b = 0;
                ecx = ecx & 0xFFFF;
                fl_a = ecx; fl_b = 0;
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(0x7749F4); fl_b = esi;
                self.m.w32(0x7749BC, (eax));
                if fl_a == fl_b { pc = 0x577ED7; continue; }
                pc = 0x577EBF;
                continue;
            }
            0x577EBF => {
                edx = 0x774A00;
                pc = 0x577EC4;
                continue;
            }
            0x577EC4 => {
                fl_a = ecx; fl_b = self.m.r32(edx.wrapping_sub(4));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x577ECD; continue; }
                pc = 0x577EC9;
                continue;
            }
            0x577EC9 => {
                fl_a = ecx; fl_b = self.m.r32(edx);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x577ED5; continue; }
                pc = 0x577ECD;
                continue;
            }
            0x577ECD => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 8;
                edx = edx.wrapping_add(8);
                fl_a = edx; fl_b = addo;
                pc = 0x577EC4;
                continue;
            }
            0x577ED5 => {
                edx = esi;
                pc = 0x577ED7;
                continue;
            }
            0x577ED7 => {
                ecx = self.m.r32(0x7749F8);
                esi = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(4)));
                ebp = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x577EF5;
                continue;
            }
            0x577EF0 => {
                eax = self.m.r32(0x7749BC);
                pc = 0x577EF5;
                continue;
            }
            0x577EF5 => {
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                ecx = eax;
                eax = self.m.r32(0x7749C0);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edi = eax;
                self.m.w32(0x7749BC, (ecx));
                eax = (ecx & 0xFFFF);
                ecx = ecx.wrapping_mul(0x19660D);
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_c = (((edi as i32) >> (3 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (3 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                fl_a = edi; fl_b = self.m.r32(esi.wrapping_add(0x18));
                edi = edi.wrapping_sub(self.m.r32(esi.wrapping_add(0x18)));
                let addo = 0x3C6EF35F;
                ecx = ecx.wrapping_add(0x3C6EF35F);
                fl_a = ecx; fl_b = addo;
                { let n = ((edx as u64) << 32) | eax as u64; let d = edi as u64; if d == 0 { return Err(Gap::Insn(0x577F2C)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                eax = self.m.r32(0x7749C4);
                self.m.w32(0x7749BC, (ecx));
                edi = edx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                ebx = eax;
                fl_c = (((ebx as i32) >> (3 - 1)) as u32) & 1;
                ebx = (((ebx as i32) >> (3 & 31)) as u32);
                fl_a = ebx; fl_b = 0;
                fl_a = ebx; fl_b = self.m.r32(esi.wrapping_add(0x1C));
                ebx = ebx.wrapping_sub(self.m.r32(esi.wrapping_add(0x1C)));
                eax = (ecx & 0xFFFF);
                edx = 0;
                fl_a = 0; fl_b = 0;
                { let n = ((edx as u64) << 32) | eax as u64; let d = ebx as u64; if d == 0 { return Err(Gap::Insn(0x577F4E)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                eax = edi;
                ecx = esi;
                ebx = edx;
                edx = self.m.r32(esi.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x577F60);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_577d40(&mut r) { self.gen_bt.push(0x577F60); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x577E70, 0x577F60);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x577F85; continue; }
                pc = 0x577F64;
                continue;
            }
            0x577F64 => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                eax = eax ^ 1;
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x577F75);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_577d40(&mut r) { self.gen_bt.push(0x577F75); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x577E70, 0x577F75);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x577F85; continue; }
                pc = 0x577F79;
                continue;
            }
            0x577F79 => {
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = ebp; fl_b = 0x10;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x577EF0; continue; }
                pc = 0x577F85;
                continue;
            }
            0x577F85 => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 0;
                if fl_a != fl_b { pc = 0x577E91; continue; }
                pc = 0x577F90;
                continue;
            }
            0x577F90 => {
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

    /// WA 0x577fa0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_577fa0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x577FA0, 0);
        let mut pc = 0x577FA0u32;
        loop {
            match pc {
            0x577FA0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                eax = esi.wrapping_add(0x2F);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                ebx = eax;
                eax = ecx.wrapping_add(0x2F);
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
                esi = eax;
                fl_c = (((edi as i32) >> (3 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (3 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                fl_c = (((ebp as i32) >> (3 - 1)) as u32) & 1;
                ebp = (((ebp as i32) >> (3 & 31)) as u32);
                fl_a = ebp; fl_b = 0;
                fl_c = (((esi as i32) >> (3 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (3 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                fl_c = (((ebx as i32) >> (3 - 1)) as u32) & 1;
                ebx = (((ebx as i32) >> (3 & 31)) as u32);
                fl_a = ebx; fl_b = 0;
                fl_a = esi; fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x10), (edi));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x578015; continue; }
                pc = 0x577FE3;
                continue;
            }
            0x577FE3 => {
                fl_a = edi; fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x57800E; continue; }
                pc = 0x577FE7;
                continue;
            }
            0x577FE7 => {
                pc = 0x577FF0;
                continue;
            }
            0x577FF0 => {
                ecx = self.m.r32(0x7749D4);
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x10));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x577FFF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x577FFF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x577FA0, 0x577FFF);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x57801D; continue; }
                pc = 0x578003;
                continue;
            }
            0x578003 => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x577FF0; continue; }
                pc = 0x57800A;
                continue;
            }
            0x57800A => {
                edi = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x57800E;
                continue;
            }
            0x57800E => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = ebp;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x577FE3; continue; }
                pc = 0x578015;
                continue;
            }
            0x578015 => {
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
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x57801D => {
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
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

}
