//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x5041d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5041d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5041D0, 0);
        let mut pc = 0x5041D0u32;
        loop {
            match pc {
            0x5041D0 => {
                ecx = self.m.r32(esi.wrapping_add(4));
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                fl_a = ecx & ecx; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != 0 { pc = 0x5041E4; continue; }
                pc = 0x5041E0;
                continue;
            }
            0x5041E0 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5041EC;
                continue;
            }
            0x5041E4 => {
                edx = self.m.r32(esi.wrapping_add(8));
                fl_a = edx; fl_b = ecx;
                edx = edx.wrapping_sub(ecx);
                fl_c = (((edx as i32) >> (2 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (2 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                pc = 0x5041EC;
                continue;
            }
            0x5041EC => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x504229; continue; }
                pc = 0x5041F0;
                continue;
            }
            0x5041F0 => {
                eax = self.m.r32(esi.wrapping_add(0xC));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = edx; fl_b = eax;
                if fl_a >= fl_b { pc = 0x504229; continue; }
                pc = 0x5041FC;
                continue;
            }
            0x5041FC => {
                edi = self.m.r32(esi.wrapping_add(8));
                self.m.w8(esp.wrapping_add(0x14), (0) as u8);
                eax = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(esp.wrapping_add(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebx;
                eax = 1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50421B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_504560(&mut r) { self.gen_bt.push(0x50421B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5041D0, 0x50421B);
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                self.m.w32(esi.wrapping_add(8), (edi));
                edi = self.m.r32(esp);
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
            0x504229 => {
                edi = self.m.r32(esi.wrapping_add(8));
                fl_a = ecx; fl_b = edi;
                if fl_a <= fl_b { pc = 0x504235; continue; }
                pc = 0x504230;
                continue;
            }
            0x504230 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x504235);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x504235); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5041D0, 0x504235);
                pc = 0x504235;
                continue;
            }
            0x504235 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x14);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x504244);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_504250(&mut r) { self.gen_bt.push(0x504244); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5041D0, 0x504244);
                edi = self.m.r32(esp);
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

    /// WA 0x504250 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_504250(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x504250, 0);
        let mut pc = 0x504250u32;
        loop {
            match pc {
            0x504250 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x18));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esi.wrapping_add(4));
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x50426E; continue; }
                pc = 0x504262;
                continue;
            }
            0x504262 => {
                eax = self.m.r32(esi.wrapping_add(8));
                ecx = eax;
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                fl_c = (((ecx as i32) >> (2 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (2 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x504272; continue; }
                pc = 0x50426E;
                continue;
            }
            0x50426E => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x504291;
                continue;
            }
            0x504272 => {
                fl_a = edi; fl_b = eax;
                if fl_a <= fl_b { pc = 0x50427B; continue; }
                pc = 0x504276;
                continue;
            }
            0x504276 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50427B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x50427B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x504250, 0x50427B);
                pc = 0x50427B;
                continue;
            }
            0x50427B => {
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x504283; continue; }
                pc = 0x50427F;
                continue;
            }
            0x50427F => {
                fl_a = ebp; fl_b = esi;
                if fl_a == fl_b { pc = 0x504288; continue; }
                pc = 0x504283;
                continue;
            }
            0x504283 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x504288);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x504288); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x504250, 0x504288);
                pc = 0x504288;
                continue;
            }
            0x504288 => {
                ebx = self.m.r32(esp.wrapping_add(0x24));
                fl_a = ebx; fl_b = edi;
                ebx = ebx.wrapping_sub(edi);
                fl_c = (((ebx as i32) >> (2 - 1)) as u32) & 1;
                ebx = (((ebx as i32) >> (2 & 31)) as u32);
                fl_a = ebx; fl_b = 0;
                pc = 0x504291;
                continue;
            }
            0x504291 => {
                edx = self.m.r32(esp.wrapping_add(0x24));
                eax = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5042A3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5042e0(&mut r) { self.gen_bt.push(0x5042A3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x504250, 0x5042A3);
                edi = self.m.r32(esi.wrapping_add(4));
                fl_a = edi; fl_b = self.m.r32(esi.wrapping_add(8));
                if fl_a <= fl_b { pc = 0x5042B0; continue; }
                pc = 0x5042AB;
                continue;
            }
            0x5042AB => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5042B0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x5042B0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x504250, 0x5042B0);
                pc = 0x5042B0;
                continue;
            }
            0x5042B0 => {
                self.m.w32(esp.wrapping_add(0x24), (edi));
                edi = edi.wrapping_add(ebx.wrapping_mul(4));
                fl_a = edi; fl_b = self.m.r32(esi.wrapping_add(8));
                if fl_a > fl_b { pc = 0x5042C1; continue; }
                pc = 0x5042BC;
                continue;
            }
            0x5042BC => {
                fl_a = edi; fl_b = self.m.r32(esi.wrapping_add(4));
                if fl_a >= fl_b { pc = 0x5042C6; continue; }
                pc = 0x5042C1;
                continue;
            }
            0x5042C1 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5042C6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x5042C6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x504250, 0x5042C6);
                pc = 0x5042C6;
                continue;
            }
            0x5042C6 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                self.m.w32(eax.wrapping_add(4), (edi));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax, (esi));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5042e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5042e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5042E0, 0);
        let mut pc = 0x5042E0u32;
        loop {
            match pc {
            0x5042E0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60ACE0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x14;
                esp = esp.wrapping_sub(0x14);
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                ecx = self.m.r32(eax);
                eax = self.m.r32(esi.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(0x10), (esp));
                self.m.w32(ebp.wrapping_sub(0x14), (ecx));
                if fl_a != 0 { pc = 0x504316; continue; }
                pc = 0x504312;
                continue;
            }
            0x504312 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x504320;
                continue;
            }
            0x504316 => {
                ecx = self.m.r32(esi.wrapping_add(0xC));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_c = (((ecx as i32) >> (2 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (2 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                edx = ecx;
                pc = 0x504320;
                continue;
            }
            0x504320 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x504328; continue; }
                pc = 0x504324;
                continue;
            }
            0x504324 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x504330;
                continue;
            }
            0x504328 => {
                ecx = self.m.r32(esi.wrapping_add(8));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_c = (((ecx as i32) >> (2 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (2 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                pc = 0x504330;
                continue;
            }
            0x504330 => {
                edi = 0x3FFFFFFF;
                fl_a = edi; fl_b = ecx;
                edi = edi.wrapping_sub(ecx);
                fl_a = edi; fl_b = 1;
                if fl_a >= fl_b { pc = 0x504341; continue; }
                pc = 0x50433C;
                continue;
            }
            0x50433C => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x504341);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_44fa30(&mut r) { self.gen_bt.push(0x504341); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5042E0, 0x504341);
                pc = 0x504341;
                continue;
            }
            0x504341 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x504349; continue; }
                pc = 0x504345;
                continue;
            }
            0x504345 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x504351;
                continue;
            }
            0x504349 => {
                ecx = self.m.r32(esi.wrapping_add(8));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_c = (((ecx as i32) >> (2 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (2 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                pc = 0x504351;
                continue;
            }
            0x504351 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = edx; fl_b = ecx;
                if fl_a >= fl_b { pc = 0x504481; continue; }
                pc = 0x50435C;
                continue;
            }
            0x50435C => {
                ecx = edx;
                fl_c = (ecx >> (1 - 1)) & 1;
                ecx = (ecx >> (1 & 31));
                fl_a = ecx; fl_b = 0;
                edi = 0x3FFFFFFF;
                fl_a = edi; fl_b = ecx;
                edi = edi.wrapping_sub(ecx);
                fl_a = edi; fl_b = edx;
                if fl_a >= fl_b { pc = 0x504377; continue; }
                pc = 0x50436B;
                continue;
            }
            0x50436B => {
                self.m.w32(ebp.wrapping_add(8), (0));
                edx = self.m.r32(ebp.wrapping_add(8));
                pc = 0x50437C;
                continue;
            }
            0x504377 => {
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                self.m.w32(ebp.wrapping_add(8), (edx));
                pc = 0x50437C;
                continue;
            }
            0x50437C => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x504384; continue; }
                pc = 0x504380;
                continue;
            }
            0x504380 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x50438C;
                continue;
            }
            0x504384 => {
                ecx = self.m.r32(esi.wrapping_add(8));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_c = (((ecx as i32) >> (2 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (2 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                pc = 0x50438C;
                continue;
            }
            0x50438C => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = edx; fl_b = ecx;
                if fl_a >= fl_b { pc = 0x5043AB; continue; }
                pc = 0x504393;
                continue;
            }
            0x504393 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x50439B; continue; }
                pc = 0x504397;
                continue;
            }
            0x504397 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5043A3;
                continue;
            }
            0x50439B => {
                ecx = self.m.r32(esi.wrapping_add(8));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_c = (((ecx as i32) >> (2 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (2 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                pc = 0x5043A3;
                continue;
            }
            0x5043A3 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w32(ebp.wrapping_add(8), (ecx));
                edx = ecx;
                pc = 0x5043AB;
                continue;
            }
            0x5043AB => {
                fl_a = edx & edx; fl_b = 0;
                if fl_a != 0 { pc = 0x5043C0; continue; }
                pc = 0x5043AF;
                continue;
            }
            0x5043AF => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5043B6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ab8(&mut r) { self.gen_bt.push(0x5043B6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5042E0, 0x5043B6);
                ebx = eax;
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(ebp.wrapping_sub(0x18), (ebx));
                pc = 0x5043CC;
                continue;
            }
            0x5043C0 => {
                ecx = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5043C7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5902e0(&mut r) { self.gen_bt.push(0x5043C7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5042E0, 0x5043C7);
                ebx = eax;
                self.m.w32(ebp.wrapping_sub(0x18), (eax));
                pc = 0x5043CC;
                continue;
            }
            0x5043CC => {
                self.m.w32(ebp.wrapping_sub(4), (0));
                ecx = self.m.r32(ebp.wrapping_add(8));
                eax = self.m.r32(esi.wrapping_add(4));
                self.m.w8(ebp.wrapping_sub(0x1C), (0) as u8);
                edx = self.m.r32(ebp.wrapping_sub(0x1C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebp.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5043ED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_504590(&mut r) { self.gen_bt.push(0x5043ED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5042E0, 0x5043ED);
                edi = eax;
                eax = self.m.r32(ebp.wrapping_add(8));
                self.m.w8(ebp.wrapping_sub(0x1C), (0) as u8);
                edx = self.m.r32(ebp.wrapping_sub(0x1C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp.wrapping_sub(0x14);
                eax = 1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x504409);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_504560(&mut r) { self.gen_bt.push(0x504409); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5042E0, 0x504409);
                eax = self.m.r32(ebp.wrapping_add(8));
                edx = self.m.r32(esi.wrapping_add(8));
                self.m.w8(ebp.wrapping_sub(0x1C), (0) as u8);
                ecx = self.m.r32(ebp.wrapping_sub(0x1C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x504426);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_504590(&mut r) { self.gen_bt.push(0x504426); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5042E0, 0x504426);
                eax = self.m.r32(esi.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x504431; continue; }
                pc = 0x50442D;
                continue;
            }
            0x50442D => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x504439;
                continue;
            }
            0x504431 => {
                edi = self.m.r32(esi.wrapping_add(8));
                fl_a = edi; fl_b = eax;
                edi = edi.wrapping_sub(eax);
                fl_c = (((edi as i32) >> (2 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (2 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                pc = 0x504439;
                continue;
            }
            0x504439 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x504446; continue; }
                pc = 0x50443D;
                continue;
            }
            0x50443D => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x504443);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x504443); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5042E0, 0x504443);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x504446;
                continue;
            }
            0x504446 => {
                edx = self.m.r32(ebp.wrapping_add(8));
                eax = ebx.wrapping_add(edx.wrapping_mul(4));
                ecx = ebx.wrapping_add(edi.wrapping_mul(4)).wrapping_add(4);
                self.m.w32(esi.wrapping_add(0xC), (eax));
                self.m.w32(esi.wrapping_add(8), (ecx));
                self.m.w32(esi.wrapping_add(4), (ebx));
                ecx = self.m.r32(ebp.wrapping_sub(0xC));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x504481 => {
                ebx = self.m.r32(esi.wrapping_add(8));
                edi = self.m.r32(ebp.wrapping_add(0x10));
                eax = ebx;
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 1;
                if fl_a >= fl_b { pc = 0x5044D8; continue; }
                pc = 0x504493;
                continue;
            }
            0x504493 => {
                ecx = edi.wrapping_add(4);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50449F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_504520(&mut r) { self.gen_bt.push(0x50449F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5042E0, 0x50449F);
                self.m.w32(ebp.wrapping_sub(4), (2));
                ecx = self.m.r32(esi.wrapping_add(8));
                edx = ecx;
                fl_a = edx; fl_b = edi;
                edx = edx.wrapping_sub(edi);
                fl_c = (((edx as i32) >> (2 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (2 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = 1;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                self.m.w8(ebp.wrapping_add(8), (0) as u8);
                edx = self.m.r32(ebp.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebp.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp.wrapping_sub(0x14);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5044CC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_504560(&mut r) { self.gen_bt.push(0x5044CC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5042E0, 0x5044CC);
                let addo = 4;
                { let v = (self.m.r32(esi.wrapping_add(8)).wrapping_add(4)); self.m.w32(esi.wrapping_add(8), v); }
                fl_a = self.m.r32(esi.wrapping_add(8)); fl_b = addo;
                esi = self.m.r32(esi.wrapping_add(8));
                ecx = esi.wrapping_sub(4);
                pc = 0x504500;
                continue;
            }
            0x5044D8 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebx.wrapping_sub(4);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5044E2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_504520(&mut r) { self.gen_bt.push(0x5044E2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5042E0, 0x5044E2);
                self.m.w32(esi.wrapping_add(8), (eax));
                eax = ebx.wrapping_sub(4);
                fl_a = edi; fl_b = eax;
                if fl_a == fl_b { pc = 0x5044FD; continue; }
                pc = 0x5044EC;
                continue;
            }
            0x5044EC => {
                fl_a = ebx; fl_b = eax;
                ebx = ebx.wrapping_sub(eax);
                pc = 0x5044F0;
                continue;
            }
            0x5044F0 => {
                ecx = self.m.r32(eax.wrapping_sub(4));
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                fl_a = eax; fl_b = edi;
                self.m.w32(ebx.wrapping_add(eax.wrapping_mul(1)), (ecx));
                if fl_a != fl_b { pc = 0x5044F0; continue; }
                pc = 0x5044FD;
                continue;
            }
            0x5044FD => {
                ecx = edi.wrapping_add(4);
                pc = 0x504500;
                continue;
            }
            0x504500 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp.wrapping_sub(0x14);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x504509);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_504540(&mut r) { self.gen_bt.push(0x504509); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5042E0, 0x504509);
                ecx = self.m.r32(ebp.wrapping_sub(0xC));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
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

    /// WA 0x504520 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_504520(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x504520, 0);
        let mut pc = 0x504520u32;
        loop {
            match pc {
            0x504520 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0xC));
                self.m.w8(esp, (0) as u8);
                eax = self.m.r32(esp);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x14));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50453C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_504590(&mut r) { self.gen_bt.push(0x50453C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x504520, 0x50453C);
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

    /// WA 0x504540 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_504540(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x504540, 0);
        let mut pc = 0x504540u32;
        loop {
            match pc {
            0x504540 => {
                eax = self.m.r32(esp.wrapping_add(4));
                fl_a = eax; fl_b = ecx;
                if fl_a == fl_b { pc = 0x50455C; continue; }
                pc = 0x504548;
                continue;
            }
            0x504548 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x504550;
                continue;
            }
            0x504550 => {
                esi = self.m.r32(edx);
                self.m.w32(eax, (esi));
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = ecx;
                if fl_a != fl_b { pc = 0x504550; continue; }
                pc = 0x50455B;
                continue;
            }
            0x50455B => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x50455C;
                continue;
            }
            0x50455C => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x504560 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_504560(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x504560, 0);
        let mut pc = 0x504560u32;
        loop {
            match pc {
            0x504560 => {
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp.wrapping_add(4));
                if fl_a == 0 { pc = 0x504583; continue; }
                pc = 0x504568;
                continue;
            }
            0x504568 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x504570;
                continue;
            }
            0x504570 => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x504578; continue; }
                pc = 0x504574;
                continue;
            }
            0x504574 => {
                esi = self.m.r32(edx);
                self.m.w32(ecx, (esi));
                pc = 0x504578;
                continue;
            }
            0x504578 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x504570; continue; }
                pc = 0x504582;
                continue;
            }
            0x504582 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x504583;
                continue;
            }
            0x504583 => {
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x504590 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_504590(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x504590, 0);
        let mut pc = 0x504590u32;
        loop {
            match pc {
            0x504590 => {
                ecx = self.m.r32(esp.wrapping_add(4));
                fl_a = ecx; fl_b = edx;
                if fl_a == fl_b { pc = 0x5045B3; continue; }
                pc = 0x504598;
                continue;
            }
            0x504598 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5045A0;
                continue;
            }
            0x5045A0 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5045A8; continue; }
                pc = 0x5045A4;
                continue;
            }
            0x5045A4 => {
                esi = self.m.r32(ecx);
                self.m.w32(eax, (esi));
                pc = 0x5045A8;
                continue;
            }
            0x5045A8 => {
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = edx;
                if fl_a != fl_b { pc = 0x5045A0; continue; }
                pc = 0x5045B2;
                continue;
            }
            0x5045B2 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5045B3;
                continue;
            }
            0x5045B3 => {
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5045c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5045c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5045C0, 0);
        let mut pc = 0x5045C0u32;
        loop {
            match pc {
            0x5045C0 => {
                eax = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B728; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x14));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x18));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xD; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5045ED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fed50(&mut r) { self.gen_bt.push(0x5045ED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5045C0, 0x5045ED);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (ebx));
                ecx = self.m.r32(edi);
                edx = self.m.r32(edi.wrapping_add(4));
                eax = self.m.r32(edi.wrapping_add(8));
                self.m.w32(esi.wrapping_add(0x10C), (ecx));
                ecx = self.m.r32(edi.wrapping_add(0xC));
                self.m.w32(esi.wrapping_add(0x110), (edx));
                self.m.w32(esi.wrapping_add(0x114), (eax));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                let addo = 0x600;
                eax = eax.wrapping_add(0x600);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi, (0x6642E8));
                self.m.w32(esi.wrapping_add(0x20), (0x15));
                self.m.w32(esi.wrapping_add(0x118), (ecx));
                self.m.w32(esi.wrapping_add(0x108), (ebx));
                self.m.w32(esi.wrapping_add(0x104), (ebx));
                self.m.w32(esi.wrapping_add(0xFC), (ebx));
                ecx = self.m.r32(eax.wrapping_add(0x3000));
                fl_a = ecx; fl_b = ebx;
                if fl_a != fl_b { pc = 0x50464C; continue; }
                pc = 0x504647;
                continue;
            }
            0x504647 => {
                ecx = ecx | 0xFFFFFFFF;
                fl_a = ecx; fl_b = 0;
                pc = 0x504679;
                continue;
            }
            0x50464C => {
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
                pc = 0x504679;
                continue;
            }
            0x504679 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x600;
                eax = eax.wrapping_add(0x600);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x100), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50468D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541790(&mut r) { self.gen_bt.push(0x50468D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5045C0, 0x50468D);
                eax = self.m.r32(edi);
                edi = self.m.r32(edi.wrapping_add(4));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0xCC), (0x8000));
                self.m.w32(esi.wrapping_add(0x34), (0x400002));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5046A9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x5046A9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5045C0, 0x5046A9);
                ecx = self.m.r32(esp.wrapping_add(0xC));
                eax = 0x9999;
                self.m.w32(esi.wrapping_add(0x6C), (eax));
                self.m.w32(esi.wrapping_add(0x70), (eax));
                self.m.w32(esi.wrapping_add(0x90), (ebx));
                self.m.w32(esi.wrapping_add(0x5C), (ebx));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0x94), (0xFFFE0000));
                self.m.w32(esi.wrapping_add(0x4C), (0x10000));
                self.m.w32(esi.wrapping_add(0x3C), (1));
                eax = esi;
                esi = self.m.r32(esp);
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

    /// WA 0x5046f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5046f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5046F0, 0);
        let mut pc = 0x5046F0u32;
        loop {
            match pc {
            0x5046F0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi.wrapping_add(0x100));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x2C));
                let addo = 0x600;
                eax = eax.wrapping_add(0x600);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi, (0x6642E8));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50470D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541860(&mut r) { self.gen_bt.push(0x50470D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5046F0, 0x50470D);
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x504714);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fef30(&mut r) { self.gen_bt.push(0x504714); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5046F0, 0x504714);
                fl_a = (((self.m.r8(esp.wrapping_add(8)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x504724; continue; }
                pc = 0x50471B;
                continue;
            }
            0x50471B => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x504721);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x504721); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5046F0, 0x504721);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x504724;
                continue;
            }
            0x504724 => {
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

    /// WA 0x504730 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_504730(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x504730, 0);
        let mut pc = 0x504730u32;
        loop {
            match pc {
            0x504730 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50473E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff1c0(&mut r) { self.gen_bt.push(0x50473E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x504730, 0x50473E);
                eax = self.m.r32(esi);
                ecx = self.m.r32(esi.wrapping_add(0xC));
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)), (0x15) as u8);
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0xC));
                let addo = 0xFC;
                edi = edi.wrapping_add(0xFC);
                fl_a = edi; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x20;
                self.m.w32(esi.wrapping_add(8), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x504762);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x504762); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x504730, 0x504762);
                eax = edi.wrapping_sub(0x1F);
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

    /// WA 0x504770 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_504770(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x504770, 0);
        let mut pc = 0x504770u32;
        loop {
            match pc {
            0x504770 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                eax = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x45E0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5047B1; continue; }
                pc = 0x50477F;
                continue;
            }
            0x50477F => {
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
                { let v = 0x6D; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5047B1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff020(&mut r) { self.gen_bt.push(0x5047B1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x504770, 0x5047B1);
                pc = 0x5047B1;
                continue;
            }
            0x5047B1 => {
                edx = self.m.r32(esp.wrapping_add(0xC));
                eax = self.m.r32(esp.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5047C2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ffed0(&mut r) { self.gen_bt.push(0x5047C2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x504770, 0x5047C2);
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

    /// HandleMessage (vtable slot 2; the viewer's render message 3)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5047d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5047D0, 0);
        let mut pc = 0x5047D0u32;
        loop {
            match pc {
            0x5047D0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0xC));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                ecx = eax.wrapping_sub(2);
                fl_a = ecx; fl_b = 0x49;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a > fl_b { pc = 0x504A66; continue; }
                pc = 0x5047EB;
                continue;
            }
            0x5047EB => {
                ecx = (self.m.r8(ecx.wrapping_add(0x504A98)) as u32);
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x504A84));
                continue;
            }
            0x5047F9 => {
                edx = self.m.r32(ebp.wrapping_add(0x14));
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebp.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50480D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff280(&mut r) { self.gen_bt.push(0x50480D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5047D0, 0x50480D);
                ebx = self.m.r32(esi.wrapping_add(0x84));
                edi = self.m.r32(esi.wrapping_add(0x88));
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x504820);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb580(&mut r) { self.gen_bt.push(0x504820); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5047D0, 0x504820);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x50484E; continue; }
                pc = 0x504824;
                continue;
            }
            0x504824 => {
                eax = self.m.r32(esi.wrapping_add(0x100));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x2C));
                let addo = 0x600;
                eax = eax.wrapping_add(0x600);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x504838);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541790(&mut r) { self.gen_bt.push(0x504838); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5047D0, 0x504838);
                { let v = 0xD; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x504844);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547d10(&mut r) { self.gen_bt.push(0x504844); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5047D0, 0x504844);
                edx = 0xC;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50484E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547ed0(&mut r) { self.gen_bt.push(0x50484E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5047D0, 0x50484E);
                pc = 0x50484E;
                continue;
            }
            0x50484E => {
                fl_a = self.m.r32(esi.wrapping_add(0xB0)); fl_b = 0;
                if fl_a == fl_b { pc = 0x504871; continue; }
                pc = 0x504857;
                continue;
            }
            0x504857 => {
                fl_a = self.m.r32(esi.wrapping_add(0xFC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x504871; continue; }
                pc = 0x504860;
                continue;
            }
            0x504860 => {
                self.m.w32(esi.wrapping_add(0x34), (0x400000));
                self.m.w32(esi.wrapping_add(0xFC), (1));
                pc = 0x504871;
                continue;
            }
            0x504871 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = edi;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0x5E4));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x504895; continue; }
                pc = 0x504881;
                continue;
            }
            0x504881 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(4));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50488C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50488C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5047D0, 0x50488C);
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
            0x504895 => {
                let addo = 0x51E;
                { let v = (self.m.r32(esi.wrapping_add(0x108)).wrapping_add(0x51E)); self.m.w32(esi.wrapping_add(0x108), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x108)); fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(0xFC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x504A7A; continue; }
                pc = 0x5048AC;
                continue;
            }
            0x5048AC => {
                let addo = 0x4000;
                { let v = (self.m.r32(esi.wrapping_add(0x104)).wrapping_add(0x4000)); self.m.w32(esi.wrapping_add(0x104), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x104)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x104));
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x504A7A; continue; }
                pc = 0x5048C7;
                continue;
            }
            0x5048C7 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                let addo = 0xFFFF0000;
                { let v = (self.m.r32(esi.wrapping_add(0x104)).wrapping_add(0xFFFF0000)); self.m.w32(esi.wrapping_add(0x104), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x104)); fl_b = addo;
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
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5048FD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5472c0(&mut r) { self.gen_bt.push(0x5048FD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5047D0, 0x5048FD);
                fl_a = self.m.r32(esi.wrapping_add(0x104)); fl_b = 0x10000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5048C7; continue; }
                pc = 0x504909;
                continue;
            }
            0x504909 => {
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
            0x504912 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (eax & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50491A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5003d0(&mut r) { self.gen_bt.push(0x50491A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5047D0, 0x50491A);
                ecx = self.m.r32(esi.wrapping_add(0x100));
                fl_a = ecx & ecx; fl_b = 0;
                eax = self.m.r32(esi.wrapping_add(0x2C));
                if (fl_a as i32) >= 0 { pc = 0x50493D; continue; }
                pc = 0x504927;
                continue;
            }
            0x504927 => {
                edi = self.m.r32(eax.wrapping_add(0x3608));
                fl_a = edi; fl_b = 0x100;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x504944; continue; }
                pc = 0x504935;
                continue;
            }
            0x504935 => {
                edi = self.m.r32(eax.wrapping_add(0x3604));
                pc = 0x504944;
                continue;
            }
            0x50493D => {
                edi = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x2600));
                pc = 0x504944;
                continue;
            }
            0x504944 => {
                ecx = self.m.r32(esi.wrapping_add(0x114));
                ebx = self.m.r32(eax.wrapping_add(0x24));
                edx = ecx;
                edx = edx.wrapping_mul(0xBB8);
                edx = self.m.r32(edx.wrapping_add(ebx.wrapping_mul(1)).wrapping_sub(0x750));
                let addo = 0x140000;
                edi = edi.wrapping_add(0x140000);
                fl_a = edi; fl_b = addo;
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x5049A5; continue; }
                pc = 0x504966;
                continue;
            }
            0x504966 => {
                fl_a = self.m.r32(esi.wrapping_add(0x118)); fl_b = 0;
                ecx = edx.wrapping_add(0xD);
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x504978; continue; }
                pc = 0x504972;
                continue;
            }
            0x504972 => {
                ecx = ecx ^ 0x40000;
                fl_a = ecx; fl_b = 0;
                pc = 0x504978;
                continue;
            }
            0x504978 => {
                fl_a = self.m.r32(esi.wrapping_add(0xFC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x504988; continue; }
                pc = 0x504981;
                continue;
            }
            0x504981 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x504986);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565d60(&mut r) { self.gen_bt.push(0x504986); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5047D0, 0x504986);
                ecx = eax;
                pc = 0x504988;
                continue;
            }
            0x504988 => {
                eax = self.m.r32(esi.wrapping_add(0x88));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x84));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x108));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5049A3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547f30(&mut r) { self.gen_bt.push(0x5049A3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5047D0, 0x5049A3);
                pc = 0x5049DC;
                continue;
            }
            0x5049A5 => {
                edx = self.m.r32(esi.wrapping_add(0xFC));
                ecx = edx.wrapping_add(ecx.wrapping_mul(2));
                ecx = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x42C));
                edx = self.m.r32(ecx.wrapping_add(0x14));
                eax = self.m.r32(esi.wrapping_add(0x88));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ecx.wrapping_add(0x18));
                let addo = 0xFFF40000;
                eax = eax.wrapping_add(0xFFF40000);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x84));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5049DC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547f00(&mut r) { self.gen_bt.push(0x5049DC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5047D0, 0x5049DC);
                pc = 0x5049DC;
                continue;
            }
            0x5049DC => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5049E3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_500630(&mut r) { self.gen_bt.push(0x5049E3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5047D0, 0x5049E3);
                eax = self.m.r32(ebp.wrapping_add(0x14));
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                edx = self.m.r32(ebp.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5049FA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff280(&mut r) { self.gen_bt.push(0x5049FA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5047D0, 0x5049FA);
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
            0x504A03 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0xFC)); fl_b = edi;
                if fl_a != fl_b { pc = 0x504A7A; continue; }
                pc = 0x504A0D;
                continue;
            }
            0x504A0D => {
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(ebp.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x504A21);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff280(&mut r) { self.gen_bt.push(0x504A21); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5047D0, 0x504A21);
                self.m.w32(esi.wrapping_add(0x90), (edi));
                self.m.w32(esi.wrapping_add(0xD4), (edi));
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
            0x504A36 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0xFC)); fl_b = edi;
                if fl_a != fl_b { pc = 0x504A7A; continue; }
                pc = 0x504A40;
                continue;
            }
            0x504A40 => {
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(ebp.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ecx.wrapping_add(0x14), (edi));
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x504A57);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff280(&mut r) { self.gen_bt.push(0x504A57); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5047D0, 0x504A57);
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
            0x504A66 => {
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(ebp.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x504A7A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff280(&mut r) { self.gen_bt.push(0x504A7A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5047D0, 0x504A7A);
                pc = 0x504A7A;
                continue;
            }
            0x504A7A => {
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

    /// WA 0x504af0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_504af0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x504AF0, 0);
        let mut pc = 0x504AF0u32;
        loop {
            match pc {
            0x504AF0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B728; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x14));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x20));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 9; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x11; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x504B22);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fed50(&mut r) { self.gen_bt.push(0x504B22); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x504AF0, 0x504B22);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                let addo = 0x600;
                eax = eax.wrapping_add(0x600);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi, (0x664338));
                self.m.w32(esi.wrapping_add(0x20), (0x1E));
                self.m.w32(esi.wrapping_add(0xFC), (ebx));
                self.m.w32(esi.wrapping_add(0x104), (ebx));
                self.m.w32(esi.wrapping_add(0x108), (0x32));
                self.m.w32(esi.wrapping_add(0x10C), (ebx));
                ecx = self.m.r32(eax.wrapping_add(0x3000));
                fl_a = ecx; fl_b = ebx;
                if fl_a != fl_b { pc = 0x504B68; continue; }
                pc = 0x504B63;
                continue;
            }
            0x504B63 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x504B97;
                continue;
            }
            0x504B68 => {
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
                pc = 0x504B97;
                continue;
            }
            0x504B97 => {
                self.m.w32(esi.wrapping_add(0x100), (eax));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x2C));
                let addo = 0x600;
                eax = eax.wrapping_add(0x600);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x504BAB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541790(&mut r) { self.gen_bt.push(0x504BAB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x504AF0, 0x504BAB);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x34), (2));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x504BB8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x504BB8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x504AF0, 0x504BB8);
                ecx = self.m.r32(esi.wrapping_add(0x2C));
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
                edx = edx | 0x40180E;
                fl_a = edx; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x2C)); fl_b = ebx;
                self.m.w32(esi.wrapping_add(0x34), (edx));
                self.m.w32(esi.wrapping_add(0x6C), (ebx));
                self.m.w32(esi.wrapping_add(0x70), (0x8000));
                self.m.w32(esi.wrapping_add(0x5C), (ebx));
                self.m.w32(esi.wrapping_add(0x4C), (0x10000));
                self.m.w32(esi.wrapping_add(0x3C), (1));
                if fl_a == fl_b { pc = 0x504C64; continue; }
                pc = 0x504C06;
                continue;
            }
            0x504C06 => {
                edx = edi;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0x5E0));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x504C64; continue; }
                pc = 0x504C13;
                continue;
            }
            0x504C13 => {
                ecx = self.m.r32(esi.wrapping_add(0x34));
                edx = self.m.r32(esi.wrapping_add(0xDC));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x528));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x504C30);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb9d0(&mut r) { self.gen_bt.push(0x504C30); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x504AF0, 0x504C30);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x504C64; continue; }
                pc = 0x504C34;
                continue;
            }
            0x504C34 => {
                fl_a = self.m.r32(esi.wrapping_add(0xAC)); fl_b = ebx;
                self.m.w32(esi.wrapping_add(0x84), (ebp));
                self.m.w32(esi.wrapping_add(0x88), (edi));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x504C4E; continue; }
                pc = 0x504C48;
                continue;
            }
            0x504C48 => {
                self.m.w32(esi.wrapping_add(0xAC), (ebx));
                pc = 0x504C4E;
                continue;
            }
            0x504C4E => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                let addo = 0x10000;
                edi = edi.wrapping_add(0x10000);
                fl_a = edi; fl_b = addo;
                ecx = edi;
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0x5E0));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x504C13; continue; }
                pc = 0x504C64;
                continue;
            }
            0x504C64 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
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

    /// WA 0x504c80 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_504c80(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x504C80, 0);
        let mut pc = 0x504C80u32;
        loop {
            match pc {
            0x504C80 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi.wrapping_add(0x100));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x2C));
                let addo = 0x600;
                eax = eax.wrapping_add(0x600);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi, (0x664338));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x504C9D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541860(&mut r) { self.gen_bt.push(0x504C9D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x504C80, 0x504C9D);
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x504CA4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fef30(&mut r) { self.gen_bt.push(0x504CA4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x504C80, 0x504CA4);
                fl_a = (((self.m.r8(esp.wrapping_add(8)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x504CB4; continue; }
                pc = 0x504CAB;
                continue;
            }
            0x504CAB => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x504CB1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x504CB1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x504C80, 0x504CB1);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x504CB4;
                continue;
            }
            0x504CB4 => {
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

    /// WA 0x504cc0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_504cc0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x504CC0, 0);
        let mut pc = 0x504CC0u32;
        loop {
            match pc {
            0x504CC0 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x504CC8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff080(&mut r) { self.gen_bt.push(0x504CC8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x504CC0, 0x504CC8);
                self.m.w32(esi, (0x664338));
                let addo = 1;
                { let v = (self.m.r32(edi.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(edi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(edi.wrapping_add(0xC)); fl_b = addo;
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = self.m.r32(edi.wrapping_add(0xC));
                ecx = eax.wrapping_add(3);
                eax = self.m.r32(edi);
                ecx = ecx & 0xFFFFFFFC;
                fl_a = ecx; fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x29;
                self.m.w32(edi.wrapping_add(0xC), (ecx));
                ecx = self.m.r32(eax);
                self.m.w32(esi.wrapping_add(0xFC), (ecx));
                edx = self.m.r32(eax.wrapping_add(4));
                self.m.w32(esi.wrapping_add(0x100), (edx));
                ecx = self.m.r32(eax.wrapping_add(8));
                self.m.w32(esi.wrapping_add(0x104), (ecx));
                edx = self.m.r32(eax.wrapping_add(0xC));
                self.m.w32(esi.wrapping_add(0x108), (edx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x504D24; continue; }
                pc = 0x504D14;
                continue;
            }
            0x504D14 => {
                eax = self.m.r32(eax.wrapping_add(0x10));
                self.m.w32(esi.wrapping_add(0x10C), (eax));
                let addo = 0x14;
                { let v = (self.m.r32(edi.wrapping_add(0xC)).wrapping_add(0x14)); self.m.w32(edi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(edi.wrapping_add(0xC)); fl_b = addo;
                eax = esi;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x504D24 => {
                ecx = self.m.r32(eax.wrapping_add(0x10));
                self.m.w32(esi.wrapping_add(0x10C), (ecx));
                edx = self.m.r32(eax.wrapping_add(0x14));
                self.m.w32(esi.wrapping_add(0x110), (edx));
                let addo = 0x18;
                { let v = (self.m.r32(edi.wrapping_add(0xC)).wrapping_add(0x18)); self.m.w32(edi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(edi.wrapping_add(0xC)); fl_b = addo;
                eax = esi;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x504d40 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_504d40(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x504D40, 0);
        let mut pc = 0x504D40u32;
        loop {
            match pc {
            0x504D40 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x504D4E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff1c0(&mut r) { self.gen_bt.push(0x504D4E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x504D40, 0x504D4E);
                eax = self.m.r32(esi);
                ecx = self.m.r32(esi.wrapping_add(0xC));
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)), (0x1E) as u8);
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0xC));
                self.m.w32(esi.wrapping_add(8), (eax));
                edx = self.m.r32(edi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                let addo = 0xFC;
                edi = edi.wrapping_add(0xFC);
                fl_a = edi; fl_b = addo;
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x29;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x14;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x504D81; continue; }
                pc = 0x504D7C;
                continue;
            }
            0x504D7C => {
                edi = 0x18;
                pc = 0x504D81;
                continue;
            }
            0x504D81 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x504D86);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x504D86); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x504D40, 0x504D86);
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

    /// WA 0x504d90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_504d90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x504D90, 0);
        let mut pc = 0x504D90u32;
        loop {
            match pc {
            0x504D90 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                eax = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x45E0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x504DD1; continue; }
                pc = 0x504D9F;
                continue;
            }
            0x504D9F => {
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
                { let v = 0x72; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x504DD1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff020(&mut r) { self.gen_bt.push(0x504DD1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x504D90, 0x504DD1);
                pc = 0x504DD1;
                continue;
            }
            0x504DD1 => {
                edx = self.m.r32(esp.wrapping_add(0xC));
                eax = self.m.r32(esp.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x504DE2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ffed0(&mut r) { self.gen_bt.push(0x504DE2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x504D90, 0x504DE2);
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

    /// WA 0x504df0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_504df0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x504DF0, 0);
        let mut pc = 0x504DF0u32;
        loop {
            match pc {
            0x504DF0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60ACD0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x3C;
                esp = esp.wrapping_sub(0x3C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x17);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x504E18);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x504E18); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x504DF0, 0x504E18);
                edi = self.m.r32(esi.wrapping_add(0x84));
                ebx = self.m.r32(esi.wrapping_add(0x88));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                eax = self.m.r32(esi.wrapping_add(0x110));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x32; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x64; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x504E3E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_548080(&mut r) { self.gen_bt.push(0x504E3E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x504DF0, 0x504E3E);
                ecx = self.m.r32(esi.wrapping_add(0x110));
                self.m.w32(esp.wrapping_add(0x1C), (ebx));
                ebx = 0xFFF80000;
                { let v = 0xD8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x1C), (edi));
                self.m.w32(esp.wrapping_add(0x2C), (0));
                self.m.w32(esp.wrapping_add(0x30), (4));
                self.m.w32(esp.wrapping_add(0x34), (1));
                self.m.w32(esp.wrapping_add(0x38), (0x1388));
                self.m.w32(esp.wrapping_add(0x3C), (0x64));
                self.m.w32(esp.wrapping_add(0x40), (0xF));
                self.m.w32(esp.wrapping_add(0x44), (0));
                self.m.w32(esp.wrapping_add(0x48), (ecx));
                self.m.w32(esp.wrapping_add(0x24), (ebx));
                self.m.w32(esp.wrapping_add(0x28), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x504E9F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x504E9F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x504DF0, 0x504E9F);
                { let v = 0xB8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x504EAE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x504EAE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x504DF0, 0x504EAE);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (edi));
                fl_a = edi & edi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x50), (0));
                if fl_a == 0 { pc = 0x504ED3; continue; }
                pc = 0x504EC1;
                continue;
            }
            0x504EC1 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x1C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x504ED3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54f4c0(&mut r) { self.gen_bt.push(0x504ED3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x504DF0, 0x504ED3);
                pc = 0x504ED3;
                continue;
            }
            0x504ED3 => {
                self.m.w32(esp.wrapping_add(0x50), (0xFFFFFFFF));
                { let v = 0xD8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x24), (0x80000));
                self.m.w32(esp.wrapping_add(0x28), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x504EF1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x504EF1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x504DF0, 0x504EF1);
                { let v = 0xB8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x504F00);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x504F00); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x504DF0, 0x504F00);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (edi));
                fl_a = edi & edi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x50), (1));
                if fl_a == 0 { pc = 0x504F25; continue; }
                pc = 0x504F13;
                continue;
            }
            0x504F13 => {
                edx = self.m.r32(esp.wrapping_add(0x10));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x1C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x504F25);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54f4c0(&mut r) { self.gen_bt.push(0x504F25); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x504DF0, 0x504F25);
                pc = 0x504F25;
                continue;
            }
            0x504F25 => {
                self.m.w32(esp.wrapping_add(0x50), (0xFFFFFFFF));
                self.m.w32(esp.wrapping_add(0x20), (ebx));
                ebx = 0x80000;
                { let v = 0xD8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x28), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x504F44);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x504F44); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x504DF0, 0x504F44);
                { let v = 0xB8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x504F53);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x504F53); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x504DF0, 0x504F53);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (edi));
                fl_a = edi & edi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x50), (2));
                if fl_a == 0 { pc = 0x504F78; continue; }
                pc = 0x504F66;
                continue;
            }
            0x504F66 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x504F78);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54f4c0(&mut r) { self.gen_bt.push(0x504F78); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x504DF0, 0x504F78);
                pc = 0x504F78;
                continue;
            }
            0x504F78 => {
                self.m.w32(esp.wrapping_add(0x50), (0xFFFFFFFF));
                { let v = 0xD8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x24), (ebx));
                self.m.w32(esp.wrapping_add(0x28), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x504F92);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x504F92); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x504DF0, 0x504F92);
                { let v = 0xB8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x504FA1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x504FA1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x504DF0, 0x504FA1);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (edi));
                fl_a = edi & edi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x50), (3));
                if fl_a == 0 { pc = 0x504FC6; continue; }
                pc = 0x504FB4;
                continue;
            }
            0x504FB4 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x1C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x504FC6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54f4c0(&mut r) { self.gen_bt.push(0x504FC6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x504DF0, 0x504FC6);
                pc = 0x504FC6;
                continue;
            }
            0x504FC6 => {
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                { let v = 0x3B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                edi = esi;
                self.m.w32(esp.wrapping_add(0x58), (0xFFFFFFFF));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x504FE0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x504FE0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x504DF0, 0x504FE0);
                ecx = self.m.r32(esp.wrapping_add(0x48));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x48;
                esp = esp.wrapping_add(0x48);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x505000 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_505000(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x505000, 0);
        let mut pc = 0x505000u32;
        loop {
            match pc {
            0x505000 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(esi.wrapping_add(0x100));
                ebx = self.m.r32(esi.wrapping_add(0x84));
                ebp = self.m.r32(esi.wrapping_add(0x88));
                let addo = 0x600;
                eax = eax.wrapping_add(0x600);
                fl_a = eax; fl_b = addo;
                fl_a = ecx & ecx; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) >= 0 { pc = 0x50503A; continue; }
                pc = 0x505024;
                continue;
            }
            0x505024 => {
                edi = self.m.r32(eax.wrapping_add(0x3008));
                fl_a = edi; fl_b = 0x100;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x505041; continue; }
                pc = 0x505032;
                continue;
            }
            0x505032 => {
                edi = self.m.r32(eax.wrapping_add(0x3004));
                pc = 0x505041;
                continue;
            }
            0x50503A => {
                edi = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x2000));
                pc = 0x505041;
                continue;
            }
            0x505041 => {
                eax = self.m.r32(esi.wrapping_add(0x104));
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = self.m.r32(esi.wrapping_add(0x108)) as i32 as i64; if d == 0 { return Err(Gap::Insn(0x50504C)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = eax; fl_b = 3;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x50505C; continue; }
                pc = 0x505057;
                continue;
            }
            0x505057 => {
                eax = 3;
                pc = 0x50505C;
                continue;
            }
            0x50505C => {
                fl_a = self.m.r32(esi.wrapping_add(0xB0)); fl_b = 0;
                ecx = eax.wrapping_add(0x6E);
                if fl_a == fl_b { pc = 0x50506F; continue; }
                pc = 0x505068;
                continue;
            }
            0x505068 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50506D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565d60(&mut r) { self.gen_bt.push(0x50506D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x505000, 0x50506D);
                ecx = eax;
                pc = 0x50506F;
                continue;
            }
            0x50506F => {
                esi = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(esi.wrapping_add(0x77D4));
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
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
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x524));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x100001;
                edi = edi.wrapping_add(0x100001);
                fl_a = edi; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5050A3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542060(&mut r) { self.gen_bt.push(0x5050A3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x505000, 0x5050A3);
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

    /// HandleMessage (vtable slot 2; the viewer's render message 3)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5050b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5050B0, 0);
        let mut pc = 0x5050B0u32;
        loop {
            match pc {
            0x5050B0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0x424;
                esp = esp.wrapping_sub(0x424);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_add(0xC));
                eax = edi.wrapping_sub(2);
                fl_a = eax; fl_b = 0x49;
                ebx = ecx;
                if fl_a > fl_b { pc = 0x50539B; continue; }
                pc = 0x5050D0;
                continue;
            }
            0x5050D0 => {
                eax = (self.m.r8(eax.wrapping_add(0x5053CC)) as u32);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x5053B8));
                continue;
            }
            0x5050DE => {
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(ebp.wrapping_add(0x10));
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5050F2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff280(&mut r) { self.gen_bt.push(0x5050F2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5050B0, 0x5050F2);
                fl_a = self.m.r32(ebx.wrapping_add(0xB0)); fl_b = 0;
                esi = self.m.r32(ebx.wrapping_add(0x84));
                edi = self.m.r32(ebx.wrapping_add(0x88));
                self.m.w32(esp.wrapping_add(0x10), (esi));
                self.m.w32(esp.wrapping_add(0xC), (edi));
                if fl_a == fl_b { pc = 0x505119; continue; }
                pc = 0x50510F;
                continue;
            }
            0x50510F => {
                self.m.w32(ebx.wrapping_add(0xFC), (1));
                pc = 0x505119;
                continue;
            }
            0x505119 => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x505120);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb580(&mut r) { self.gen_bt.push(0x505120); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5050B0, 0x505120);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x505150; continue; }
                pc = 0x505124;
                continue;
            }
            0x505124 => {
                ecx = self.m.r32(ebx.wrapping_add(0x100));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x600;
                eax = eax.wrapping_add(0x600);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x505138);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541790(&mut r) { self.gen_bt.push(0x505138); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5050B0, 0x505138);
                { let v = 0xC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x505144);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547d10(&mut r) { self.gen_bt.push(0x505144); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5050B0, 0x505144);
                edx = 0xC;
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x505150);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547ed0(&mut r) { self.gen_bt.push(0x505150); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5050B0, 0x505150);
                pc = 0x505150;
                continue;
            }
            0x505150 => {
                fl_a = self.m.r32(ebx.wrapping_add(0xB0)); fl_b = 0;
                if fl_a == fl_b { pc = 0x505201; continue; }
                pc = 0x50515D;
                continue;
            }
            0x50515D => {
                let addo = 0x4000;
                { let v = (self.m.r32(ebx.wrapping_add(0x10C)).wrapping_add(0x4000)); self.m.w32(ebx.wrapping_add(0x10C), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x10C)); fl_b = addo;
                eax = self.m.r32(ebx.wrapping_add(0x10C));
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5051E7; continue; }
                pc = 0x505174;
                continue;
            }
            0x505174 => {
                esi = 0xFFFF0000;
                pc = 0x505180;
                continue;
            }
            0x505180 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                let addo = esi;
                { let v = (self.m.r32(ebx.wrapping_add(0x10C)).wrapping_add(esi)); self.m.w32(ebx.wrapping_add(0x10C), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x10C)); fl_b = addo;
                eax = self.m.r32(ecx.wrapping_add(0x45F0));
                edx = self.m.r32(esp.wrapping_add(0x10));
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
                self.m.w32(esp.wrapping_add(0x14), (edx));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x18);
                self.m.w32(esp.wrapping_add(0x1C), (edi));
                self.m.w32(esp.wrapping_add(0x20), (ecx));
                self.m.w32(esp.wrapping_add(0x24), (ecx));
                self.m.w32(esp.wrapping_add(0x28), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5051CC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x5051CC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5050B0, 0x5051CC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esp.wrapping_add(0x1C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5051D7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5471b0(&mut r) { self.gen_bt.push(0x5051D7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5050B0, 0x5051D7);
                fl_a = self.m.r32(ebx.wrapping_add(0x10C)); fl_b = 0x10000;
                edi = self.m.r32(esp.wrapping_add(0xC));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x505180; continue; }
                pc = 0x5051E7;
                continue;
            }
            0x5051E7 => {
                fl_a = self.m.r32(ebx.wrapping_add(0xFC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x505201; continue; }
                pc = 0x5051F0;
                continue;
            }
            0x5051F0 => {
                self.m.w32(ebx.wrapping_add(0x34), (0x400000));
                self.m.w32(ebx.wrapping_add(0xFC), (1));
                pc = 0x505201;
                continue;
            }
            0x505201 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                fl_c = (((edi as i32) >> (16 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (0x10 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                fl_a = edi; fl_b = self.m.r32(eax.wrapping_add(0x5E4));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x505220; continue; }
                pc = 0x50520F;
                continue;
            }
            0x50520F => {
                fl_a = self.m.r32(ebx.wrapping_add(0x44)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5053AF; continue; }
                pc = 0x505219;
                continue;
            }
            0x505219 => {
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x505220);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_504df0(&mut r) { self.gen_bt.push(0x505220); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5050B0, 0x505220);
                pc = 0x505220;
                continue;
            }
            0x505220 => {
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50522B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50522B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5050B0, 0x50522B);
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
            0x505234 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (eax & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50523C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5003d0(&mut r) { self.gen_bt.push(0x50523C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5050B0, 0x50523C);
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x505243);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_505000(&mut r) { self.gen_bt.push(0x505243); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5050B0, 0x505243);
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50524A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_500630(&mut r) { self.gen_bt.push(0x50524A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5050B0, 0x50524A);
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(ebp.wrapping_add(0x10));
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50525E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff280(&mut r) { self.gen_bt.push(0x50525E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5050B0, 0x50525E);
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
            0x505267 => {
                fl_a = self.m.r32(ebx.wrapping_add(0xFC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5053AF; continue; }
                pc = 0x505274;
                continue;
            }
            0x505274 => {
                esi = self.m.r32(ebp.wrapping_add(0x14));
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5052BC; continue; }
                pc = 0x50527D;
                continue;
            }
            0x50527D => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x4E;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5052BC; continue; }
                pc = 0x50528C;
                continue;
            }
            0x50528C => {
                edx = self.m.r32(ebp.wrapping_add(0xC));
                ecx = 0x102;
                edi = esp.wrapping_add(0x28);
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                eax = esp.wrapping_add(0x28);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                self.m.w32(esp.wrapping_add(0x4C), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5052B7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff280(&mut r) { self.gen_bt.push(0x5052B7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5050B0, 0x5052B7);
                esi = self.m.r32(ebp.wrapping_add(0x14));
                pc = 0x5052D4;
                continue;
            }
            0x5052BC => {
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                edx = self.m.r32(ebp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                self.m.w32(esi.wrapping_add(0x14), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5052D4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff280(&mut r) { self.gen_bt.push(0x5052D4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5050B0, 0x5052D4);
                pc = 0x5052D4;
                continue;
            }
            0x5052D4 => {
                eax = self.m.r32(ebx.wrapping_add(0xD4));
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = edi;
                self.m.w32(ebx.wrapping_add(0xD4), (edi));
                if fl_a == fl_b { pc = 0x5053AF; continue; }
                pc = 0x5052EA;
                continue;
            }
            0x5052EA => {
                eax = self.m.r32(ebx);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5052F5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5052F5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5050B0, 0x5052F5);
                eax = self.m.r32(esi.wrapping_add(0x18));
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(ebx.wrapping_add(0x110), (eax));
                eax = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x1E6;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5053AF; continue; }
                pc = 0x505314;
                continue;
            }
            0x505314 => {
                fl_a = (((self.m.r8(eax.wrapping_add(0xD95C)) as u32)) & 0xFF); fl_b = ((3) & 0xFF);
                if fl_a < fl_b { pc = 0x5053AF; continue; }
                pc = 0x505321;
                continue;
            }
            0x505321 => {
                fl_a = (((self.m.r8(eax.wrapping_add(0xD95D)) as u32)) & 0xFF); fl_b = ((3) & 0xFF);
                if fl_a < fl_b { pc = 0x5053AF; continue; }
                pc = 0x50532E;
                continue;
            }
            0x50532E => {
                self.m.w32(ebx.wrapping_add(0x110), (edi));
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
            0x50533D => {
                fl_a = self.m.r32(ebx.wrapping_add(0xFC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5053AF; continue; }
                pc = 0x505346;
                continue;
            }
            0x505346 => {
                esi = self.m.r32(ebp.wrapping_add(0x14));
                fl_a = self.m.r32(esi); fl_b = 1;
                if fl_a != fl_b { pc = 0x505380; continue; }
                pc = 0x50534E;
                continue;
            }
            0x50534E => {
                edx = self.m.r32(esi.wrapping_add(0x14));
                let addo = edx;
                { let v = (self.m.r32(ebx.wrapping_add(0x104)).wrapping_add(edx)); self.m.w32(ebx.wrapping_add(0x104), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x104)); fl_b = addo;
                eax = self.m.r32(ebx.wrapping_add(0x104));
                fl_a = eax; fl_b = self.m.r32(ebx.wrapping_add(0x108));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5053AF; continue; }
                pc = 0x505365;
                continue;
            }
            0x505365 => {
                eax = self.m.r32(ebx);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50536E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50536E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5050B0, 0x50536E);
                eax = self.m.r32(esi.wrapping_add(0x18));
                self.m.w32(ebx.wrapping_add(0x110), (eax));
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
            0x505380 => {
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x505389);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x505389); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5050B0, 0x505389);
                ecx = self.m.r32(esi.wrapping_add(0x18));
                self.m.w32(ebx.wrapping_add(0x110), (ecx));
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
            0x50539B => {
                edx = self.m.r32(ebp.wrapping_add(0x14));
                eax = self.m.r32(ebp.wrapping_add(0x10));
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5053AF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff280(&mut r) { self.gen_bt.push(0x5053AF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5050B0, 0x5053AF);
                pc = 0x5053AF;
                continue;
            }
            0x5053AF => {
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

    /// WA 0x505420 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_505420(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x505420, 0);
        let mut pc = 0x505420u32;
        loop {
            match pc {
            0x505420 => {
                eax = self.m.r32(ecx.wrapping_add(0x110));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x505430 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_505430(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x505430, 0);
        let mut pc = 0x505430u32;
        loop {
            match pc {
            0x505430 => {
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

    /// WA 0x505440 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_505440(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x505440, 0);
        let mut pc = 0x505440u32;
        loop {
            match pc {
            0x505440 => {
                eax = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B728; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x14));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = 1;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50546F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fed50(&mut r) { self.gen_bt.push(0x50546F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x505440, 0x50546F);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(esi, (0x664388));
                self.m.w32(esi.wrapping_add(0x20), (0x1C));
                ecx = self.m.r32(eax.wrapping_add(0x77C0));
                self.m.w32(esi.wrapping_add(0xFC), (ecx));
                edx = self.m.r32(eax.wrapping_add(0x77C4));
                self.m.w32(esi.wrapping_add(0x100), (edx));
                self.m.w32(esi.wrapping_add(0x104), (ebx));
                self.m.w32(esi.wrapping_add(0x108), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5054AE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5056f0(&mut r) { self.gen_bt.push(0x5054AE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x505440, 0x5054AE);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5054B6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x5054B6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x505440, 0x5054B6);
                edi = self.m.r32(esi.wrapping_add(0x24));
                { let v = 0x30; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x48), (ebp));
                self.m.w32(esi.wrapping_add(0x3C), (ebp));
                self.m.w32(esi.wrapping_add(0x1C), (ebp));
                self.m.w32(esi.wrapping_add(0x18), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5054CC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5054CC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x505440, 0x5054CC);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax, (ecx));
                self.m.w32(eax.wrapping_add(4), (ecx));
                self.m.w32(eax.wrapping_add(8), (ecx));
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                ecx = self.m.r32(edi.wrapping_add(4));
                self.m.w32(eax, (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(eax.wrapping_add(4), (ebp));
                self.m.w32(eax.wrapping_add(8), (ebx));
                self.m.w32(eax.wrapping_add(0xC), (esi));
                self.m.w32(edi.wrapping_add(4), (eax));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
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

    /// WA 0x505510 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_505510(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x505510, 0);
        let mut pc = 0x505510u32;
        loop {
            match pc {
            0x505510 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                self.m.w32(esi, (0x664388));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50551E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fef30(&mut r) { self.gen_bt.push(0x50551E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x505510, 0x50551E);
                fl_a = (((self.m.r8(esp.wrapping_add(8)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x50552E; continue; }
                pc = 0x505525;
                continue;
            }
            0x505525 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50552B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x50552B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x505510, 0x50552B);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x50552E;
                continue;
            }
            0x50552E => {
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

    /// WA 0x505540 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_505540(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x505540, 0);
        let mut pc = 0x505540u32;
        loop {
            match pc {
            0x505540 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                eax = self.m.r32(ecx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x7328));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(eax.wrapping_add(0x37C));
                ebp = self.m.r32(esi.wrapping_add(0x18));
                ebx = self.m.r32(esi.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(eax.wrapping_add(0x732C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x505571);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f66e0(&mut r) { self.gen_bt.push(0x505571); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x505540, 0x505571);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = ebx; fl_b = 1;
                ebx = ebx.wrapping_sub(1);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                edx = 1;
                fl_a = ebp; fl_b = 1;
                ebp = ebp.wrapping_sub(1);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x505587);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f67f0(&mut r) { self.gen_bt.push(0x505587); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x505540, 0x505587);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                edx = 1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x505596);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f67f0(&mut r) { self.gen_bt.push(0x505596); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x505540, 0x505596);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                edx = 1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5055A6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f68a0(&mut r) { self.gen_bt.push(0x5055A6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x505540, 0x5055A6);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                edx = 1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5055B5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f68a0(&mut r) { self.gen_bt.push(0x5055B5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x505540, 0x5055B5);
                eax = ebx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                edx = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5055C8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f68a0(&mut r) { self.gen_bt.push(0x5055C8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x505540, 0x5055C8);
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5055D6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5055D6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x505540, 0x5055D6);
                edx = self.m.r32(esi);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx.wrapping_sub(1);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x14));
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5055EA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5055EA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x505540, 0x5055EA);
                edx = self.m.r32(esi);
                eax = ebp.wrapping_sub(1);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x18), (eax));
                eax = self.m.r32(edx.wrapping_add(0x14));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5055FE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5055FE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x505540, 0x5055FE);
                edx = self.m.r32(esi);
                eax = self.m.r32(esp.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x18));
                edx = self.m.r32(edx.wrapping_add(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x505612);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x505612); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x505540, 0x505612);
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x505621);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x505621); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x505540, 0x505621);
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50562F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50562F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x505540, 0x50562F);
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50563D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50563D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x505540, 0x50563D);
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50564A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50564A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x505540, 0x50564A);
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

    /// WA 0x505660 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_505660(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x505660, 0);
        let mut pc = 0x505660u32;
        loop {
            match pc {
            0x505660 => {
                eax = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B728; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x14));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x505686);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff080(&mut r) { self.gen_bt.push(0x505686); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x505660, 0x505686);
                self.m.w32(esp.wrapping_add(0xC), (0));
                self.m.w32(esi, (0x664388));
                ecx = self.m.r32(edi.wrapping_add(0xC));
                eax = self.m.r32(edi);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                ecx = ecx & 0xFFFFFFFC;
                fl_a = ecx; fl_b = 0;
                self.m.w32(edi.wrapping_add(0xC), (ecx));
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                ecx = self.m.r32(eax);
                self.m.w32(esi.wrapping_add(0xFC), (ecx));
                edx = self.m.r32(eax.wrapping_add(4));
                self.m.w32(esi.wrapping_add(0x100), (edx));
                ecx = self.m.r32(eax.wrapping_add(8));
                self.m.w32(esi.wrapping_add(0x104), (ecx));
                edx = self.m.r32(eax.wrapping_add(0xC));
                self.m.w32(esi.wrapping_add(0x108), (edx));
                let addo = 0x10;
                { let v = (self.m.r32(edi.wrapping_add(0xC)).wrapping_add(0x10)); self.m.w32(edi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(edi.wrapping_add(0xC)); fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5056D0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5056f0(&mut r) { self.gen_bt.push(0x5056D0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x505660, 0x5056D0);
                ecx = self.m.r32(esp.wrapping_add(4));
                eax = esi;
                esi = self.m.r32(esp);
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

    /// WA 0x5056f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5056f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5056F0, 0);
        let mut pc = 0x5056F0u32;
        loop {
            match pc {
            0x5056F0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x2C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x1748), (edi));
                self.m.w32(esi.wrapping_add(0x174C), (edi));
                self.m.w32(esi.wrapping_add(0x1744), (0x87654321));
                self.m.w32(esi.wrapping_add(0x1750), (edi));
                self.m.w32(esi.wrapping_add(0x1754), (edi));
                self.m.w32(esi.wrapping_add(0x1758), (edi));
                fl_a = self.m.r32(eax.wrapping_add(0x7EF8)); fl_b = edi;
                if fl_a == fl_b { pc = 0x505799; continue; }
                pc = 0x505727;
                continue;
            }
            0x505727 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(eax.wrapping_add(0x34));
                fl_a = ebx; fl_b = edi;
                if fl_a != fl_b { pc = 0x505732; continue; }
                pc = 0x50572F;
                continue;
            }
            0x50572F => {
                ebx = self.m.r32(eax.wrapping_add(0x30));
                pc = 0x505732;
                continue;
            }
            0x505732 => {
                eax = self.m.r32(ebx.wrapping_add(0x18));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = edi;
                self.m.w32(esp.wrapping_add(0xC), (eax));
                self.m.w32(esi.wrapping_add(0x1740), (edi));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x505797; continue; }
                pc = 0x505746;
                continue;
            }
            0x505746 => {
                fl_a = self.m.r32(esi.wrapping_add(0x1740)); fl_b = 0x14;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x505797; continue; }
                pc = 0x50574F;
                continue;
            }
            0x50574F => {
                eax = self.m.r32(ebx);
                edx = self.m.r32(eax.wrapping_add(0x10));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50575A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50575A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5056F0, 0x50575A);
                edi = self.m.r32(esi.wrapping_add(0x1740));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x50577E; continue; }
                pc = 0x505766;
                continue;
            }
            0x505766 => {
                edx = esi.wrapping_add(0x16F0);
                pc = 0x505770;
                continue;
            }
            0x505770 => {
                fl_a = self.m.r32(edx); fl_b = eax;
                if fl_a == fl_b { pc = 0x50578C; continue; }
                pc = 0x505774;
                continue;
            }
            0x505774 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = ecx; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x505770; continue; }
                pc = 0x50577E;
                continue;
            }
            0x50577E => {
                self.m.w32(esi.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0x16F0), (eax));
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0x1740)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0x1740), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x1740)); fl_b = addo;
                pc = 0x50578C;
                continue;
            }
            0x50578C => {
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebp; fl_b = self.m.r32(esp.wrapping_add(0xC));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x505746; continue; }
                pc = 0x505797;
                continue;
            }
            0x505797 => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x505799;
                continue;
            }
            0x505799 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x7EF8)); fl_b = edi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == fl_b { pc = 0x5057BC; continue; }
                pc = 0x5057A5;
                continue;
            }
            0x5057A5 => {
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5057AC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_505c70(&mut r) { self.gen_bt.push(0x5057AC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5056F0, 0x5057AC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5057B1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_505540(&mut r) { self.gen_bt.push(0x5057B1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5056F0, 0x5057B1);
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(ecx.wrapping_add(0x54C), (esi));
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5057BC => {
                edx = eax;
                self.m.w32(edx.wrapping_add(0x54C), (esi));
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

    /// WA 0x5057d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5057d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5057D0, 0);
        let mut pc = 0x5057D0u32;
        loop {
            match pc {
            0x5057D0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5057DE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff1c0(&mut r) { self.gen_bt.push(0x5057DE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5057D0, 0x5057DE);
                eax = self.m.r32(esi);
                ecx = self.m.r32(esi.wrapping_add(0xC));
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)), (0x1C) as u8);
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0xC));
                let addo = 0xFC;
                edi = edi.wrapping_add(0xFC);
                fl_a = edi; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x10;
                self.m.w32(esi.wrapping_add(8), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x505802);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x505802); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5057D0, 0x505802);
                eax = edi.wrapping_sub(0xF);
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

    /// WA 0x505810 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_505810(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x505810, 0);
        let mut pc = 0x505810u32;
        loop {
            match pc {
            0x505810 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x5E0));
                edx = self.m.r32(esi.wrapping_add(0x84));
                ecx = self.m.r32(ecx.wrapping_add(0x524));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x88));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50583B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5422a0(&mut r) { self.gen_bt.push(0x50583B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x505810, 0x50583B);
                edi = 0xFFFFFFFE;
                pc = 0x505840;
                continue;
            }
            0x505840 => {
                eax = self.m.r32(esi.wrapping_add(0xFC));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ebx = self.m.r32(edx.wrapping_add(0x5E0));
                ebp = eax;
                eax = edi.wrapping_add(edi.wrapping_mul(4));
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                fl_a = ebx; fl_b = eax;
                ebx = ebx.wrapping_sub(eax);
                eax = 0x7AE;
                { let p = (eax as i32 as i64) * (self.m.r32(edx.wrapping_add(0x8154)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ecx = edi;
                ecx = ecx.wrapping_mul(0x140000);
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esi.wrapping_add(0x174C));
                eax = eax.wrapping_add(self.m.r32(esi.wrapping_add(0x174C)));
                fl_a = eax; fl_b = addo;
                fl_c = (((ebp as i32) >> (1 - 1)) as u32) & 1;
                ebp = (((ebp as i32) >> (1 & 31)) as u32);
                fl_a = ebp; fl_b = 0;
                fl_a = ebx; fl_b = 4;
                ebx = ebx.wrapping_sub(4);
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(esi.wrapping_add(0x2C));
                fl_c = ((ebp as u64) >> (32 - 16)) as u32 & 1;
                ebp = ebp.wrapping_shl(0x10 & 31);
                fl_a = ebp; fl_b = 0;
                fl_c = ((ebx as u64) >> (32 - 16)) as u32 & 1;
                ebx = ebx.wrapping_shl(0x10 & 31);
                fl_a = ebx; fl_b = 0;
                fl_a = ecx; fl_b = 0xA0000;
                ecx = ecx.wrapping_sub(0xA0000);
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x5058CC; continue; }
                pc = 0x505895;
                continue;
            }
            0x505895 => {
                fl_a = self.m.r32(edx.wrapping_add(0x764C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5058A6; continue; }
                pc = 0x50589E;
                continue;
            }
            0x50589E => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x505938; continue; }
                pc = 0x5058A6;
                continue;
            }
            0x5058A6 => {
                edx = edi;
                edx = edx.wrapping_mul(0x3333);
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                edx = edx & 0xFFFF;
                fl_a = edx; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1026C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi.wrapping_add(0x20000);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x2C));
                pc = 0x50592B;
                continue;
            }
            0x5058CC => {
                edx = self.m.r32(edx.wrapping_add(0x764C));
                fl_a = edx; fl_b = 2;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x505902; continue; }
                pc = 0x5058D7;
                continue;
            }
            0x5058D7 => {
                fl_a = edi; fl_b = 3;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x505902; continue; }
                pc = 0x5058DC;
                continue;
            }
            0x5058DC => {
                edx = edi;
                edx = edx.wrapping_mul(0x3333);
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                edx = edx & 0xFFFF;
                fl_a = edx; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1026C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi.wrapping_add(0x1A0000);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x2C));
                pc = 0x50592B;
                continue;
            }
            0x505902 => {
                fl_a = edx; fl_b = 5;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x505938; continue; }
                pc = 0x505907;
                continue;
            }
            0x505907 => {
                fl_a = edi; fl_b = 3;
                if fl_a != fl_b { pc = 0x505938; continue; }
                pc = 0x50590C;
                continue;
            }
            0x50590C => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(eax.wrapping_add(0x77C4));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1026D; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = edx; fl_b = 0x7C;
                edx = edx.wrapping_sub(0x7C);
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1A0013; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x50592B;
                continue;
            }
            0x50592B => {
                edx = ecx;
                ecx = self.m.r32(eax.wrapping_add(0x524));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x505938);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5420e0(&mut r) { self.gen_bt.push(0x505938); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x505810, 0x505938);
                pc = 0x505938;
                continue;
            }
            0x505938 => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = 3;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x505840; continue; }
                pc = 0x505944;
                continue;
            }
            0x505944 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(eax.wrapping_add(0x764C));
                fl_a = edx; fl_b = 3;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5059B9; continue; }
                pc = 0x505952;
                continue;
            }
            0x505952 => {
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xF390)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5059B9; continue; }
                pc = 0x50595E;
                continue;
            }
            0x50595E => {
                eax = self.m.r32(ecx.wrapping_add(0xF394));
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x30));
                edi = eax;
                fl_a = 0; fl_b = edi;
                edi = 0u32.wrapping_sub(edi);
                edi = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                edi = edi & 0xFFA00000;
                fl_a = edi; fl_b = 0;
                let addo = 0x640000;
                edi = edi.wrapping_add(0x640000);
                fl_a = edi; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ecx.wrapping_add(0x524));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50598F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541d60(&mut r) { self.gen_bt.push(0x50598F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x505810, 0x50598F);
                eax = self.m.r32(esi.wrapping_add(0x16F0));
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xFF000000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7FFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x80000000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x80000000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1AFC18; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                pc = 0x505AB7;
                continue;
            }
            0x5059B9 => {
                fl_a = edx; fl_b = 2;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x505A7A; continue; }
                pc = 0x5059C2;
                continue;
            }
            0x5059C2 => {
                eax = self.m.r32(eax.wrapping_add(0x77C4));
                ecx = self.m.r32(esi.wrapping_add(0x1740));
                let addo = 0xDC;
                eax = eax.wrapping_add(0xDC);
                fl_a = eax; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5059D4)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = ecx & ecx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (0));
                if (fl_a as i32) <= 0 { pc = 0x505A47; continue; }
                pc = 0x5059E2;
                continue;
            }
            0x5059E2 => {
                ebx = eax;
                edi = eax.wrapping_sub(0x100);
                fl_c = ((ebx as u64) >> (32 - 16)) as u32 & 1;
                ebx = ebx.wrapping_shl(0x10 & 31);
                fl_a = ebx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (0xFF000000));
                ebp = esi.wrapping_add(0x16F0);
                fl_c = ((edi as u64) >> (32 - 16)) as u32 & 1;
                edi = edi.wrapping_shl(0x10 & 31);
                fl_a = edi; fl_b = 0;
                pc = 0x5059FE;
                continue;
            }
            0x5059FE => {
                edx = self.m.r32(ebp);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x77A0));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax.wrapping_add(0x779C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax.wrapping_add(0x524));
                { let v = 0x1B0000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x505A2B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541f40(&mut r) { self.gen_bt.push(0x505A2B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x505810, 0x505A2B);
                eax = self.m.r32(esp.wrapping_add(0x14));
                let addo = ebx;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_add(ebx)); self.m.w32(esp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = addo;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 4;
                ebp = ebp.wrapping_add(4);
                fl_a = ebp; fl_b = addo;
                let addo = ebx;
                edi = edi.wrapping_add(ebx);
                fl_a = edi; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x1740));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5059FE; continue; }
                pc = 0x505A47;
                continue;
            }
            0x505A47 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(esi.wrapping_add(0x16F0));
                ecx = self.m.r32(eax.wrapping_add(0x77A0));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax.wrapping_add(0x77A4));
                { let v = 0xFF000000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax.wrapping_add(0x779C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax.wrapping_add(0x524));
                { let v = 0x1B0001; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x505ABD;
                continue;
            }
            0x505A7A => {
                edx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xF39C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x505A8A; continue; }
                pc = 0x505A86;
                continue;
            }
            0x505A86 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x505A90;
                continue;
            }
            0x505A8A => {
                eax = self.m.r32(eax.wrapping_add(0x7328));
                pc = 0x505A90;
                continue;
            }
            0x505A90 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x77A0));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ecx.wrapping_add(0x77A8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ecx.wrapping_add(0x77A4));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ecx.wrapping_add(0x779C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1B0000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x505AB7;
                continue;
            }
            0x505AB7 => {
                ecx = self.m.r32(ecx.wrapping_add(0x524));
                pc = 0x505ABD;
                continue;
            }
            0x505ABD => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x505AC2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541f40(&mut r) { self.gen_bt.push(0x505AC2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x505810, 0x505AC2);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x764C)); fl_b = 2;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x505B08; continue; }
                pc = 0x505ACE;
                continue;
            }
            0x505ACE => {
                edx = self.m.r32(eax.wrapping_add(0x7338));
                ecx = self.m.r32(eax.wrapping_add(0x5E0));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx;
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax.wrapping_add(0x77A0));
                let addo = 0xFFFFFFD4;
                ecx = ecx.wrapping_add(0xFFFFFFD4);
                fl_a = ecx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax.wrapping_add(0x779C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax.wrapping_add(0x524));
                { let v = 0x1A0004; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x505B08);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541f40(&mut r) { self.gen_bt.push(0x505B08); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x505810, 0x505B08);
                pc = 0x505B08;
                continue;
            }
            0x505B08 => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(edx.wrapping_add(0x764C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x505B3F; continue; }
                pc = 0x505B14;
                continue;
            }
            0x505B14 => {
                esi = edx;
                eax = self.m.r32(esi.wrapping_add(0x7338));
                edx = self.m.r32(esi.wrapping_add(0x5E0));
                ecx = self.m.r32(esi.wrapping_add(0x77A0));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x779C));
                { let v = 0x7FFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = edx; fl_b = 4;
                edx = edx.wrapping_sub(4);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x505BA6;
                continue;
            }
            0x505B3F => {
                eax = edx;
                edx = self.m.r32(eax.wrapping_add(0x7338));
                ecx = self.m.r32(eax.wrapping_add(0x5E0));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x28);
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax.wrapping_add(0x77A0));
                let addo = 0xFFFFFFFC;
                ecx = ecx.wrapping_add(0xFFFFFFFC);
                fl_a = ecx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax.wrapping_add(0x779C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax.wrapping_add(0x524));
                { let v = 0x20001; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x505B7C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541f40(&mut r) { self.gen_bt.push(0x505B7C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x505810, 0x505B7C);
                esi = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(esi.wrapping_add(0x7338));
                ecx = self.m.r32(esi.wrapping_add(0x5E0));
                eax = self.m.r32(esi.wrapping_add(0x77A0));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0x779C));
                { let v = 0x7FFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x28;
                ecx = ecx.wrapping_add(0x28);
                fl_a = ecx; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x505BA6;
                continue;
            }
            0x505BA6 => {
                ecx = self.m.r32(esi.wrapping_add(0x524));
                { let v = 0x170000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x505BB8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541f40(&mut r) { self.gen_bt.push(0x505BB8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x505810, 0x505BB8);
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

    /// WA 0x505bc0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_505bc0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x505BC0, 0);
        let mut pc = 0x505BC0u32;
        loop {
            match pc {
            0x505BC0 => {
                fl_a = esp; fl_b = 0x14;
                esp = esp.wrapping_sub(0x14);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(esi.wrapping_add(0x1744));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esi.wrapping_add(0xFC));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(eax.wrapping_add(0x5E4));
                eax = ecx;
                ecx = ecx.wrapping_mul(0x19660D);
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                let addo = 0x200;
                ebx = ebx.wrapping_add(0x200);
                fl_a = ebx; fl_b = addo;
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ebx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x505BEE)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                eax = ecx.wrapping_add(0x3C6EF35F);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x1744), (eax));
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                fl_c = (eax >> (16 - 1)) & 1;
                eax = (eax >> (0x10 & 31));
                fl_a = eax; fl_b = 0;
                ecx = 3;
                fl_c = ((edi as u64) >> (32 - 16)) as u32 & 1;
                edi = edi.wrapping_shl(0x10 & 31);
                fl_a = edi; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x10), (edi));
                fl_a = edx; fl_b = 0x100;
                edx = edx.wrapping_sub(0x100);
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = 0;
                fl_a = 0; fl_b = 0;
                { let n = ((edx as u64) << 32) | eax as u64; let d = ecx as u64; if d == 0 { return Err(Gap::Insn(0x505C25)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                edx = ecx.wrapping_add(0x18);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x505C38);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x505C38); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x505BC0, 0x505C38);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esp.wrapping_add(0x10);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x505C43);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5471b0(&mut r) { self.gen_bt.push(0x505C43); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x505BC0, 0x505C43);
                edx = self.m.r32(esi.wrapping_add(0x1744));
                edx = edx.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                edx = edx.wrapping_add(0x3C6EF35F);
                fl_a = edx; fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0x1744), (edx));
                ebx = self.m.r32(esp);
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

    /// WA 0x505c70 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_505c70(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x505C70, 0);
        let mut pc = 0x505C70u32;
        loop {
            match pc {
            0x505C70 => {
                eax = self.m.r32(ecx.wrapping_add(0x2C));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ecx.wrapping_add(0x16EC), (0xC8));
                fl_a = self.m.r32(eax.wrapping_add(0x777C)); fl_b = ebp;
                if fl_a == fl_b { pc = 0x505C93; continue; }
                pc = 0x505C89;
                continue;
            }
            0x505C89 => {
                self.m.w32(ecx.wrapping_add(0x16EC), (0x42));
                pc = 0x505C93;
                continue;
            }
            0x505C93 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0x16EC)); fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x505DA0; continue; }
                pc = 0x505CA1;
                continue;
            }
            0x505CA1 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx.wrapping_add(0x110);
                pc = 0x505CB0;
                continue;
            }
            0x505CB0 => {
                eax = self.m.r32(ecx.wrapping_add(0x2C));
                edi = self.m.r32(eax.wrapping_add(0x779C));
                eax = self.m.r32(eax.wrapping_add(0x77A0));
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_mul(ebx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = self.m.r32(ecx.wrapping_add(0x16EC)) as i32 as i64; if d == 0 { return Err(Gap::Insn(0x505CC8)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_c = (((edi as i32) >> (16 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (0x10 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                let addo = 0x1C;
                esi = esi.wrapping_add(0x1C);
                fl_a = esi; fl_b = addo;
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_sub(0x20), (eax));
                eax = self.m.r32(ecx.wrapping_add(0x1744));
                edx = self.m.r32(ecx.wrapping_add(0x2C));
                edi = self.m.r32(edx.wrapping_add(0x5E0));
                eax = eax & 0xFFF;
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                let addo = 0x100;
                edi = edi.wrapping_add(0x100);
                fl_a = edi; fl_b = addo;
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = edi as i32 as i64; if d == 0 { return Err(Gap::Insn(0x505CF7)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = edx; fl_b = 0x100;
                edx = edx.wrapping_sub(0x100);
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                self.m.w32(esi.wrapping_sub(0x1C), (edx));
                eax = self.m.r32(ecx.wrapping_add(0x1744));
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x1744), (eax));
                eax = 0x55555556;
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = eax.wrapping_add(eax.wrapping_mul(2));
                eax = edx;
                edx = ebx;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                eax = 0x55555556;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_sub(0x10), (eax));
                self.m.w32(esi.wrapping_sub(0x18), (ebp));
                self.m.w32(esi.wrapping_sub(0x14), (ebp));
                self.m.w32(esi.wrapping_sub(0xC), (ebp));
                edx = self.m.r32(ecx.wrapping_add(0x1744));
                edx = edx & 0xFFFF;
                fl_a = edx; fl_b = 0;
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (6 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (6 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                edx = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x106);
                self.m.w32(esi.wrapping_sub(8), (edx));
                eax = self.m.r32(ecx.wrapping_add(0x1744));
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x1744), (eax));
                fl_a = ebx; fl_b = self.m.r32(ecx.wrapping_add(0x16EC));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x505CB0; continue; }
                pc = 0x505D9E;
                continue;
            }
            0x505D9E => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x505DA0;
                continue;
            }
            0x505DA0 => {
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

    /// WA 0x505db0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_505db0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x505DB0, 0);
        let mut pc = 0x505DB0u32;
        loop {
            match pc {
            0x505DB0 => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                ecx = ecx.wrapping_mul(0xA0000);
                fl_a = ecx & ecx; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x18));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x505E73; continue; }
                pc = 0x505DCD;
                continue;
            }
            0x505DCD => {
                edx = self.m.r32(esp.wrapping_add(0x1C));
                eax = ebp.wrapping_mul(8);
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                ebx = self.m.r32(edx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x10C));
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x28));
                ebx = ebx.wrapping_sub(self.m.r32(esp.wrapping_add(0x28)));
                edi = edx.wrapping_add(eax.wrapping_mul(4));
                eax = self.m.r32(edi.wrapping_add(0x110));
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x2C));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x2C)));
                self.m.w32(esp.wrapping_add(0x10), (ebx));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                esi = eax;
                esi = esi ^ edx;
                fl_a = esi; fl_b = 0;
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                eax = ebx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = eax;
                esi = esi.wrapping_add(eax);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = ecx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x505E73; continue; }
                pc = 0x505E0E;
                continue;
            }
            0x505E0E => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x505E73; continue; }
                pc = 0x505E12;
                continue;
            }
            0x505E12 => {
                if (fl_a as i32) >= 0 { pc = 0x505E16; continue; }
                pc = 0x505E14;
                continue;
            }
            0x505E14 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x505E16;
                continue;
            }
            0x505E16 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = ecx; fl_b = esi;
                ecx = ecx.wrapping_sub(esi);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x505E1F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x505E1F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x505DB0, 0x505E1F);
                ebx = self.m.r32(esp.wrapping_add(0x1C));
                ecx = eax;
                eax = self.m.r32(esp.wrapping_add(0x24));
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                esi = eax;
                esi = (esi >> 16) | (edx.wrapping_shl(16));
                fl_a = esi; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(edx.wrapping_add(0x5C4));
                eax = esp.wrapping_add(0x10);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x505E44);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x505E44); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x505DB0, 0x505E44);
                eax = self.m.r32(esp.wrapping_add(0x10));
                eax = eax.wrapping_mul(esi);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = eax;
                { let v = (self.m.r32(edi.wrapping_add(0x114)).wrapping_add(eax)); self.m.w32(edi.wrapping_add(0x114), v); }
                fl_a = self.m.r32(edi.wrapping_add(0x114)); fl_b = addo;
                eax = ebp.wrapping_add(0xA);
                edx = eax.wrapping_mul(8);
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                eax = self.m.r32(esp.wrapping_add(0x14));
                eax = eax.wrapping_mul(esi);
                ecx = ebx.wrapping_add(edx.wrapping_mul(4));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = eax;
                { let v = (self.m.r32(ecx).wrapping_add(eax)); self.m.w32(ecx, v); }
                fl_a = self.m.r32(ecx); fl_b = addo;
                pc = 0x505E73;
                continue;
            }
            0x505E73 => {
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
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x505e80 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_505e80(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x505E80, 0);
        let mut pc = 0x505E80u32;
        loop {
            match pc {
            0x505E80 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0xC));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x1C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = esp.wrapping_add(0x28);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax.wrapping_add(0x8CCC);
                eax = self.m.r32(ecx.wrapping_add(0xF3A8));
                ecx = self.m.r32(esp.wrapping_add(0x28));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x505EB3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542d50(&mut r) { self.gen_bt.push(0x505EB3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x505E80, 0x505EB3);
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebx.wrapping_add(0x16EC)); fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x505EDA; continue; }
                pc = 0x505EBD;
                continue;
            }
            0x505EBD => {
                edi = self.m.r32(esp.wrapping_add(0x24));
                pc = 0x505EC1;
                continue;
            }
            0x505EC1 => {
                edx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x505ECF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_505db0(&mut r) { self.gen_bt.push(0x505ECF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x505E80, 0x505ECF);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = self.m.r32(ebx.wrapping_add(0x16EC));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x505EC1; continue; }
                pc = 0x505EDA;
                continue;
            }
            0x505EDA => {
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
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x505ef0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_505ef0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x505EF0, 0);
        let mut pc = 0x505EF0u32;
        loop {
            match pc {
            0x505EF0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x16EC)); fl_b = ebx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x506012; continue; }
                pc = 0x505F00;
                continue;
            }
            0x505F00 => {
                ecx = esi.wrapping_add(0x114);
                pc = 0x505F06;
                continue;
            }
            0x505F06 => {
                edi = self.m.r32(ecx);
                eax = edi;
                { let p = (eax as i32 as i64) * (self.m.r32(ecx.wrapping_add(8)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = eax;
                { let v = (self.m.r32(ecx.wrapping_sub(8)).wrapping_add(eax)); self.m.w32(ecx.wrapping_sub(8), v); }
                fl_a = self.m.r32(ecx.wrapping_sub(8)); fl_b = addo;
                eax = self.m.r32(ecx.wrapping_add(4));
                let addo = eax;
                { let v = (self.m.r32(ecx.wrapping_sub(4)).wrapping_add(eax)); self.m.w32(ecx.wrapping_sub(4), v); }
                fl_a = self.m.r32(ecx.wrapping_sub(4)); fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(esi.wrapping_add(0x104));
                edx = edx.wrapping_add(edx.wrapping_mul(4));
                edx = edi.wrapping_add(edx.wrapping_mul(2));
                self.m.w32(ecx, (edx));
                edx = self.m.r32(ecx.wrapping_add(0x10));
                edx = edx.wrapping_mul(0x32);
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                self.m.w32(ecx.wrapping_add(4), (edx));
                eax = self.m.r32(esi.wrapping_add(0x1744));
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x8000;
                eax = eax.wrapping_sub(0x8000);
                let addo = eax;
                { let v = (self.m.r32(ecx).wrapping_add(eax)); self.m.w32(ecx, v); }
                fl_a = self.m.r32(ecx); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x1744));
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x1744), (eax));
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x8000;
                eax = eax.wrapping_sub(0x8000);
                let addo = eax;
                { let v = (self.m.r32(ecx.wrapping_add(4)).wrapping_add(eax)); self.m.w32(ecx.wrapping_add(4), v); }
                fl_a = self.m.r32(ecx.wrapping_add(4)); fl_b = addo;
                edx = self.m.r32(esi.wrapping_add(0x1744));
                edx = edx.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                edx = edx.wrapping_add(0x3C6EF35F);
                fl_a = edx; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x1744), (edx));
                eax = self.m.r32(ecx);
                edx = 0xCCCC;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                self.m.w32(ecx, (eax));
                eax = self.m.r32(ecx.wrapping_add(4));
                edx = 0xCCCC;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                self.m.w32(ecx.wrapping_add(4), (eax));
                eax = (((self.m.r16(ecx.wrapping_sub(2)) as u32) as u16 as i16 as i32) as u32);
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = eax; fl_b = self.m.r32(edx.wrapping_add(0x5E0));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x505FC0; continue; }
                pc = 0x505FB9;
                continue;
            }
            0x505FB9 => {
                self.m.w32(ecx.wrapping_sub(4), (0xFF000000));
                pc = 0x505FC0;
                continue;
            }
            0x505FC0 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_sub(8));
                edi = self.m.r32(eax.wrapping_add(0x779C));
                fl_a = edx; fl_b = edi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x505FDD; continue; }
                pc = 0x505FD0;
                continue;
            }
            0x505FD0 => {
                eax = self.m.r32(eax.wrapping_add(0x77A0));
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_sub(8), (eax));
                pc = 0x505FDD;
                continue;
            }
            0x505FDD => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_sub(8));
                edi = self.m.r32(eax.wrapping_add(0x77A0));
                fl_a = edx; fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x505FFA; continue; }
                pc = 0x505FED;
                continue;
            }
            0x505FED => {
                eax = self.m.r32(eax.wrapping_add(0x779C));
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_sub(8), (eax));
                pc = 0x505FFA;
                continue;
            }
            0x505FFA => {
                edx = self.m.r32(ecx.wrapping_add(0x10));
                let addo = edx;
                { let v = (self.m.r32(ecx.wrapping_add(0xC)).wrapping_add(edx)); self.m.w32(ecx.wrapping_add(0xC), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0xC)); fl_b = addo;
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                let addo = 0x1C;
                ecx = ecx.wrapping_add(0x1C);
                fl_a = ecx; fl_b = addo;
                fl_a = ebx; fl_b = self.m.r32(esi.wrapping_add(0x16EC));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x505F06; continue; }
                pc = 0x506012;
                continue;
            }
            0x506012 => {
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

    /// WA 0x506020 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_506020(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x506020, 0);
        let mut pc = 0x506020u32;
        loop {
            match pc {
            0x506020 => {
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                fl_a = self.m.r32(edi.wrapping_add(0x16EC)); fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x14), (0));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x506113; continue; }
                pc = 0x50603B;
                continue;
            }
            0x50603B => {
                self.m.w32(esp.wrapping_add(0xC), (0x19FFFF));
                esi = edi.wrapping_add(0x114);
                pc = 0x506050;
                continue;
            }
            0x506050 => {
                eax = self.m.r32(esi);
                { let p = (eax as i32 as i64) * (self.m.r32(esi.wrapping_add(8)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                ebp = self.m.r32(ecx.wrapping_add(0x8154));
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ebp as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                ebx = eax;
                eax = self.m.r32(esi.wrapping_add(4));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ebp as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esi.wrapping_sub(8));
                ebx = ebx.wrapping_add(self.m.r32(esi.wrapping_sub(8)));
                fl_a = ebx; fl_b = addo;
                ebp = eax;
                eax = self.m.r32(esi.wrapping_add(0x10));
                let addo = self.m.r32(esi.wrapping_sub(4));
                ebp = ebp.wrapping_add(self.m.r32(esi.wrapping_sub(4)));
                fl_a = ebp; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (self.m.r32(ecx.wrapping_add(0x8154)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (edx));
                edx = eax;
                eax = self.m.r32(esp.wrapping_add(0x10));
                eax = self.m.r32(ecx.wrapping_add(0x24));
                let addo = self.m.r32(esi.wrapping_add(0xC));
                edx = edx.wrapping_add(self.m.r32(esi.wrapping_add(0xC)));
                fl_a = edx; fl_b = addo;
                fl_a = self.m.r32(eax.wrapping_add(0xF3A8)); fl_b = 0x320000;
                eax = self.m.r32(esp.wrapping_add(0xC));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5060B9; continue; }
                pc = 0x5060B4;
                continue;
            }
            0x5060B4 => {
                let addo = 0x10000;
                eax = eax.wrapping_add(0x10000);
                fl_a = eax; fl_b = addo;
                pc = 0x5060B9;
                continue;
            }
            0x5060B9 => {
                self.m.w32(esp.wrapping_add(0x10), (eax));
                eax = ecx;
                ecx = self.m.r32(ecx.wrapping_add(0x7E88));
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                ecx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax.wrapping_add(0x24));
                edx = self.m.r32(edx.wrapping_add(0xF3A8));
                ecx = ecx & 0xFFFFFDFC;
                fl_a = ecx; fl_b = 0;
                let addo = 0x26E;
                ecx = ecx.wrapping_add(0x26E);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x18));
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax.wrapping_add(0x524));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5060F4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5420e0(&mut r) { self.gen_bt.push(0x5060F4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506020, 0x5060F4);
                eax = self.m.r32(esp.wrapping_add(0x14));
                fl_a = self.m.r32(esp.wrapping_add(0xC)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0xC)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0xC), v); }
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 0x1C;
                esi = esi.wrapping_add(0x1C);
                fl_a = esi; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(edi.wrapping_add(0x16EC));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x506050; continue; }
                pc = 0x506113;
                continue;
            }
            0x506113 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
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

    /// HandleMessage (vtable slot 2; the viewer's render message 3)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_506120(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x506120, 0);
        let mut pc = 0x506120u32;
        loop {
            match pc {
            0x506120 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0xC));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                ecx = eax.wrapping_sub(2);
                fl_a = ecx; fl_b = 0x74;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a > fl_b { pc = 0x5063D3; continue; }
                pc = 0x50613B;
                continue;
            }
            0x50613B => {
                ecx = (self.m.r8(ecx.wrapping_add(0x506408)) as u32);
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x5063F0));
                continue;
            }
            0x506149 => {
                edx = self.m.r32(ebp.wrapping_add(0x14));
                eax = self.m.r32(edx);
                self.m.w32(esi.wrapping_add(0x108), (eax));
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
            0x50615D => {
                edi = self.m.r32(ebp.wrapping_add(0x14));
                eax = self.m.r32(edi);
                fl_a = eax; fl_b = 1;
                if fl_a == fl_b { pc = 0x5061AA; continue; }
                pc = 0x506167;
                continue;
            }
            0x506167 => {
                let addo = 0xFFFFFFFD;
                eax = eax.wrapping_add(0xFFFFFFFD);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 2;
                if fl_a > fl_b { pc = 0x506207; continue; }
                pc = 0x506173;
                continue;
            }
            0x506173 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x45F0));
                ecx = ecx.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                ecx = ecx.wrapping_add(0x3C6EF35F);
                fl_a = ecx; fl_b = addo;
                fl_a = (((ecx & 0xFF) & 0xF) & 0xFF); fl_b = 0;
                self.m.w32(eax.wrapping_add(0x45F0), (ecx));
                if fl_a != 0 { pc = 0x506207; continue; }
                pc = 0x506193;
                continue;
            }
            0x506193 => {
                ecx = self.m.r32(edi.wrapping_add(4));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                { let v = 0x53; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5061EC;
                continue;
            }
            0x5061AA => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x45F0));
                ecx = ecx.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                ecx = ecx.wrapping_add(0x3C6EF35F);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x45F0), (ecx));
                eax = self.m.r32(edi.wrapping_add(4));
                self.m.w32(esp.wrapping_add(0xC), (eax));
                eax = (ecx & 0xFF);
                edx = 0;
                fl_a = 0; fl_b = 0;
                ecx = 3;
                { let n = ((edx as u64) << 32) | eax as u64; let d = ecx as u64; if d == 0 { return Err(Gap::Insn(0x5061D6)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x6AD27C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5061EC;
                continue;
            }
            0x5061EC => {
                ebx = self.m.r32(edi.wrapping_add(8));
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5061F6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546e20(&mut r) { self.gen_bt.push(0x5061F6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506120, 0x5061F6);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x506207; continue; }
                pc = 0x5061FA;
                continue;
            }
            0x5061FA => {
                edx = self.m.r32(esp.wrapping_add(0xC));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x506207);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546eb0(&mut r) { self.gen_bt.push(0x506207); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506120, 0x506207);
                pc = 0x506207;
                continue;
            }
            0x506207 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x764C)); fl_b = 3;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x506225; continue; }
                pc = 0x506213;
                continue;
            }
            0x506213 => {
                ecx = self.m.r32(edi.wrapping_add(8));
                edx = self.m.r32(edi.wrapping_add(4));
                eax = self.m.r32(edi.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x506225);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_505e80(&mut r) { self.gen_bt.push(0x506225); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506120, 0x506225);
                pc = 0x506225;
                continue;
            }
            0x506225 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x20));
                eax = self.m.r32(eax.wrapping_add(0x5F0));
                ebx = (((self.m.r16(edi.wrapping_add(0xA)) as u32) as u16 as i16 as i32) as u32);
                eax = eax.wrapping_mul(self.m.r32(edi.wrapping_add(0x10)));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = (((self.m.r16(edi.wrapping_add(6)) as u32) as u16 as i16 as i32) as u32);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x506247);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x506247); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506120, 0x506247);
                ebx = self.m.r32(edi.wrapping_add(0x10));
                eax = 0x2AAAAAAB;
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ecx = edx;
                fl_c = (ecx >> (31 - 1)) & 1;
                ecx = (ecx >> (0x1F & 31));
                fl_a = ecx; fl_b = 0;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                eax = ebx;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = self.m.r32(edi.wrapping_add(4));
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = 2;
                eax = eax.wrapping_add(2);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x506278);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547310(&mut r) { self.gen_bt.push(0x506278); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506120, 0x506278);
                eax = self.m.r32(edi.wrapping_add(0x10));
                ecx = self.m.r32(edi.wrapping_add(8));
                edx = self.m.r32(edi.wrapping_add(4));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50628D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547510(&mut r) { self.gen_bt.push(0x50628D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506120, 0x50628D);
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
            0x506296 => {
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(ebp.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5062AA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff280(&mut r) { self.gen_bt.push(0x5062AA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506120, 0x5062AA);
                edi = self.m.r32(esi.wrapping_add(0x108));
                ecx = self.m.r32(esi.wrapping_add(0x104));
                eax = edi;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x147;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5062F4; continue; }
                pc = 0x5062C6;
                continue;
            }
            0x5062C6 => {
                fl_a = ecx; fl_b = edi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5062DF; continue; }
                pc = 0x5062CA;
                continue;
            }
            0x5062CA => {
                let addo = 0x147;
                ecx = ecx.wrapping_add(0x147);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x104), (ecx));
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
            0x5062DF => {
                let addo = 0xFFFFFEB9;
                ecx = ecx.wrapping_add(0xFFFFFEB9);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x104), (ecx));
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
            0x5062F4 => {
                self.m.w32(esi.wrapping_add(0x104), (edi));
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
            0x506303 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x1758), (0x10000));
                fl_a = self.m.r32(ecx.wrapping_add(0x98AC)); fl_b = edi;
                if fl_a == fl_b { pc = 0x506320; continue; }
                pc = 0x50631A;
                continue;
            }
            0x50631A => {
                self.m.w32(esi.wrapping_add(0x1758), (edi));
                pc = 0x506320;
                continue;
            }
            0x506320 => {
                edx = self.m.r32(esi.wrapping_add(0x1758));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(0x1754);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x7AE;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x506338);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546a90(&mut r) { self.gen_bt.push(0x506338); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506120, 0x506338);
                let addo = 0x7AE;
                { let v = (self.m.r32(esi.wrapping_add(0x174C)).wrapping_add(0x7AE)); self.m.w32(esi.wrapping_add(0x174C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x174C)); fl_b = addo;
                ecx = self.m.r32(esi.wrapping_add(0x1748));
                ecx = ecx & 0x80000007;
                fl_a = ecx; fl_b = 0;
                self.m.w16(esi.wrapping_add(0x174E), ((edi & 0xFFFF)) as u16);
                if (fl_a as i32) >= 0 { pc = 0x50635C; continue; }
                pc = 0x506357;
                continue;
            }
            0x506357 => {
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                ecx = ecx | 0xFFFFFFF8;
                fl_a = ecx; fl_b = 0;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = 0;
                pc = 0x50635C;
                continue;
            }
            0x50635C => {
                if (fl_a.wrapping_sub(fl_b) as u32) != 0 { pc = 0x506363; continue; }
                pc = 0x50635E;
                continue;
            }
            0x50635E => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x506363);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_505bc0(&mut r) { self.gen_bt.push(0x506363); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506120, 0x506363);
                pc = 0x506363;
                continue;
            }
            0x506363 => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(edx.wrapping_add(0x764C)); fl_b = 4;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x506374; continue; }
                pc = 0x50636F;
                continue;
            }
            0x50636F => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x506374);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_505ef0(&mut r) { self.gen_bt.push(0x506374); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506120, 0x506374);
                pc = 0x506374;
                continue;
            }
            0x506374 => {
                eax = self.m.r32(esi.wrapping_add(0x104));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = eax;
                ecx = ecx ^ edx;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                eax = 0x55555556;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                ecx = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x51E);
                let addo = ecx;
                { let v = (self.m.r32(esi.wrapping_add(0x1750)).wrapping_add(ecx)); self.m.w32(esi.wrapping_add(0x1750), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x1750)); fl_b = addo;
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0x1748)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0x1748), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x1748)); fl_b = addo;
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
            0x5063AA => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5063B1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_505810(&mut r) { self.gen_bt.push(0x5063B1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506120, 0x5063B1);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(edx.wrapping_add(0x764C)); fl_b = 4;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5063C4; continue; }
                pc = 0x5063BD;
                continue;
            }
            0x5063BD => {
                edi = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5063C4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_506020(&mut r) { self.gen_bt.push(0x5063C4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506120, 0x5063C4);
                pc = 0x5063C4;
                continue;
            }
            0x5063C4 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5063CA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_506480(&mut r) { self.gen_bt.push(0x5063CA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506120, 0x5063CA);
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
            0x5063D3 => {
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(ebp.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5063E7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff280(&mut r) { self.gen_bt.push(0x5063E7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506120, 0x5063E7);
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

    /// WA 0x506480 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_506480(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x506480, 0);
        let mut pc = 0x506480u32;
        loop {
            match pc {
            0x506480 => {
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x18));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(ebx.wrapping_add(0x2C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(0x37C));
                eax = self.m.r32(esi.wrapping_add(0x18));
                ecx = self.m.r32(esi.wrapping_add(0x14));
                self.m.w32(esp.wrapping_add(0x20), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x77AC));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_a = eax; fl_b = 0x12;
                eax = eax.wrapping_sub(0x12);
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x77B4));
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x20));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x20)));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = 6;
                eax = eax.wrapping_sub(6);
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edi = 0x10000;
                fl_a = edi; fl_b = self.m.r32(ebx.wrapping_add(0x1754));
                edi = edi.wrapping_sub(self.m.r32(ebx.wrapping_add(0x1754)));
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_c = ((edi as u64) >> (32 - 5)) as u32 & 1;
                edi = edi.wrapping_shl(5 & 31);
                fl_a = edi; fl_b = 0;
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                eax = self.m.r32(ebx.wrapping_add(0x104));
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                fl_a = eax; fl_b = 0xFFFF0000;
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                self.m.w32(esp.wrapping_add(0x1C), (edi));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5064F9; continue; }
                pc = 0x5064F2;
                continue;
            }
            0x5064F2 => {
                edi = 0xFFFF0000;
                pc = 0x506507;
                continue;
            }
            0x5064F9 => {
                fl_a = eax; fl_b = 0x10000;
                edi = 0x10000;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x506507; continue; }
                pc = 0x506505;
                continue;
            }
            0x506505 => {
                edi = eax;
                pc = 0x506507;
                continue;
            }
            0x506507 => {
                eax = ecx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                ebp = eax;
                eax = ecx.wrapping_sub(4);
                eax = eax.wrapping_mul(edi);
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                fl_c = (((ebp as i32) >> (1 - 1)) as u32) & 1;
                ebp = (((ebp as i32) >> (1 & 31)) as u32);
                fl_a = ebp; fl_b = 0;
                edi = eax;
                eax = self.m.r32(edx.wrapping_add(0x7328));
                edx = self.m.r32(esp.wrapping_add(0x24));
                self.m.w32(esp.wrapping_add(0x10), (ebp));
                fl_c = (((edi as i32) >> (1 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (1 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                let addo = ebp;
                edi = edi.wrapping_add(ebp);
                fl_a = edi; fl_b = addo;
                ebp = self.m.r32(ebx.wrapping_add(0x1750));
                let addo = ebp;
                ebp = ebp.wrapping_add(ebp);
                fl_a = ebp; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = ebp;
                ebp = ebp.wrapping_add(ebp);
                fl_a = ebp; fl_b = addo;
                let addo = 0xFFFFFFFE;
                edx = edx.wrapping_add(0xFFFFFFFE);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = ebp;
                ebp = ebp.wrapping_add(ebp);
                fl_a = ebp; fl_b = addo;
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ecx.wrapping_sub(2);
                fl_c = (((ebp as i32) >> (16 - 1)) as u32) & 1;
                ebp = (((ebp as i32) >> (0x10 & 31)) as u32);
                fl_a = ebp; fl_b = 0;
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                ebp = ebp & 7;
                fl_a = ebp; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x506558);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f66e0(&mut r) { self.gen_bt.push(0x506558); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506480, 0x506558);
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x732C));
                edx = self.m.r32(esp.wrapping_add(0x10));
                eax = self.m.r32(esp.wrapping_add(0x24));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x506573);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f68a0(&mut r) { self.gen_bt.push(0x506573); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506480, 0x506573);
                eax = self.m.r32(esp.wrapping_add(0x10));
                ecx = eax.wrapping_sub(1);
                fl_a = edi; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5065CF; continue; }
                pc = 0x50657E;
                continue;
            }
            0x50657E => {
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(edx.wrapping_add(0x13C));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xD; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50659F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6910(&mut r) { self.gen_bt.push(0x50659F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506480, 0x50659F);
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x7328));
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5065B5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5065B5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506480, 0x5065B5);
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x7328));
                eax = self.m.r32(esi);
                eax = self.m.r32(eax.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5065CB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5065CB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506480, 0x5065CB);
                eax = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x5065CF;
                continue;
            }
            0x5065CF => {
                ecx = eax.wrapping_add(2);
                fl_a = edi; fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x506628; continue; }
                pc = 0x5065D6;
                continue;
            }
            0x5065D6 => {
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(edx.wrapping_add(0x140));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = ebp ^ 7;
                fl_a = ebp; fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                { let v = 0xD; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5065FC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6910(&mut r) { self.gen_bt.push(0x5065FC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506480, 0x5065FC);
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x7328));
                eax = self.m.r32(esi);
                eax = self.m.r32(eax.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x506612);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x506612); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506480, 0x506612);
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x7328));
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xE; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x506628);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x506628); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506480, 0x506628);
                pc = 0x506628;
                continue;
            }
            0x506628 => {
                eax = self.m.r32(esp.wrapping_add(0x24));
                ecx = self.m.r32(esp.wrapping_add(0x14));
                ebx = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(ebx.wrapping_add(0x37C));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x20));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebx.wrapping_add(0x524));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x30));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x506656);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542170(&mut r) { self.gen_bt.push(0x506656); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506480, 0x506656);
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

    /// WA 0x506660 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_506660(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x506660, 0);
        let mut pc = 0x506660u32;
        loop {
            match pc {
            0x506660 => {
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
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x506690);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fed50(&mut r) { self.gen_bt.push(0x506690); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506660, 0x506690);
                self.m.w32(esp.wrapping_add(0x18), (0));
                esi = self.m.r32(esp.wrapping_add(0x28));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = 8;
                self.m.w32(ebx.wrapping_add(0x20), (ecx));
                self.m.w32(ebx, (0x6643E8));
                edi = ebx.wrapping_add(0x170);
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                edi = ebx.wrapping_add(0x144);
                ecx = 0xB;
                esi = ebp;
                let addo = 0x600;
                eax = eax.wrapping_add(0x600);
                fl_a = eax; fl_b = addo;
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                ecx = self.m.r32(eax.wrapping_add(0x3000));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5066D8; continue; }
                pc = 0x5066D3;
                continue;
            }
            0x5066D3 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x506707;
                continue;
            }
            0x5066D8 => {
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
                pc = 0x506707;
                continue;
            }
            0x506707 => {
                self.m.w32(ebx.wrapping_add(0x110), (eax));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                let addo = 0x600;
                eax = eax.wrapping_add(0x600);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50671B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541790(&mut r) { self.gen_bt.push(0x50671B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506660, 0x50671B);
                eax = self.m.r32(esp.wrapping_add(0x28));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x128), (ecx));
                self.m.w32(ebx.wrapping_add(0x108), (ecx));
                self.m.w32(ebx.wrapping_add(0x104), (1));
                edx = self.m.r32(eax.wrapping_add(0x18));
                self.m.w32(ebx.wrapping_add(0x124), (edx));
                edx = self.m.r32(eax.wrapping_add(8));
                self.m.w32(ebx.wrapping_add(0x114), (edx));
                edx = self.m.r32(eax.wrapping_add(4));
                self.m.w32(ebx.wrapping_add(0x11C), (edx));
                edx = self.m.r32(eax.wrapping_add(0xC));
                self.m.w32(ebx.wrapping_add(0x118), (edx));
                eax = self.m.r32(eax);
                self.m.w32(ebx.wrapping_add(0x120), (eax));
                eax = 0x10624DD3;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (4 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (4 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                self.m.w32(ebx.wrapping_add(0x140), (ecx));
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(ebx.wrapping_add(0x130), (ecx));
                self.m.w32(ebx.wrapping_add(0x134), (ecx));
                self.m.w32(ebx.wrapping_add(0x10C), (ecx));
                self.m.w32(ebx.wrapping_add(0x138), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x34));
                self.m.w32(ebx.wrapping_add(0x12C), (eax));
                self.m.w32(ebx.wrapping_add(0x13C), (ecx));
                eax = self.m.r32(edx.wrapping_add(0x5CC));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = 0xA;
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5067B1)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                self.m.w32(ebx.wrapping_add(0x34), (2));
                esi = ebx;
                edx = edx.wrapping_mul(0x199A);
                self.m.w32(ebx.wrapping_add(0x190), (edx));
                edx = self.m.r32(ebp.wrapping_add(8));
                edi = self.m.r32(ebp.wrapping_add(0xC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5067D4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x5067D4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506660, 0x5067D4);
                eax = self.m.r32(ebp.wrapping_add(0x14));
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                esi = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(ebx.wrapping_add(0x94), (eax));
                self.m.w32(ebx.wrapping_add(0x90), (ecx));
                eax = (self.m.r8(esi.wrapping_add(0x7E40)) as u32);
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
                edx = edx | 0x421846;
                fl_a = edx; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x34), (edx));
                eax = self.m.r32(ebp.wrapping_add(0xC));
                let addo = self.m.r32(ebp.wrapping_add(8));
                eax = eax.wrapping_add(self.m.r32(ebp.wrapping_add(8)));
                fl_a = eax; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 0xFF;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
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
                ecx = edx;
                fl_c = (ecx >> (31 - 1)) & 1;
                ecx = (ecx >> (0x1F & 31));
                fl_a = ecx; fl_b = 0;
                edx = edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0xCCCC);
                self.m.w32(ebx.wrapping_add(0x54), (edx));
                eax = 0x9999;
                edx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x6C), (eax));
                self.m.w32(ebx.wrapping_add(0x70), (eax));
                eax = self.m.r32(ebx.wrapping_add(0x11C));
                fl_a = eax; fl_b = edx;
                ecx = 1;
                self.m.w32(ebx.wrapping_add(0x74), (edx));
                self.m.w32(ebx.wrapping_add(0x4C), (0x10000));
                self.m.w32(ebx.wrapping_add(0x40), (edx));
                self.m.w32(ebx.wrapping_add(0x3C), (ecx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50687D; continue; }
                pc = 0x506872;
                continue;
            }
            0x506872 => {
                eax = self.m.r32(esi.wrapping_add(0x24));
                eax = self.m.r32(eax.wrapping_add(0xD780));
                pc = 0x50688E;
                continue;
            }
            0x50687D => {
                if fl_a != fl_b { pc = 0x506894; continue; }
                pc = 0x50687F;
                continue;
            }
            0x50687F => {
                eax = self.m.r32(esi.wrapping_add(0x24));
                eax = self.m.r32(eax.wrapping_add(0xD780));
                self.m.w32(ebx.wrapping_add(0x11C), (edx));
                pc = 0x50688E;
                continue;
            }
            0x50688E => {
                self.m.w32(ebx.wrapping_add(0x40), (ecx));
                self.m.w32(ebx.wrapping_add(0x74), (eax));
                pc = 0x506894;
                continue;
            }
            0x506894 => {
                fl_a = self.m.r32(esp.wrapping_add(0x30)); fl_b = edx;
                if fl_a == fl_b { pc = 0x506939; continue; }
                pc = 0x50689E;
                continue;
            }
            0x50689E => {
                edi = self.m.r32(ebp.wrapping_add(8));
                ebp = self.m.r32(ebp.wrapping_add(0xC));
                let addo = 0x10000;
                ebp = ebp.wrapping_add(0x10000);
                fl_a = ebp; fl_b = addo;
                ecx = ebp;
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = self.m.r32(esi.wrapping_add(0x5E0));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x506911; continue; }
                pc = 0x5068B7;
                continue;
            }
            0x5068B7 => {
                pc = 0x5068C0;
                continue;
            }
            0x5068C0 => {
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x528));
                ecx = self.m.r32(ebx.wrapping_add(0x34));
                edx = self.m.r32(ebx.wrapping_add(0xDC));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5068DD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb9d0(&mut r) { self.gen_bt.push(0x5068DD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506660, 0x5068DD);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x506911; continue; }
                pc = 0x5068E1;
                continue;
            }
            0x5068E1 => {
                fl_a = self.m.r32(ebx.wrapping_add(0xAC)); fl_b = eax;
                self.m.w32(ebx.wrapping_add(0x84), (edi));
                self.m.w32(ebx.wrapping_add(0x88), (ebp));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5068FB; continue; }
                pc = 0x5068F5;
                continue;
            }
            0x5068F5 => {
                self.m.w32(ebx.wrapping_add(0xAC), (eax));
                pc = 0x5068FB;
                continue;
            }
            0x5068FB => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                let addo = 0x10000;
                ebp = ebp.wrapping_add(0x10000);
                fl_a = ebp; fl_b = addo;
                ecx = ebp;
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0x5E0));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5068C0; continue; }
                pc = 0x506911;
                continue;
            }
            0x506911 => {
                edx = esp.wrapping_add(0x28);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x506921);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_500230(&mut r) { self.gen_bt.push(0x506921); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506660, 0x506921);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x506934; continue; }
                pc = 0x506925;
                continue;
            }
            0x506925 => {
                eax = self.m.r32(esp.wrapping_add(0x28));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50692E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_575840(&mut r) { self.gen_bt.push(0x50692E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506660, 0x50692E);
                self.m.w32(ebx.wrapping_add(0x8C), (eax));
                pc = 0x506934;
                continue;
            }
            0x506934 => {
                ecx = 1;
                pc = 0x506939;
                continue;
            }
            0x506939 => {
                edx = edx | 0xFFFFFFFF;
                fl_a = edx; fl_b = 0;
                fl_a = self.m.r32(ebx.wrapping_add(0x118)); fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x194), (edx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5069A4; continue; }
                pc = 0x50694B;
                continue;
            }
            0x50694B => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x51C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5069A4; continue; }
                pc = 0x506957;
                continue;
            }
            0x506957 => {
                esi = self.m.r32(eax.wrapping_add(0x51C));
                esi = self.m.r32(esi.wrapping_add(0x14));
                self.m.w32(ebx.wrapping_add(0x194), (esi));
                eax = self.m.r32(eax.wrapping_add(0x51C));
                let addo = ecx;
                { let v = (self.m.r32(eax.wrapping_add(0x14)).wrapping_add(ecx)); self.m.w32(eax.wrapping_add(0x14), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = addo;
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                esi = self.m.r32(eax.wrapping_add(0x51C));
                eax = self.m.r32(esi.wrapping_add(0x1C));
                let addo = 0x18;
                esi = esi.wrapping_add(0x18);
                fl_a = esi; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x506986; continue; }
                pc = 0x506982;
                continue;
            }
            0x506982 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x50698E;
                continue;
            }
            0x506986 => {
                ecx = self.m.r32(esi.wrapping_add(8));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_c = (((ecx as i32) >> (2 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (2 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                pc = 0x50698E;
                continue;
            }
            0x50698E => {
                fl_a = self.m.r32(ebx.wrapping_add(0x194)); fl_b = ecx;
                if fl_a < fl_b { pc = 0x5069A4; continue; }
                pc = 0x506996;
                continue;
            }
            0x506996 => {
                ecx = esp.wrapping_add(0x28);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x2C), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5069A4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_507c40(&mut r) { self.gen_bt.push(0x5069A4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506660, 0x5069A4);
                pc = 0x5069A4;
                continue;
            }
            0x5069A4 => {
                edi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5069AB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_506d20(&mut r) { self.gen_bt.push(0x5069AB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506660, 0x5069AB);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5069B0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_506b70(&mut r) { self.gen_bt.push(0x5069B0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506660, 0x5069B0);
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
                esp = esp.wrapping_add(0x1C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5069d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5069d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5069D0, 0);
        let mut pc = 0x5069D0u32;
        loop {
            match pc {
            0x5069D0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5069D8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_506ab0(&mut r) { self.gen_bt.push(0x5069D8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5069D0, 0x5069D8);
                fl_a = (((self.m.r8(esp.wrapping_add(8)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5069E8; continue; }
                pc = 0x5069DF;
                continue;
            }
            0x5069DF => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5069E5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x5069E5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5069D0, 0x5069E5);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x5069E8;
                continue;
            }
            0x5069E8 => {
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

    /// WA 0x5069f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5069f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5069F0, 0);
        let mut pc = 0x5069F0u32;
        loop {
            match pc {
            0x5069F0 => {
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
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x506A16);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff080(&mut r) { self.gen_bt.push(0x506A16); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5069F0, 0x506A16);
                self.m.w32(esp.wrapping_add(0xC), (0));
                self.m.w32(edi, (0x6643E8));
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0xC));
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                ecx = self.m.r32(esi);
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x1E;
                edx = edi.wrapping_add(0xFC);
                self.m.w32(esi.wrapping_add(0xC), (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x506A65; continue; }
                pc = 0x506A4D;
                continue;
            }
            0x506A4D => {
                { let v = 0x94; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x506A59);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x506A59); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5069F0, 0x506A59);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                let addo = 0x94;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(0x94)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                pc = 0x506A7B;
                continue;
            }
            0x506A65 => {
                { let v = 0x98; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x506A71);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x506A71); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5069F0, 0x506A71);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                let addo = 0x98;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(0x98)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                pc = 0x506A7B;
                continue;
            }
            0x506A7B => {
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x514));
                eax = self.m.r32(edi.wrapping_add(0x100));
                self.m.w32(edx.wrapping_add(eax.wrapping_mul(4)), (edi));
                self.m.w32(edi.wrapping_add(0x194), (0xFFFFFFFF));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x506A9C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_506d20(&mut r) { self.gen_bt.push(0x506A9C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5069F0, 0x506A9C);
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

    /// WA 0x506ab0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_506ab0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x506AB0, 0);
        let mut pc = 0x506AB0u32;
        loop {
            match pc {
            0x506AB0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60AC98; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                self.m.w32(esp.wrapping_add(4), (edi));
                self.m.w32(edi, (0x6643E8));
                self.m.w32(esp.wrapping_add(0x10), (0));
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                eax = self.m.r32(edi.wrapping_add(0x100));
                edx = self.m.r32(ecx.wrapping_add(0x514));
                self.m.w32(edx.wrapping_add(eax.wrapping_mul(4)), (0));
                eax = self.m.r32(edi.wrapping_add(0x110));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi.wrapping_add(0x2C));
                let addo = 0x600;
                eax = eax.wrapping_add(0x600);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x506B05);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541860(&mut r) { self.gen_bt.push(0x506B05); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506AB0, 0x506B05);
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = self.m.r32(ecx.wrapping_add(0x7EF8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x506B46; continue; }
                pc = 0x506B11;
                continue;
            }
            0x506B11 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(edi.wrapping_add(0x198));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x506B45; continue; }
                pc = 0x506B1C;
                continue;
            }
            0x506B1C => {
                ecx = self.m.r32(esi.wrapping_add(0xC));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x506B2C; continue; }
                pc = 0x506B23;
                continue;
            }
            0x506B23 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x506B2C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x506B2C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506AB0, 0x506B2C);
                pc = 0x506B2C;
                continue;
            }
            0x506B2C => {
                ecx = self.m.r32(esi.wrapping_add(0x10));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x506B3C; continue; }
                pc = 0x506B33;
                continue;
            }
            0x506B33 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x506B3C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x506B3C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506AB0, 0x506B3C);
                pc = 0x506B3C;
                continue;
            }
            0x506B3C => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x506B42);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x506B42); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506AB0, 0x506B42);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x506B45;
                continue;
            }
            0x506B45 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x506B46;
                continue;
            }
            0x506B46 => {
                ecx = edi;
                self.m.w32(esp.wrapping_add(0x10), (0xFFFFFFFF));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x506B55);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fef30(&mut r) { self.gen_bt.push(0x506B55); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506AB0, 0x506B55);
                ecx = self.m.r32(esp.wrapping_add(8));
                edi = self.m.r32(esp);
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

    /// WA 0x506b70 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_506b70(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x506B70, 0);
        let mut pc = 0x506B70u32;
        loop {
            match pc {
            0x506B70 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(esi.wrapping_add(0x24));
                edx = self.m.r32(ecx.wrapping_add(0xD990));
                ebp = 0;
                fl_a = 0; fl_b = 0;
                ebx = ebx | 0xFFFFFFFF;
                fl_a = ebx; fl_b = 0;
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx & edx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0xC), (ebp));
                if fl_a == 0 { pc = 0x506BB7; continue; }
                pc = 0x506B91;
                continue;
            }
            0x506B91 => {
                ecx = self.m.r32(esi.wrapping_add(0x514));
                pc = 0x506B97;
                continue;
            }
            0x506B97 => {
                fl_a = self.m.r32(ecx); fl_b = 0;
                if fl_a == fl_b { pc = 0x506C70; continue; }
                pc = 0x506BA0;
                continue;
            }
            0x506BA0 => {
                ebp = esi;
                ebp = self.m.r32(ebp.wrapping_add(0x24));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(ebp.wrapping_add(0xD990));
                if fl_a < fl_b { pc = 0x506B97; continue; }
                pc = 0x506BB3;
                continue;
            }
            0x506BB3 => {
                ebp = self.m.r32(esp.wrapping_add(0xC));
                pc = 0x506BB7;
                continue;
            }
            0x506BB7 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x506BF2; continue; }
                pc = 0x506BBD;
                continue;
            }
            0x506BBD => {
                ecx = esi;
                edx = self.m.r32(ecx.wrapping_add(0x24));
                ecx = self.m.r32(edx.wrapping_add(0xD990));
                edx = self.m.r32(esi.wrapping_add(0x514));
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                pc = 0x506BD2;
                continue;
            }
            0x506BD2 => {
                fl_a = ebx & ebx; fl_b = 0;
                ecx = self.m.r32(edx);
                ecx = self.m.r32(ecx.wrapping_add(0xFC));
                if (fl_a as i32) < 0 { pc = 0x506BE2; continue; }
                pc = 0x506BDE;
                continue;
            }
            0x506BDE => {
                fl_a = ecx; fl_b = ebp;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x506BE6; continue; }
                pc = 0x506BE2;
                continue;
            }
            0x506BE2 => {
                ebx = eax;
                ebp = ecx;
                pc = 0x506BE6;
                continue;
            }
            0x506BE6 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x10));
                if fl_a < fl_b { pc = 0x506BD2; continue; }
                pc = 0x506BF2;
                continue;
            }
            0x506BF2 => {
                eax = self.m.r32(edi.wrapping_add(0x144));
                edx = self.m.r32(esi.wrapping_add(0x514));
                eax = eax.wrapping_mul(0xBB8);
                esi = self.m.r32(edx.wrapping_add(ebx.wrapping_mul(4)));
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = (self.m.r8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x767)) as u32);
                ecx = self.m.r32(esi.wrapping_add(0x88));
                { let v = 0xCCC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 8;
                eax = eax.wrapping_add(8);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x84));
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x506C3D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547c30(&mut r) { self.gen_bt.push(0x506C3D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506B70, 0x506C3D);
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x506C48);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x506C48); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506B70, 0x506C48);
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x514));
                self.m.w32(edx.wrapping_add(ebx.wrapping_mul(4)), (edi));
                eax = self.m.r32(edi.wrapping_add(0x2C));
                self.m.w32(edi.wrapping_add(0x100), (ebx));
                ecx = self.m.r32(eax.wrapping_add(0x5CC));
                self.m.w32(edi.wrapping_add(0xFC), (ecx));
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
            0x506C70 => {
                edx = self.m.r32(esi.wrapping_add(0x514));
                self.m.w32(edx.wrapping_add(eax.wrapping_mul(4)), (edi));
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x5CC));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(edi.wrapping_add(0xFC), (edx));
                self.m.w32(edi.wrapping_add(0x100), (eax));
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

    /// WA 0x506ca0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_506ca0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x506CA0, 0);
        let mut pc = 0x506CA0u32;
        loop {
            match pc {
            0x506CA0 => {
                ecx = self.m.r32(eax.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                ecx = self.m.r32(edx.wrapping_add(0xD780));
                self.m.w32(eax.wrapping_add(0x74), (ecx));
                self.m.w32(eax.wrapping_add(0x40), (1));
                self.m.w32(eax.wrapping_add(0x11C), (0));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x506cd0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_506cd0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x506CD0, 0);
        let mut pc = 0x506CD0u32;
        loop {
            match pc {
            0x506CD0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x506CDE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff1c0(&mut r) { self.gen_bt.push(0x506CDE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506CD0, 0x506CDE);
                eax = self.m.r32(esi);
                ecx = self.m.r32(esi.wrapping_add(0xC));
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)), (8) as u8);
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0xC));
                self.m.w32(esi.wrapping_add(8), (eax));
                edx = self.m.r32(edi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                let addo = 0xFC;
                edi = edi.wrapping_add(0xFC);
                fl_a = edi; fl_b = addo;
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x1E;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x94;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x506D11; continue; }
                pc = 0x506D0C;
                continue;
            }
            0x506D0C => {
                edi = 0x98;
                pc = 0x506D11;
                continue;
            }
            0x506D11 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x506D16);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x506D16); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506CD0, 0x506D16);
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

    /// WA 0x506d20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_506d20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x506D20, 0);
        let mut pc = 0x506D20u32;
        loop {
            match pc {
            0x506D20 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B6A8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x7EF8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x506D9A; continue; }
                pc = 0x506D42;
                continue;
            }
            0x506D42 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x158; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x506D4D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x506D4D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506D20, 0x506D4D);
                { let v = 0x138; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x506D5C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x506D5C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506D20, 0x506D5C);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(4), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (0));
                if fl_a == 0 { pc = 0x506D91; continue; }
                pc = 0x506D6F;
                continue;
            }
            0x506D6F => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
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
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x506D8F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4faf00(&mut r) { self.gen_bt.push(0x506D8F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506D20, 0x506D8F);
                pc = 0x506D93;
                continue;
            }
            0x506D91 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x506D93;
                continue;
            }
            0x506D93 => {
                self.m.w32(edi.wrapping_add(0x198), (eax));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x506D9A;
                continue;
            }
            0x506D9A => {
                ecx = self.m.r32(esp.wrapping_add(4));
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

    /// WA 0x506db0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_506db0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x506DB0, 0);
        let mut pc = 0x506DB0u32;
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
                self.m.ctx = (0x506DB0, 0x4FF91B);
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
                self.m.ctx = (0x506DB0, 0x4FF92B);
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
                self.m.ctx = (0x506DB0, 0x4FF93F);
                edx = self.m.r32(edi.wrapping_add(0x4C));
                fl_a = self.m.r32(edi.wrapping_add(0x90)); fl_b = eax;
                { let v = (self.m.r32(edi.wrapping_add(0x90)).wrapping_sub(eax)); self.m.w32(edi.wrapping_add(0x90), v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FF94F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x4FF94F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506DB0, 0x4FF94F);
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
            0x506DB0 => {
                eax = self.m.r32(ecx.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x3D;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x506DD1; continue; }
                pc = 0x506DBF;
                continue;
            }
            0x506DBF => {
                fl_a = self.m.r32(ecx.wrapping_add(0x11C)); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x506DD1; continue; }
                pc = 0x506DC8;
                continue;
            }
            0x506DC8 => {
                edx = self.m.r32(eax.wrapping_add(0xD780));
                self.m.w32(ecx.wrapping_add(0x74), (edx));
                pc = 0x506DD1;
                continue;
            }
            0x506DD1 => {
                pc = 0x4FF720;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x506de0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_506de0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x506DE0, 0);
        let mut pc = 0x506DE0u32;
        loop {
            match pc {
            0x506DE0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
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
                ecx = self.m.r32(edi.wrapping_add(0x2C));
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
                fl_a = self.m.r32(ecx.wrapping_add(0x45E0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x506E26; continue; }
                pc = 0x506E1A;
                continue;
            }
            0x506E1A => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x506E26; continue; }
                pc = 0x506E1E;
                continue;
            }
            0x506E1E => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x506E26);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff020(&mut r) { self.gen_bt.push(0x506E26); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506DE0, 0x506E26);
                pc = 0x506E26;
                continue;
            }
            0x506E26 => {
                edx = self.m.r32(esp.wrapping_add(0x10));
                eax = self.m.r32(esp.wrapping_add(0xC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x506E37);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ffed0(&mut r) { self.gen_bt.push(0x506E37); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506DE0, 0x506E37);
                fl_a = self.m.r32(edi.wrapping_add(0x108)); fl_b = 0;
                ebx = (ebx & !0xFF) | (((eax & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x506E56; continue; }
                pc = 0x506E42;
                continue;
            }
            0x506E42 => {
                fl_a = self.m.r32(edi.wrapping_add(0x138)); fl_b = 0;
                if fl_a == fl_b { pc = 0x506E56; continue; }
                pc = 0x506E4B;
                continue;
            }
            0x506E4B => {
                edx = self.m.r32(edi);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x506E56);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x506E56); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506DE0, 0x506E56);
                pc = 0x506E56;
                continue;
            }
            0x506E56 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | (((ebx & 0xFF)) & 0xFF);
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

    /// WA 0x506e60 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_506e60(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x506E60, 0);
        let mut pc = 0x506E60u32;
        loop {
            match pc {
            0x506E60 => {
                edx = self.m.r32(ecx.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x98));
                { let p = (eax as i32 as i64) * (self.m.r32(edx.wrapping_add(0x8150)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(ecx.wrapping_add(0x8C));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(0x8C)));
                fl_a = eax; fl_b = addo;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(8));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0x128)); fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp, (eax));
                if fl_a == fl_b { pc = 0x506EB5; continue; }
                pc = 0x506E8E;
                continue;
            }
            0x506E8E => {
                edx = self.m.r32(ecx.wrapping_add(0x118));
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                eax = 0x10624DD3;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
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
                fl_a = (((eax & 0xFF) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x506EB5; continue; }
                pc = 0x506EAD;
                continue;
            }
            0x506EAD => {
                self.m.w32(edi, (0x2D));
                pc = 0x506EBB;
                continue;
            }
            0x506EB5 => {
                self.m.w32(edi, (0x2F));
                pc = 0x506EBB;
                continue;
            }
            0x506EBB => {
                esi = self.m.r32(ecx.wrapping_add(0xB0));
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x506ECD; continue; }
                pc = 0x506EC5;
                continue;
            }
            0x506EC5 => {
                fl_a = self.m.r32(ecx.wrapping_add(0xA4)); fl_b = esi;
                if fl_a == fl_b { pc = 0x506ED6; continue; }
                pc = 0x506ECD;
                continue;
            }
            0x506ECD => {
                ecx = self.m.r32(edi);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x506ED4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565d60(&mut r) { self.gen_bt.push(0x506ED4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506E60, 0x506ED4);
                self.m.w32(edi, (eax));
                pc = 0x506ED6;
                continue;
            }
            0x506ED6 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x506EE1; continue; }
                pc = 0x506EDA;
                continue;
            }
            0x506EDA => {
                self.m.w32(ebp, (0));
                pc = 0x506EE1;
                continue;
            }
            0x506EE1 => {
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

    /// WA 0x506ef0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_506ef0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x506EF0, 0);
        let mut pc = 0x506EF0u32;
        loop {
            match pc {
            0x506EF0 => {
                fl_a = esp; fl_b = 0x20;
                esp = esp.wrapping_sub(0x20);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x28));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x34);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esp.wrapping_add(0x14);
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x506F0B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_506e60(&mut r) { self.gen_bt.push(0x506F0B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506EF0, 0x506F0B);
                eax = self.m.r32(ebx.wrapping_add(0x128));
                edx = self.m.r32(ebx.wrapping_add(0x110));
                esi = self.m.r32(ebx.wrapping_add(0x84));
                edi = self.m.r32(ebx.wrapping_add(0x88));
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                eax = eax & 0xFFF80000;
                fl_a = eax; fl_b = 0;
                let addo = 0x120000;
                eax = eax.wrapping_add(0x120000);
                fl_a = eax; fl_b = addo;
                fl_a = edx & edx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (esi));
                self.m.w32(esp.wrapping_add(0x20), (edi));
                if (fl_a as i32) >= 0 { pc = 0x506F56; continue; }
                pc = 0x506F40;
                continue;
            }
            0x506F40 => {
                edx = self.m.r32(ecx.wrapping_add(0x3608));
                fl_a = edx; fl_b = 0x100;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x506F5D; continue; }
                pc = 0x506F4E;
                continue;
            }
            0x506F4E => {
                edx = self.m.r32(ecx.wrapping_add(0x3604));
                pc = 0x506F5D;
                continue;
            }
            0x506F56 => {
                edx = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x2600));
                pc = 0x506F5D;
                continue;
            }
            0x506F5D => {
                ebp = self.m.r32(esp.wrapping_add(0x34));
                ecx = self.m.r32(ecx.wrapping_add(0x524));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x14));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = eax.wrapping_add(edx.wrapping_mul(2)).wrapping_add(1);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x506F7A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542060(&mut r) { self.gen_bt.push(0x506F7A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506EF0, 0x506F7A);
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x45D8));
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                ecx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = 3;
                ecx = ecx.wrapping_add(3);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(eax.wrapping_add(0x7640)); fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x507101; continue; }
                pc = 0x506F96;
                continue;
            }
            0x506F96 => {
                fl_a = self.m.r32(eax.wrapping_add(0x7648)); fl_b = 0;
                if fl_a == fl_b { pc = 0x507101; continue; }
                pc = 0x506FA3;
                continue;
            }
            0x506FA3 => {
                edx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(0xDB08)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x507101; continue; }
                pc = 0x506FB3;
                continue;
            }
            0x506FB3 => {
                ecx = self.m.r32(ebx.wrapping_add(0x110));
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x506FD7; continue; }
                pc = 0x506FBD;
                continue;
            }
            0x506FBD => {
                ecx = self.m.r32(eax.wrapping_add(0x3608));
                fl_a = ecx; fl_b = 0x100;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x506FCF; continue; }
                pc = 0x506FCB;
                continue;
            }
            0x506FCB => {
                ebp = ecx;
                pc = 0x506FDE;
                continue;
            }
            0x506FCF => {
                ebp = self.m.r32(eax.wrapping_add(0x3604));
                pc = 0x506FDE;
                continue;
            }
            0x506FD7 => {
                ebp = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x2600));
                pc = 0x506FDE;
                continue;
            }
            0x506FDE => {
                fl_a = self.m.r32(ebx.wrapping_add(0x138)); fl_b = 0;
                if fl_a == fl_b { pc = 0x506FF1; continue; }
                pc = 0x506FE7;
                continue;
            }
            0x506FE7 => {
                ecx = 0x6643D8;
                pc = 0x5070A4;
                continue;
            }
            0x506FF1 => {
                ecx = self.m.r32(ebx.wrapping_add(0x118));
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x507040; continue; }
                pc = 0x506FFB;
                continue;
            }
            0x506FFB => {
                fl_a = self.m.r32(ebx.wrapping_add(0x16C)); fl_b = 0;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50703C; continue; }
                pc = 0x507004;
                continue;
            }
            0x507004 => {
                fl_a = (((self.m.r8(edx.wrapping_add(0xD934)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if (fl_a as u8 as i8) < (fl_b as u8 as i8) { pc = 0x50703C; continue; }
                pc = 0x50700D;
                continue;
            }
            0x50700D => {
                fl_a = self.m.r32(ebx.wrapping_add(0x128)); fl_b = 0;
                if fl_a != fl_b { pc = 0x50703C; continue; }
                pc = 0x507016;
                continue;
            }
            0x507016 => {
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
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x28);
                { let v = 0x64CBDC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x507037);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x507037); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506EF0, 0x507037);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x5070A0;
                continue;
            }
            0x50703C => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x50706E; continue; }
                pc = 0x507040;
                continue;
            }
            0x507040 => {
                edi = self.m.r32(ebx.wrapping_add(0x194));
                fl_a = edi; fl_b = 0xFFFFFFFF;
                if fl_a == fl_b { pc = 0x507063; continue; }
                pc = 0x50704B;
                continue;
            }
            0x50704B => {
                eax = self.m.r32(eax.wrapping_add(0x51C));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x507063; continue; }
                pc = 0x507055;
                continue;
            }
            0x507055 => {
                esi = eax.wrapping_add(0x18);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50705D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_507c20(&mut r) { self.gen_bt.push(0x50705D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506EF0, 0x50705D);
                ecx = self.m.r32(eax);
                esi = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x507063;
                continue;
            }
            0x507063 => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x50706E; continue; }
                pc = 0x507067;
                continue;
            }
            0x507067 => {
                ecx = 0x661654;
                pc = 0x5070A4;
                continue;
            }
            0x50706E => {
                let addo = 0x13;
                ecx = ecx.wrapping_add(0x13);
                fl_a = ecx; fl_b = addo;
                eax = 0x66666667;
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
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                { let v = 0x64; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50708C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8786(&mut r) { self.gen_bt.push(0x50708C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506EF0, 0x50708C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x34);
                { let v = 0x6643DC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50709D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x50709D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506EF0, 0x50709D);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                pc = 0x5070A0;
                continue;
            }
            0x5070A0 => {
                ecx = esp.wrapping_add(0x24);
                pc = 0x5070A4;
                continue;
            }
            0x5070A4 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(eax.wrapping_add(0x7324));
                eax = self.m.r32(eax.wrapping_add(0x7328));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esp.wrapping_add(0x1C);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esp.wrapping_add(0x24);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebx.wrapping_add(0x198));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5070D3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb070(&mut r) { self.gen_bt.push(0x5070D3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506EF0, 0x5070D3);
                ecx = self.m.r32(esp.wrapping_add(0x18));
                edx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(0x524));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x2C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(0xD0200);
                let addo = 0xFFEE0000;
                edx = edx.wrapping_add(0xFFEE0000);
                fl_a = edx; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x507101);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542200(&mut r) { self.gen_bt.push(0x507101); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x506EF0, 0x507101);
                pc = 0x507101;
                continue;
            }
            0x507101 => {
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
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x507110 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_507110(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x507110, 0);
        let mut pc = 0x507110u32;
        loop {
            match pc {
            0x507110 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi.wrapping_add(0x144));
                ecx = self.m.r32(esi.wrapping_add(0x124));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x84));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x88));
                { let v = 0x64; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x100000;
                ecx = ecx.wrapping_add(0x100000);
                fl_a = ecx; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50713C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_548080(&mut r) { self.gen_bt.push(0x50713C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x507110, 0x50713C);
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

    /// WA 0x507140 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_507140(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x507140, 0);
        let mut pc = 0x507140u32;
        loop {
            match pc {
            0x507140 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                ecx = self.m.r32(eax.wrapping_add(0x88));
                edx = self.m.r32(eax.wrapping_add(0x2C));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(edx.wrapping_add(0x528));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(eax.wrapping_add(0x84));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                ecx = self.m.r32(ebx.wrapping_add(0x20));
                edi = 0;
                fl_a = 0; fl_b = 0;
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x507167;
                continue;
            }
            0x507167 => {
                fl_a = edi; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50717A; continue; }
                pc = 0x50716B;
                continue;
            }
            0x50716B => {
                edx = self.m.r32(ebx.wrapping_add(0x24));
                esi = self.m.r32(edx.wrapping_add(edi.wrapping_mul(4)));
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x507167; continue; }
                pc = 0x507178;
                continue;
            }
            0x507178 => {
                pc = 0x50717E;
                continue;
            }
            0x50717A => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5071EA; continue; }
                pc = 0x50717E;
                continue;
            }
            0x50717E => {
                eax = self.m.r32(eax.wrapping_add(0x114));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                pc = 0x507190;
                continue;
            }
            0x507190 => {
                ecx = self.m.r32(esi.wrapping_add(0x30));
                eax = self.m.r32(esp.wrapping_add(0x10));
                edx = 1;
                edx = edx.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = edx; fl_b = 0;
                fl_a = eax & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x5071CE; continue; }
                pc = 0x5071A2;
                continue;
            }
            0x5071A2 => {
                eax = ebp;
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x84));
                eax = eax.wrapping_sub(self.m.r32(esi.wrapping_add(0x84)));
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = eax;
                eax = self.m.r32(esp.wrapping_add(0x14));
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x88));
                eax = eax.wrapping_sub(self.m.r32(esi.wrapping_add(0x88)));
                ecx = ecx ^ edx;
                fl_a = ecx; fl_b = 0;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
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
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5071F6; continue; }
                pc = 0x5071CE;
                continue;
            }
            0x5071CE => {
                eax = self.m.r32(ebx.wrapping_add(0x20));
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5071D3;
                continue;
            }
            0x5071D3 => {
                fl_a = edi; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5071E6; continue; }
                pc = 0x5071D7;
                continue;
            }
            0x5071D7 => {
                edx = self.m.r32(ebx.wrapping_add(0x24));
                esi = self.m.r32(edx.wrapping_add(edi.wrapping_mul(4)));
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5071D3; continue; }
                pc = 0x5071E4;
                continue;
            }
            0x5071E4 => {
                pc = 0x507190;
                continue;
            }
            0x5071E6 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x507190; continue; }
                pc = 0x5071EA;
                continue;
            }
            0x5071EA => {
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
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5071F6 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x507210 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_507210(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x507210, 0);
        let mut pc = 0x507210u32;
        loop {
            match pc {
            0x507210 => {
                fl_a = esp; fl_b = 0x1C;
                esp = esp.wrapping_sub(0x1C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(8), (0x8FF00));
                self.m.w32(esp.wrapping_add(0xC), (eax));
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                ebx = 0xA;
                pc = 0x507230;
                continue;
            }
            0x507230 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x45F0));
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x45F0), (eax));
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x8000;
                eax = eax.wrapping_sub(0x8000);
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = self.m.r32(ecx.wrapping_add(0x45F0));
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x45F0), (eax));
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x8000;
                eax = eax.wrapping_sub(0x8000);
                self.m.w32(esp.wrapping_add(0x18), (eax));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x45F0));
                ecx = ecx.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                ecx = ecx.wrapping_add(0x3C6EF35F);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x45F0), (ecx));
                edx = (ecx & 0xFFFF);
                eax = 0x51EB851F;
                { let p = (eax as u64) * (edx as u64); eax = p as u32; edx = (p >> 32) as u32; fl_a = (edx != 0) as u32; fl_b = 0; }
                fl_c = (edx >> (6 - 1)) & 1;
                edx = (edx >> (6 & 31));
                fl_a = edx; fl_b = 0;
                let addo = 0x20C;
                edx = edx.wrapping_add(0x20C);
                fl_a = edx; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esp.wrapping_add(0xC);
                self.m.w32(esp.wrapping_add(0x20), (0x267));
                self.m.w32(esp.wrapping_add(0x24), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5072C4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547490(&mut r) { self.gen_bt.push(0x5072C4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x507210, 0x5072C4);
                fl_a = ebx; fl_b = 1;
                ebx = ebx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x507230; continue; }
                pc = 0x5072CD;
                continue;
            }
            0x5072CD => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x1C;
                esp = esp.wrapping_add(0x1C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// HandleMessage (vtable slot 2; the viewer's render message 3)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5072e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5072E0, 0);
        let mut pc = 0x5072E0u32;
        loop {
            match pc {
            0x5072E0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0x41C;
                esp = esp.wrapping_sub(0x41C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_add(0xC));
                eax = edi.wrapping_sub(2);
                fl_a = eax; fl_b = 0x49;
                ebx = ecx;
                if fl_a > fl_b { pc = 0x5079F6; continue; }
                pc = 0x507300;
                continue;
            }
            0x507300 => {
                eax = (self.m.r8(eax.wrapping_add(0x507A2C)) as u32);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x507A14));
                continue;
            }
            0x50730E => {
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(ebp.wrapping_add(0x10));
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x507322);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff280(&mut r) { self.gen_bt.push(0x507322); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5072E0, 0x507322);
                ecx = self.m.r32(ebx.wrapping_add(0x84));
                edi = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(edi.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x1D;
                edx = self.m.r32(ebx.wrapping_add(0x88));
                esi = self.m.r32(ebx.wrapping_add(0x90));
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                ecx = self.m.r32(ebx.wrapping_add(0x94));
                self.m.w32(esp.wrapping_add(0x14), (edx));
                self.m.w32(esp.wrapping_add(0x18), (esi));
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50742D; continue; }
                pc = 0x50735D;
                continue;
            }
            0x50735D => {
                eax = ecx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                ecx = 0x28000;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = esi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 0x10000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x507387; continue; }
                pc = 0x507380;
                continue;
            }
            0x507380 => {
                eax = 0x10000;
                pc = 0x507395;
                continue;
            }
            0x507387 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x507392);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x507392); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5072E0, 0x507392);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                pc = 0x507395;
                continue;
            }
            0x507395 => {
                let addo = eax;
                { let v = (self.m.r32(ebx.wrapping_add(0x190)).wrapping_add(eax)); self.m.w32(ebx.wrapping_add(0x190), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x190)); fl_b = addo;
                esi = self.m.r32(ebx.wrapping_add(0x190));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi; fl_b = 0x10000;
                ecx = (ecx & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                edi = ecx;
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x5073BE; continue; }
                pc = 0x5073B2;
                continue;
            }
            0x5073B2 => {
                let addo = 0xFFFF0000;
                esi = esi.wrapping_add(0xFFFF0000);
                fl_a = esi; fl_b = addo;
                self.m.w32(ebx.wrapping_add(0x190), (esi));
                pc = 0x5073BE;
                continue;
            }
            0x5073BE => {
                fl_a = eax; fl_b = 0x199A;
                if fl_a != fl_b { pc = 0x507469; continue; }
                pc = 0x5073C9;
                continue;
            }
            0x5073C9 => {
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x5CC));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = 0xA;
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5073D8)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                esi = self.m.r32(ebx.wrapping_add(0x190));
                ecx = edx;
                ecx = ecx.wrapping_mul(0x199A);
                ecx = ecx & 0xFFFF;
                fl_a = ecx; fl_b = 0;
                eax = ecx;
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x507469; continue; }
                pc = 0x5073F9;
                continue;
            }
            0x5073F9 => {
                fl_a = eax; fl_b = 0x8000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x507405; continue; }
                pc = 0x507400;
                continue;
            }
            0x507400 => {
                fl_a = eax; fl_b = 0x10000;
                eax = eax.wrapping_sub(0x10000);
                pc = 0x507405;
                continue;
            }
            0x507405 => {
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x51F;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x507419; continue; }
                pc = 0x507411;
                continue;
            }
            0x507411 => {
                self.m.w32(ebx.wrapping_add(0x190), (ecx));
                pc = 0x507469;
                continue;
            }
            0x507419 => {
                let addo = 0x51F;
                esi = esi.wrapping_add(0x51F);
                fl_a = esi; fl_b = addo;
                esi = esi & 0xFFFF;
                fl_a = esi; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x190), (esi));
                pc = 0x507469;
                continue;
            }
            0x50742D => {
                eax = esi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                esi = eax;
                esi = esi ^ edx;
                fl_a = esi; fl_b = 0;
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                eax = ecx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = eax;
                esi = esi.wrapping_add(eax);
                fl_a = esi; fl_b = addo;
                let addo = esi;
                esi = esi.wrapping_add(esi);
                fl_a = esi; fl_b = addo;
                let addo = esi;
                esi = esi.wrapping_add(esi);
                fl_a = esi; fl_b = addo;
                fl_c = (((esi as i32) >> (16 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (0x10 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                ecx = 0xA;
                fl_a = ecx; fl_b = esi;
                ecx = ecx.wrapping_sub(esi);
                fl_a = ecx; fl_b = 1;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x507457; continue; }
                pc = 0x507452;
                continue;
            }
            0x507452 => {
                ecx = 1;
                pc = 0x507457;
                continue;
            }
            0x507457 => {
                eax = self.m.r32(edi.wrapping_add(0x5CC));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x50745E)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                edi = edx;
                fl_a = 0; fl_b = edi;
                edi = 0u32.wrapping_sub(edi);
                edi = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                pc = 0x507469;
                continue;
            }
            0x507469 => {
                eax = self.m.r32(ebx.wrapping_add(0x11C));
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x5074A2; continue; }
                pc = 0x507473;
                continue;
            }
            0x507473 => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50747A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb580(&mut r) { self.gen_bt.push(0x50747A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5072E0, 0x50747A);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5076D5; continue; }
                pc = 0x507482;
                continue;
            }
            0x507482 => {
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = eax;
                if fl_a != fl_b { pc = 0x5076D5; continue; }
                pc = 0x50748C;
                continue;
            }
            0x50748C => {
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = eax;
                if fl_a != fl_b { pc = 0x5076D5; continue; }
                pc = 0x507496;
                continue;
            }
            0x507496 => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50749D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_506ca0(&mut r) { self.gen_bt.push(0x50749D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5072E0, 0x50749D);
                pc = 0x5076D5;
                continue;
            }
            0x5074A2 => {
                if (fl_a as i32) <= 0 { pc = 0x5074C1; continue; }
                pc = 0x5074A4;
                continue;
            }
            0x5074A4 => {
                let addo = 0xFFFFFFEC;
                eax = eax.wrapping_add(0xFFFFFFEC);
                fl_a = eax; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x11C), (eax));
                if (fl_a as i32) > 0 { pc = 0x5076D5; continue; }
                pc = 0x5074B5;
                continue;
            }
            0x5074B5 => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5074BC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_506ca0(&mut r) { self.gen_bt.push(0x5074BC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5072E0, 0x5074BC);
                pc = 0x5076D5;
                continue;
            }
            0x5074C1 => {
                eax = self.m.r32(ebx.wrapping_add(0x128));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5075EA; continue; }
                pc = 0x5074CF;
                continue;
            }
            0x5074CF => {
                fl_a = self.m.r32(ebx.wrapping_add(0xB0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5076D5; continue; }
                pc = 0x5074DC;
                continue;
            }
            0x5074DC => {
                let addo = 0xFFFFFFEC;
                { let v = (self.m.r32(ebx.wrapping_add(0x118)).wrapping_add(0xFFFFFFEC)); self.m.w32(ebx.wrapping_add(0x118), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x118)); fl_b = addo;
                ecx = self.m.r32(ebx.wrapping_add(0x118));
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x5075B6; continue; }
                pc = 0x5074F1;
                continue;
            }
            0x5074F1 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5074FE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f320(&mut r) { self.gen_bt.push(0x5074FE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5072E0, 0x5074FE);
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x360C;
                ecx = ecx.wrapping_add(0x360C);
                fl_a = ecx; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50750D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541cc0(&mut r) { self.gen_bt.push(0x50750D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5072E0, 0x50750D);
                fl_a = self.m.r32(ebx.wrapping_add(0x108)); fl_b = 0;
                if fl_a != fl_b { pc = 0x50783D; continue; }
                pc = 0x50751A;
                continue;
            }
            0x50751A => {
                eax = self.m.r32(ebx.wrapping_add(0x124));
                ecx = eax.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0xA);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50752C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_507140(&mut r) { self.gen_bt.push(0x50752C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5072E0, 0x50752C);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x50783D; continue; }
                pc = 0x507534;
                continue;
            }
            0x507534 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(0xD929)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x50783D; continue; }
                pc = 0x507547;
                continue;
            }
            0x507547 => {
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = 0;
                if fl_a == fl_b { pc = 0x50783D; continue; }
                pc = 0x507552;
                continue;
            }
            0x507552 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x13C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x50783D; continue; }
                pc = 0x50755F;
                continue;
            }
            0x50755F => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x118), (ecx));
                self.m.w32(ebx.wrapping_add(0x128), (ecx));
                eax = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x1F;
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = (ecx & !0xFF) | ((((fl_a as i32) < (fl_b as i32)) as u32) & 0xFF);
                { let v = 0x5A; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                edi = ebx;
                self.m.w32(ebx.wrapping_add(0x138), (1));
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                self.m.w32(ebx.wrapping_add(0x120), (ecx));
                ecx = 0x20000;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5075A2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x5075A2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5072E0, 0x5075A2);
                ecx = self.m.r32(esp.wrapping_add(0x14));
                eax = self.m.r32(esp.wrapping_add(0x10));
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5075B1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_507210(&mut r) { self.gen_bt.push(0x5075B1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5072E0, 0x5075B1);
                pc = 0x5076D5;
                continue;
            }
            0x5075B6 => {
                eax = 0x10624DD3;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (4 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (4 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ecx = edx;
                fl_c = (ecx >> (31 - 1)) & 1;
                ecx = (ecx >> (0x1F & 31));
                fl_a = ecx; fl_b = 0;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(ebx.wrapping_add(0x12C));
                if fl_a == fl_b { pc = 0x5076D5; continue; }
                pc = 0x5075D3;
                continue;
            }
            0x5075D3 => {
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                { let v = 0x59; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                edi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5075E5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x5075E5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5072E0, 0x5075E5);
                pc = 0x5076B8;
                continue;
            }
            0x5075EA => {
                fl_a = self.m.r32(ebx.wrapping_add(0xB0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5076D5; continue; }
                pc = 0x5075F7;
                continue;
            }
            0x5075F7 => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x5076D5; continue; }
                pc = 0x5075FF;
                continue;
            }
            0x5075FF => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5076D5; continue; }
                pc = 0x507607;
                continue;
            }
            0x507607 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x104)); fl_b = eax;
                if fl_a == fl_b { pc = 0x5076D5; continue; }
                pc = 0x507613;
                continue;
            }
            0x507613 => {
                ecx = self.m.r32(ebx.wrapping_add(0x120));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x507621);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_507140(&mut r) { self.gen_bt.push(0x507621); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5072E0, 0x507621);
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5076D5; continue; }
                pc = 0x50762B;
                continue;
            }
            0x50762B => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x507632);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546b20(&mut r) { self.gen_bt.push(0x507632); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5072E0, 0x507632);
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                { let v = 0x58; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                edi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x507644);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x507644); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5072E0, 0x507644);
                fl_a = self.m.r32(ebx.wrapping_add(0x144)); fl_b = 0;
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                if fl_a != fl_b { pc = 0x5076A5; continue; }
                pc = 0x507653;
                continue;
            }
            0x507653 => {
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x1E6;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x507673; continue; }
                pc = 0x50765F;
                continue;
            }
            0x50765F => {
                fl_a = (((self.m.r8(eax.wrapping_add(0xD95C)) as u32)) & 0xFF); fl_b = ((3) & 0xFF);
                if fl_a >= fl_b { pc = 0x507696; continue; }
                pc = 0x507668;
                continue;
            }
            0x507668 => {
                fl_a = (((self.m.r8(eax.wrapping_add(0xD95D)) as u32)) & 0xFF); fl_b = ((3) & 0xFF);
                if fl_a < fl_b { pc = 0x5076A5; continue; }
                pc = 0x507671;
                continue;
            }
            0x507671 => {
                pc = 0x507696;
                continue;
            }
            0x507673 => {
                fl_a = (((self.m.r8(eax.wrapping_add(0xD95D)) as u32)) & 0xFF); fl_b = ((3) & 0xFF);
                ecx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((self.m.r8(eax.wrapping_add(0xD95C)) as u32)) & 0xFF); fl_b = ((3) & 0xFF);
                edx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx; fl_b = ecx;
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5076A5; continue; }
                pc = 0x507696;
                continue;
            }
            0x507696 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x48));
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50769F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50769F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5072E0, 0x50769F);
                self.m.w32(ebx.wrapping_add(0x144), (eax));
                pc = 0x5076A5;
                continue;
            }
            0x5076A5 => {
                eax = self.m.r32(ebx);
                edx = self.m.r32(eax.wrapping_add(0x4C));
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5076AE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5076AE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5072E0, 0x5076AE);
                self.m.w32(ebx.wrapping_add(0x128), (1));
                pc = 0x5076B8;
                continue;
            }
            0x5076B8 => {
                ecx = self.m.r32(ebx.wrapping_add(0x118));
                eax = 0x10624DD3;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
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
                self.m.w32(ebx.wrapping_add(0x12C), (eax));
                pc = 0x5076D5;
                continue;
            }
            0x5076D5 => {
                edi = self.m.r32(esp.wrapping_add(0x14));
                esi = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = edi;
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = self.m.r32(esi.wrapping_add(0x5E4));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x507844; continue; }
                pc = 0x5076ED;
                continue;
            }
            0x5076ED => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5076F4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb580(&mut r) { self.gen_bt.push(0x5076F4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5072E0, 0x5076F4);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x507708; continue; }
                pc = 0x5076F8;
                continue;
            }
            0x5076F8 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x128)); fl_b = eax;
                if fl_a != fl_b { pc = 0x507708; continue; }
                pc = 0x507700;
                continue;
            }
            0x507700 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x11C)); fl_b = eax;
                if fl_a == fl_b { pc = 0x507741; continue; }
                pc = 0x507708;
                continue;
            }
            0x507708 => {
                ecx = self.m.r32(ebx.wrapping_add(0x110));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(0x600);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50771A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541790(&mut r) { self.gen_bt.push(0x50771A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5072E0, 0x50771A);
                fl_a = self.m.r32(ebx.wrapping_add(0xB0)); fl_b = 0;
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edx = edi;
                if fl_a == fl_b { pc = 0x50772D; continue; }
                pc = 0x507729;
                continue;
            }
            0x507729 => {
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x50772F;
                continue;
            }
            0x50772D => {
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x50772F;
                continue;
            }
            0x50772F => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x507735);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547d10(&mut r) { self.gen_bt.push(0x507735); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5072E0, 0x507735);
                edx = 0xC;
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x507741);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547ed0(&mut r) { self.gen_bt.push(0x507741); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5072E0, 0x507741);
                pc = 0x507741;
                continue;
            }
            0x507741 => {
                fl_a = self.m.r32(ebx.wrapping_add(0xB0)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5077D3; continue; }
                pc = 0x50774E;
                continue;
            }
            0x50774E => {
                let addo = 0x4000;
                { let v = (self.m.r32(ebx.wrapping_add(0x140)).wrapping_add(0x4000)); self.m.w32(ebx.wrapping_add(0x140), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x140)); fl_b = addo;
                fl_a = self.m.r32(ebx.wrapping_add(0x140)); fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5077B9; continue; }
                pc = 0x507764;
                continue;
            }
            0x507764 => {
                edi = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x507770;
                continue;
            }
            0x507770 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                let addo = 0xFFFF0000;
                { let v = (self.m.r32(ebx.wrapping_add(0x140)).wrapping_add(0xFFFF0000)); self.m.w32(ebx.wrapping_add(0x140), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x140)); fl_b = addo;
                eax = self.m.r32(ecx.wrapping_add(0x45F0));
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x45F0), (eax));
                ecx = self.m.r32(esp.wrapping_add(0x14));
                fl_c = (eax >> (16 - 1)) & 1;
                eax = (eax >> (0x10 & 31));
                fl_a = eax; fl_b = 0;
                eax = eax & 3;
                fl_a = eax; fl_b = 0;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5077AD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5472c0(&mut r) { self.gen_bt.push(0x5077AD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5072E0, 0x5077AD);
                fl_a = self.m.r32(ebx.wrapping_add(0x140)); fl_b = 0x10000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x507770; continue; }
                pc = 0x5077B9;
                continue;
            }
            0x5077B9 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x10C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5077D3; continue; }
                pc = 0x5077C2;
                continue;
            }
            0x5077C2 => {
                self.m.w32(ebx.wrapping_add(0x34), (0x400000));
                self.m.w32(ebx.wrapping_add(0x10C), (1));
                pc = 0x5077D3;
                continue;
            }
            0x5077D3 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x130)); fl_b = 0;
                if fl_a != fl_b { pc = 0x50780B; continue; }
                pc = 0x5077DC;
                continue;
            }
            0x5077DC => {
                fl_a = self.m.r32(ebx.wrapping_add(0xA4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x50780B; continue; }
                pc = 0x5077E5;
                continue;
            }
            0x5077E5 => {
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = 0x10000;
                self.m.w32(ebx.wrapping_add(0x130), (1));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x50780B; continue; }
                pc = 0x5077F9;
                continue;
            }
            0x5077F9 => {
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                { let v = 0x39; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                edi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50780B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x50780B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5072E0, 0x50780B);
                pc = 0x50780B;
                continue;
            }
            0x50780B => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebx.wrapping_add(0x130)); fl_b = esi;
                if fl_a == fl_b { pc = 0x507823; continue; }
                pc = 0x507815;
                continue;
            }
            0x507815 => {
                fl_a = self.m.r32(ebx.wrapping_add(0xA4)); fl_b = esi;
                if fl_a != fl_b { pc = 0x507823; continue; }
                pc = 0x50781D;
                continue;
            }
            0x50781D => {
                self.m.w32(ebx.wrapping_add(0x130), (esi));
                pc = 0x507823;
                continue;
            }
            0x507823 => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50782A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb580(&mut r) { self.gen_bt.push(0x50782A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5072E0, 0x50782A);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x507834; continue; }
                pc = 0x50782E;
                continue;
            }
            0x50782E => {
                self.m.w32(ebx.wrapping_add(0x108), (esi));
                pc = 0x507834;
                continue;
            }
            0x507834 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x44)); fl_b = esi;
                if fl_a == fl_b { pc = 0x507A0A; continue; }
                pc = 0x50783D;
                continue;
            }
            0x50783D => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x507844);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_507110(&mut r) { self.gen_bt.push(0x507844); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5072E0, 0x507844);
                pc = 0x507844;
                continue;
            }
            0x507844 => {
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50784F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50784F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5072E0, 0x50784F);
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
            0x507858 => {
                eax = self.m.r32(ebp.wrapping_add(0x14));
                eax = self.m.r32(eax.wrapping_add(0x18));
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                if fl_a == 0 { pc = 0x5078A4; continue; }
                pc = 0x507868;
                continue;
            }
            0x507868 => {
                esi = self.m.r32(ebx.wrapping_add(0x144));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5078A4; continue; }
                pc = 0x507872;
                continue;
            }
            0x507872 => {
                eax = eax.wrapping_mul(0x51C);
                esi = esi.wrapping_mul(0x51C);
                eax = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x462C));
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x462C));
                if fl_a != fl_b { pc = 0x507896; continue; }
                pc = 0x50788E;
                continue;
            }
            0x50788E => {
                eax = (eax & !0xFF) | (((self.m.r8(edx.wrapping_add(0xD95C)) as u32)) & 0xFF);
                pc = 0x50789C;
                continue;
            }
            0x507896 => {
                eax = (eax & !0xFF) | (((self.m.r8(edx.wrapping_add(0xD95D)) as u32)) & 0xFF);
                pc = 0x50789C;
                continue;
            }
            0x50789C => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((3) & 0xFF);
                if fl_a >= fl_b { pc = 0x507A0A; continue; }
                pc = 0x5078A4;
                continue;
            }
            0x5078A4 => {
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x3D;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5078BF; continue; }
                pc = 0x5078AD;
                continue;
            }
            0x5078AD => {
                fl_a = self.m.r32(ebx.wrapping_add(0x11C)); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5078BF; continue; }
                pc = 0x5078B6;
                continue;
            }
            0x5078B6 => {
                ecx = self.m.r32(edx.wrapping_add(0xD780));
                self.m.w32(ebx.wrapping_add(0x74), (ecx));
                pc = 0x5078BF;
                continue;
            }
            0x5078BF => {
                edx = self.m.r32(ebp.wrapping_add(0x14));
                eax = self.m.r32(ebp.wrapping_add(0x10));
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5078D3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff280(&mut r) { self.gen_bt.push(0x5078D3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5072E0, 0x5078D3);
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
            0x5078DC => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x128), (eax));
                self.m.w32(ebx.wrapping_add(0x104), (eax));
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
            0x5078F3 => {
                edx = self.m.r32(ebp.wrapping_add(0x14));
                eax = self.m.r32(ebp.wrapping_add(0x10));
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x507907);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff280(&mut r) { self.gen_bt.push(0x507907); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5072E0, 0x507907);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (eax & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50790F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5003d0(&mut r) { self.gen_bt.push(0x50790F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5072E0, 0x50790F);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x507915);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_506ef0(&mut r) { self.gen_bt.push(0x507915); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5072E0, 0x507915);
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50791C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_500630(&mut r) { self.gen_bt.push(0x50791C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5072E0, 0x50791C);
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
            0x507925 => {
                esi = self.m.r32(ebp.wrapping_add(0x14));
                eax = self.m.r32(esi.wrapping_add(0x18));
                fl_a = eax & eax; fl_b = 0;
                edi = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(edi.wrapping_add(0x24));
                if fl_a == 0 { pc = 0x507971; continue; }
                pc = 0x507935;
                continue;
            }
            0x507935 => {
                ecx = self.m.r32(ebx.wrapping_add(0x144));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x507971; continue; }
                pc = 0x50793F;
                continue;
            }
            0x50793F => {
                eax = eax.wrapping_mul(0x51C);
                ecx = ecx.wrapping_mul(0x51C);
                eax = self.m.r32(eax.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x462C));
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x462C));
                if fl_a != fl_b { pc = 0x507963; continue; }
                pc = 0x50795B;
                continue;
            }
            0x50795B => {
                eax = (eax & !0xFF) | (((self.m.r8(edx.wrapping_add(0xD95C)) as u32)) & 0xFF);
                pc = 0x507969;
                continue;
            }
            0x507963 => {
                eax = (eax & !0xFF) | (((self.m.r8(edx.wrapping_add(0xD95D)) as u32)) & 0xFF);
                pc = 0x507969;
                continue;
            }
            0x507969 => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((3) & 0xFF);
                if fl_a >= fl_b { pc = 0x507A0A; continue; }
                pc = 0x507971;
                continue;
            }
            0x507971 => {
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x3D;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50798C; continue; }
                pc = 0x50797A;
                continue;
            }
            0x50797A => {
                fl_a = self.m.r32(ebx.wrapping_add(0x11C)); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x50798C; continue; }
                pc = 0x507983;
                continue;
            }
            0x507983 => {
                ecx = self.m.r32(edx.wrapping_add(0xD780));
                self.m.w32(ebx.wrapping_add(0x74), (ecx));
                pc = 0x50798C;
                continue;
            }
            0x50798C => {
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5079D2; continue; }
                pc = 0x507992;
                continue;
            }
            0x507992 => {
                edx = self.m.r32(edi.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x4E;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5079D2; continue; }
                pc = 0x50799E;
                continue;
            }
            0x50799E => {
                edx = self.m.r32(ebp.wrapping_add(0xC));
                ecx = 0x102;
                edi = esp.wrapping_add(0x20);
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                eax = esp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                self.m.w32(esp.wrapping_add(0x44), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5079C9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff280(&mut r) { self.gen_bt.push(0x5079C9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5072E0, 0x5079C9);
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
            0x5079D2 => {
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                edx = self.m.r32(ebp.wrapping_add(0xC));
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                self.m.w32(esi.wrapping_add(0x14), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5079ED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff280(&mut r) { self.gen_bt.push(0x5079ED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5072E0, 0x5079ED);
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
            0x5079F6 => {
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(ebp.wrapping_add(0x10));
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x507A0A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff280(&mut r) { self.gen_bt.push(0x507A0A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5072E0, 0x507A0A);
                pc = 0x507A0A;
                continue;
            }
            0x507A0A => {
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

    /// WA 0x507a80 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_507a80(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x507A80, 0);
        let mut pc = 0x507A80u32;
        loop {
            match pc {
            0x507A80 => {
                eax = self.m.r32(esp.wrapping_add(4));
                fl_a = eax; fl_b = 0x7D6;
                eax = eax.wrapping_sub(0x7D6);
                if fl_a == fl_b { pc = 0x507AAF; continue; }
                pc = 0x507A8B;
                continue;
            }
            0x507A8B => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x507A95; continue; }
                pc = 0x507A90;
                continue;
            }
            0x507A90 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x507A95 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x128)); fl_b = 0;
                if fl_a != fl_b { pc = 0x507AA7; continue; }
                pc = 0x507A9E;
                continue;
            }
            0x507A9E => {
                fl_a = self.m.r32(ecx.wrapping_add(0x11C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x507A90; continue; }
                pc = 0x507AA7;
                continue;
            }
            0x507AA7 => {
                eax = 1;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x507AAF => {
                eax = self.m.r32(ecx.wrapping_add(0x138));
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x507ac0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_507ac0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x507AC0, 0);
        let mut pc = 0x507AC0u32;
        loop {
            match pc {
            0x507AC0 => {
                eax = self.m.r32(ecx.wrapping_add(0x144));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x507ad0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_507ad0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x507AD0, 0);
        let mut pc = 0x507AD0u32;
        loop {
            match pc {
            0x507AD0 => {
                eax = self.m.r32(ecx.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x3D;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x507AF1; continue; }
                pc = 0x507ADF;
                continue;
            }
            0x507ADF => {
                fl_a = self.m.r32(ecx.wrapping_add(0x11C)); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x507AF1; continue; }
                pc = 0x507AE8;
                continue;
            }
            0x507AE8 => {
                edx = self.m.r32(eax.wrapping_add(0xD780));
                self.m.w32(ecx.wrapping_add(0x74), (edx));
                pc = 0x507AF1;
                continue;
            }
            0x507AF1 => {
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

    /// WA 0x507b10 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_507b10(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x507B10, 0);
        let mut pc = 0x507B10u32;
        loop {
            match pc {
            0x507B10 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                fl_a = self.m.r32(esi.wrapping_add(0x118)); fl_b = 0;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x507B95; continue; }
                pc = 0x507B1C;
                continue;
            }
            0x507B1C => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x5CC));
                let addo = self.m.r32(eax.wrapping_add(0x45EC));
                ecx = ecx.wrapping_add(self.m.r32(eax.wrapping_add(0x45EC)));
                fl_a = ecx; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ecx.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                ecx = ecx.wrapping_add(0x3C6EF35F);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x45EC), (ecx));
                ebx = self.m.r32(esi.wrapping_add(0x194));
                eax = 0x57619F1;
                { let p = (eax as u64) * (ecx as u64); eax = p as u32; edx = (p >> 32) as u32; fl_a = (edx != 0) as u32; fl_b = 0; }
                fl_c = (edx >> (6 - 1)) & 1;
                edx = (edx >> (6 & 31));
                fl_a = edx; fl_b = 0;
                edx = edx.wrapping_mul(0xBB8);
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                fl_a = ebx; fl_b = 0xFFFFFFFF;
                self.m.w32(esi.wrapping_add(0x118), (ecx));
                if fl_a == fl_b { pc = 0x507B94; continue; }
                pc = 0x507B61;
                continue;
            }
            0x507B61 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(eax.wrapping_add(0x51C));
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x507B93; continue; }
                pc = 0x507B6F;
                continue;
            }
            0x507B6F => {
                ecx = self.m.r32(edi.wrapping_add(0x1C));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x507B82; continue; }
                pc = 0x507B76;
                continue;
            }
            0x507B76 => {
                eax = self.m.r32(edi.wrapping_add(0x20));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = ebx; fl_b = eax;
                if fl_a < fl_b { pc = 0x507B87; continue; }
                pc = 0x507B82;
                continue;
            }
            0x507B82 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x507B87);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x507B87); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x507B10, 0x507B87);
                pc = 0x507B87;
                continue;
            }
            0x507B87 => {
                ecx = self.m.r32(edi.wrapping_add(0x1C));
                edx = self.m.r32(esi.wrapping_add(0x118));
                self.m.w32(ecx.wrapping_add(ebx.wrapping_mul(4)), (edx));
                pc = 0x507B93;
                continue;
            }
            0x507B93 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x507B94;
                continue;
            }
            0x507B94 => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x507B95;
                continue;
            }
            0x507B95 => {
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

    /// WA 0x507ba0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_507ba0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x507BA0, 0);
        let mut pc = 0x507BA0u32;
        loop {
            match pc {
            0x507BA0 => {
                ecx = self.m.r32(eax.wrapping_add(0x51C));
                self.m.w32(ecx.wrapping_add(0x14), (0));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD9A1)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x507C12; continue; }
                pc = 0x507BB9;
                continue;
            }
            0x507BB9 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0xD990)); fl_b = edx;
                if fl_a <= fl_b { pc = 0x507C12; continue; }
                pc = 0x507BC3;
                continue;
            }
            0x507BC3 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x507BD0;
                continue;
            }
            0x507BD0 => {
                ecx = self.m.r32(eax.wrapping_add(0x514));
                fl_a = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(4))); fl_b = 0;
                ecx = ecx.wrapping_add(edx.wrapping_mul(4));
                if fl_a == fl_b { pc = 0x507C11; continue; }
                pc = 0x507BDF;
                continue;
            }
            0x507BDF => {
                ecx = self.m.r32(ecx);
                fl_a = self.m.r32(ecx.wrapping_add(0x118)); fl_b = 0;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x507C03; continue; }
                pc = 0x507BEA;
                continue;
            }
            0x507BEA => {
                edi = self.m.r32(eax.wrapping_add(0x51C));
                edi = self.m.r32(edi.wrapping_add(0x14));
                self.m.w32(ecx.wrapping_add(0x194), (edi));
                ecx = self.m.r32(eax.wrapping_add(0x51C));
                let addo = 1;
                { let v = (self.m.r32(ecx.wrapping_add(0x14)).wrapping_add(1)); self.m.w32(ecx.wrapping_add(0x14), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x14)); fl_b = addo;
                pc = 0x507C03;
                continue;
            }
            0x507C03 => {
                ecx = self.m.r32(eax.wrapping_add(0x24));
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0xD990));
                if fl_a < fl_b { pc = 0x507BD0; continue; }
                pc = 0x507C11;
                continue;
            }
            0x507C11 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x507C12;
                continue;
            }
            0x507C12 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x507c20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_507c20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x507C20, 0);
        let mut pc = 0x507C20u32;
        loop {
            match pc {
            0x507C20 => {
                ecx = self.m.r32(esi.wrapping_add(4));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x507C33; continue; }
                pc = 0x507C27;
                continue;
            }
            0x507C27 => {
                eax = self.m.r32(esi.wrapping_add(8));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = edi; fl_b = eax;
                if fl_a < fl_b { pc = 0x507C38; continue; }
                pc = 0x507C33;
                continue;
            }
            0x507C33 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x507C38);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x507C38); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x507C20, 0x507C38);
                pc = 0x507C38;
                continue;
            }
            0x507C38 => {
                eax = self.m.r32(esi.wrapping_add(4));
                eax = eax.wrapping_add(edi.wrapping_mul(4));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x507c40 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_507c40(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x507C40, 0);
        let mut pc = 0x507C40u32;
        loop {
            match pc {
            0x507C40 => {
                ecx = self.m.r32(esi.wrapping_add(4));
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                fl_a = ecx & ecx; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != 0 { pc = 0x507C54; continue; }
                pc = 0x507C50;
                continue;
            }
            0x507C50 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x507C5C;
                continue;
            }
            0x507C54 => {
                edx = self.m.r32(esi.wrapping_add(8));
                fl_a = edx; fl_b = ecx;
                edx = edx.wrapping_sub(ecx);
                fl_c = (((edx as i32) >> (2 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (2 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                pc = 0x507C5C;
                continue;
            }
            0x507C5C => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x507C81; continue; }
                pc = 0x507C60;
                continue;
            }
            0x507C60 => {
                eax = self.m.r32(esi.wrapping_add(0xC));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = edx; fl_b = eax;
                if fl_a >= fl_b { pc = 0x507C81; continue; }
                pc = 0x507C6C;
                continue;
            }
            0x507C6C => {
                eax = self.m.r32(esi.wrapping_add(8));
                ecx = self.m.r32(ebx);
                self.m.w32(eax, (ecx));
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_add(8), (eax));
                edi = self.m.r32(esp);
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
            0x507C81 => {
                edi = self.m.r32(esi.wrapping_add(8));
                fl_a = ecx; fl_b = edi;
                if fl_a <= fl_b { pc = 0x507C8D; continue; }
                pc = 0x507C88;
                continue;
            }
            0x507C88 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x507C8D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x507C8D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x507C40, 0x507C8D);
                pc = 0x507C8D;
                continue;
            }
            0x507C8D => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x14);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x507C9C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_56cec0(&mut r) { self.gen_bt.push(0x507C9C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x507C40, 0x507C9C);
                edi = self.m.r32(esp);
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

    /// WA 0x507cb0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_507cb0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x507CB0, 0);
        let mut pc = 0x507CB0u32;
        loop {
            match pc {
            0x507CB0 => {
                fl_a = esi & esi; fl_b = 0;
                eax = esi;
                ecx = edi;
                if fl_a == 0 { pc = 0x507CCF; continue; }
                pc = 0x507CB8;
                continue;
            }
            0x507CB8 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x507CC0;
                continue;
            }
            0x507CC0 => {
                ebx = self.m.r32(edx);
                self.m.w32(ecx, (ebx));
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x507CC0; continue; }
                pc = 0x507CCE;
                continue;
            }
            0x507CCE => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x507CCF;
                continue;
            }
            0x507CCF => {
                eax = edi.wrapping_add(esi.wrapping_mul(4));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x507ce0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_507ce0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x507CE0, 0);
        let mut pc = 0x507CE0u32;
        loop {
            match pc {
            0x507CE0 => {
                ecx = self.m.r32(eax.wrapping_add(0x5CC));
                let addo = self.m.r32(eax.wrapping_add(0x45EC));
                ecx = ecx.wrapping_add(self.m.r32(eax.wrapping_add(0x45EC)));
                fl_a = ecx; fl_b = addo;
                ecx = ecx.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                ecx = ecx.wrapping_add(0x3C6EF35F);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x45EC), (ecx));
                eax = (ecx & 0xFFFF);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x507d10 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_507d10(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x507D10, 0);
        let mut pc = 0x507D10u32;
        loop {
            match pc {
            0x507D10 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B76B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x40C;
                esp = esp.wrapping_sub(0x40C);
                eax = self.m.r32(esp.wrapping_add(0x420));
                edx = self.m.r32(esp.wrapping_add(0x41C));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = ecx;
                ecx = self.m.r32(eax);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x1C), (ebp));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x507D4E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fed50(&mut r) { self.gen_bt.push(0x507D4E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x507D10, 0x507D4E);
                esi = self.m.r32(esp.wrapping_add(0x430));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x420), (ebx));
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                let addo = 0x4628;
                eax = eax.wrapping_add(0x4628);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebp, (0x664438));
                let addo = 7;
                { let v = (self.m.r32(eax.wrapping_add(0x2C7C)).wrapping_add(7)); self.m.w32(eax.wrapping_add(0x2C7C), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x2C7C)); fl_b = addo;
                self.m.w32(ebp.wrapping_add(0x20), (0xB));
                eax = self.m.r32(esi);
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x507DAA; continue; }
                pc = 0x507D81;
                continue;
            }
            0x507D81 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                edx = ebx.wrapping_add(0x14);
                self.m.w32(esp.wrapping_add(0x14), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x507D90);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x507D90); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x507D10, 0x507D90);
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x507DAA; continue; }
                pc = 0x507D94;
                continue;
            }
            0x507D94 => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x507DAA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x507DAA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x507D10, 0x507DAA);
                pc = 0x507DAA;
                continue;
            }
            0x507DAA => {
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x3600));
                let addo = 0x600;
                eax = eax.wrapping_add(0x600);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = ebx;
                if fl_a != fl_b { pc = 0x507DC1; continue; }
                pc = 0x507DBC;
                continue;
            }
            0x507DBC => {
                ecx = ecx | 0xFFFFFFFF;
                fl_a = ecx; fl_b = 0;
                pc = 0x507DEE;
                continue;
            }
            0x507DC1 => {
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
                pc = 0x507DEE;
                continue;
            }
            0x507DEE => {
                eax = self.m.r32(esp.wrapping_add(0x430));
                self.m.w32(ebp.wrapping_add(0x12C), (ecx));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebp.wrapping_add(0x130);
                ecx = 0xB;
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                esi = self.m.r32(esp.wrapping_add(0x430));
                edi = ebp.wrapping_add(0x15C);
                ecx = 0x5E;
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                self.m.w32(ebp.wrapping_add(0x39C), (ebx));
                self.m.w32(ebp.wrapping_add(0x3A0), (ebx));
                self.m.w32(ebp.wrapping_add(0x120), (ebx));
                self.m.w32(ebp.wrapping_add(0x124), (ebx));
                self.m.w32(ebp.wrapping_add(0x3D0), (ebx));
                self.m.w32(ebp.wrapping_add(0x38C), (ebx));
                self.m.w32(ebp.wrapping_add(0x390), (ebx));
                self.m.w32(ebp.wrapping_add(0x388), (1));
                fl_a = self.m.r32(eax.wrapping_add(0x20)); fl_b = ebx;
                edi = ebp.wrapping_add(0x2D4);
                ecx = 0x2A;
                if fl_a == fl_b { pc = 0x507E7E; continue; }
                pc = 0x507E61;
                continue;
            }
            0x507E61 => {
                esi = ebp.wrapping_add(0x22C);
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                eax = self.m.r32(eax.wrapping_add(0x20));
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = self.m.r32(ebp.wrapping_add(0x2E8)) as i32 as i64; if d == 0 { return Err(Gap::Insn(0x507E70)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                let addo = edx;
                { let v = (self.m.r32(ebp.wrapping_add(0x2EC)).wrapping_add(edx)); self.m.w32(ebp.wrapping_add(0x2EC), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0x2EC)); fl_b = addo;
                pc = 0x507EBD;
                continue;
            }
            0x507E7E => {
                eax = self.m.r32(ebp.wrapping_add(0x214));
                fl_a = eax; fl_b = ebx;
                esi = ebp.wrapping_add(0x168);
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                if fl_a == fl_b { pc = 0x507EBD; continue; }
                pc = 0x507E90;
                continue;
            }
            0x507E90 => {
                esi = self.m.r32(ebp.wrapping_add(0x13C));
                edi = self.m.r32(ebp.wrapping_add(0x138));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x507EB0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546e20(&mut r) { self.gen_bt.push(0x507EB0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x507D10, 0x507EB0);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x507EBD; continue; }
                pc = 0x507EB4;
                continue;
            }
            0x507EB4 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x507EBD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546eb0(&mut r) { self.gen_bt.push(0x507EBD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x507D10, 0x507EBD);
                pc = 0x507EBD;
                continue;
            }
            0x507EBD => {
                fl_a = self.m.r32(ebp.wrapping_add(0x32C)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x507F04; continue; }
                pc = 0x507EC5;
                continue;
            }
            0x507EC5 => {
                eax = self.m.r32(ebp.wrapping_add(0x130));
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x507F04; continue; }
                pc = 0x507ECF;
                continue;
            }
            0x507ECF => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x14);
                self.m.w32(esp.wrapping_add(0x18), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x507EDE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x507EDE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x507D10, 0x507EDE);
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x507EF8; continue; }
                pc = 0x507EE2;
                continue;
            }
            0x507EE2 => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp.wrapping_add(0x14);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x52; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x507EF8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x507EF8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x507D10, 0x507EF8);
                pc = 0x507EF8;
                continue;
            }
            0x507EF8 => {
                self.m.w32(ebp.wrapping_add(0x3A8), (1));
                pc = 0x507F0A;
                continue;
            }
            0x507F04 => {
                self.m.w32(ebp.wrapping_add(0x3A8), (ebx));
                pc = 0x507F0A;
                continue;
            }
            0x507F0A => {
                fl_a = self.m.r32(ebp.wrapping_add(0x318)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x507F22; continue; }
                pc = 0x507F12;
                continue;
            }
            0x507F12 => {
                eax = self.m.r32(esp.wrapping_add(0x434));
                ecx = self.m.r32(eax.wrapping_add(0x28));
                self.m.w32(ebp.wrapping_add(0x318), (ecx));
                pc = 0x507F22;
                continue;
            }
            0x507F22 => {
                eax = self.m.r32(ebp.wrapping_add(0x330));
                fl_a = eax; fl_b = 2;
                if fl_a == fl_b { pc = 0x507F32; continue; }
                pc = 0x507F2D;
                continue;
            }
            0x507F2D => {
                fl_a = eax; fl_b = 5;
                if fl_a != fl_b { pc = 0x507F4A; continue; }
                pc = 0x507F32;
                continue;
            }
            0x507F32 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x338)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x507F4A; continue; }
                pc = 0x507F3A;
                continue;
            }
            0x507F3A => {
                edx = self.m.r32(esp.wrapping_add(0x434));
                eax = self.m.r32(edx.wrapping_add(0x24));
                self.m.w32(ebp.wrapping_add(0x338), (eax));
                pc = 0x507F4A;
                continue;
            }
            0x507F4A => {
                ecx = self.m.r32(ebp.wrapping_add(0x2C));
                self.m.w32(ebp.wrapping_add(0x100), (ebx));
                self.m.w32(ebp.wrapping_add(0xFC), (ebx));
                self.m.w32(ebp.wrapping_add(0x10C), (ebx));
                self.m.w32(ebp.wrapping_add(0x384), (ebx));
                self.m.w32(ebp.wrapping_add(0x3C8), (1));
                self.m.w32(ebp.wrapping_add(0x3AC), (ebx));
                self.m.w32(ebp.wrapping_add(0x3B0), (ebx));
                self.m.w32(ebp.wrapping_add(0x114), (ebx));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0xD2;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x507F9E; continue; }
                pc = 0x507F90;
                continue;
            }
            0x507F90 => {
                self.m.w32(ebp.wrapping_add(0x118), (ebx));
                self.m.w32(ebp.wrapping_add(0x11C), (ebx));
                pc = 0x507FB2;
                continue;
            }
            0x507F9E => {
                self.m.w32(ebp.wrapping_add(0x118), (0x8000));
                self.m.w32(ebp.wrapping_add(0x11C), (8));
                pc = 0x507FB2;
                continue;
            }
            0x507FB2 => {
                eax = self.m.r32(ebp.wrapping_add(0x318));
                ecx = self.m.r32(ebp.wrapping_add(0x328));
                self.m.w32(ebp.wrapping_add(0x37C), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x13C));
                let addo = self.m.r32(ebp.wrapping_add(0x138));
                eax = eax.wrapping_add(self.m.r32(ebp.wrapping_add(0x138)));
                fl_a = eax; fl_b = addo;
                self.m.w32(ebp.wrapping_add(0x380), (ecx));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 0xFF;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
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
                ecx = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x10000);
                edi = ebp;
                self.m.w32(ebp.wrapping_add(0x398), (ebx));
                self.m.w32(ebp.wrapping_add(0x394), (ebx));
                self.m.w32(ebp.wrapping_add(0x3CC), (ebx));
                self.m.w32(ebp.wrapping_add(0x128), (ecx));
                self.m.w32(ebp.wrapping_add(0x110), (ebx));
                self.m.w32(ebp.wrapping_add(0x3A4), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50802B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5089d0(&mut r) { self.gen_bt.push(0x50802B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x507D10, 0x50802B);
                eax = self.m.r32(ebp.wrapping_add(0x2D4));
                eax = eax | 2;
                fl_a = eax; fl_b = 0;
                self.m.w32(ebp.wrapping_add(0x34), (eax));
                eax = self.m.r32(esp.wrapping_add(0x434));
                self.m.w32(ebp.wrapping_add(0x4C), (0x10000));
                ecx = self.m.r32(eax.wrapping_add(0x14));
                edx = self.m.r32(eax.wrapping_add(0x10));
                self.m.w32(ebp.wrapping_add(0x94), (ecx));
                ecx = self.m.r32(ebp.wrapping_add(0x330));
                let addo = 0xFFFFFFFF;
                ecx = ecx.wrapping_add(0xFFFFFFFF);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 4;
                self.m.w32(ebp.wrapping_add(0x90), (edx));
                self.m.w32(ebp.wrapping_add(0x6C), (0x9999));
                if fl_a > fl_b { pc = 0x50817C; continue; }
                pc = 0x508070;
                continue;
            }
            0x508070 => {
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x508300));
                continue;
            }
            0x508077 => {
                fl_a = self.m.r32(eax.wrapping_add(0x10)); fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x508086; continue; }
                pc = 0x50807C;
                continue;
            }
            0x50807C => {
                self.m.w32(ebp.wrapping_add(0x3C8), (0xFFFFFFFF));
                pc = 0x508086;
                continue;
            }
            0x508086 => {
                self.m.w32(ebp.wrapping_add(0x70), (ebx));
                self.m.w32(ebp.wrapping_add(0x6C), (ebx));
                self.m.w32(ebp.wrapping_add(0x74), (ebx));
                fl_a = self.m.r32(eax.wrapping_add(0x20)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x5080B4; continue; }
                pc = 0x508094;
                continue;
            }
            0x508094 => {
                edx = self.m.r32(ebp.wrapping_add(0x3C8));
                fl_c = ((edx as u64) >> (32 - 17)) as u32 & 1;
                edx = edx.wrapping_shl(0x11 & 31);
                fl_a = edx; fl_b = 0;
                eax = 0xFFF80000;
                let addo = eax;
                { let v = (self.m.r32(ebp.wrapping_add(0x13C)).wrapping_add(eax)); self.m.w32(ebp.wrapping_add(0x13C), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0x13C)); fl_b = addo;
                self.m.w32(ebp.wrapping_add(0x90), (edx));
                self.m.w32(ebp.wrapping_add(0x94), (eax));
                pc = 0x5080B4;
                continue;
            }
            0x5080B4 => {
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x20));
                eax = (((self.m.r16(ebp.wrapping_add(0x13E)) as u32) as u16 as i16 as i32) as u32);
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (((self.m.r16(ebp.wrapping_add(0x13A)) as u32) as u16 as i16 as i32) as u32);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5080D3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5080D3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x507D10, 0x5080D3);
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5080DC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe0d0(&mut r) { self.gen_bt.push(0x5080DC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x507D10, 0x5080DC);
                pc = 0x50817C;
                continue;
            }
            0x5080E1 => {
                ecx = self.m.r32(ebp.wrapping_add(0x338));
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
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
                self.m.w32(ebp.wrapping_add(0x70), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD785)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x508144; continue; }
                pc = 0x50810C;
                continue;
            }
            0x50810C => {
                ecx = (self.m.r8(eax.wrapping_add(0xD784)) as u32);
                ecx = ecx.wrapping_mul(self.m.r32(ebp.wrapping_add(0x33C)));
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
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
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
                self.m.w32(ebp.wrapping_add(0x74), (eax));
                pc = 0x50817C;
                continue;
            }
            0x508144 => {
                ecx = self.m.r32(eax.wrapping_add(0xD780));
                ecx = ecx.wrapping_mul(self.m.r32(ebp.wrapping_add(0x33C)));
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
                self.m.w32(ebp.wrapping_add(0x74), (eax));
                pc = 0x50817C;
                continue;
            }
            0x508167 => {
                fl_a = self.m.r32(eax.wrapping_add(0x10)); fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x508176; continue; }
                pc = 0x50816C;
                continue;
            }
            0x50816C => {
                self.m.w32(ebp.wrapping_add(0x3C8), (0xFFFFFFFF));
                pc = 0x508176;
                continue;
            }
            0x508176 => {
                self.m.w32(ebp.wrapping_add(0x70), (ebx));
                self.m.w32(ebp.wrapping_add(0x74), (ebx));
                pc = 0x50817C;
                continue;
            }
            0x50817C => {
                ecx = self.m.r32(ebp.wrapping_add(0x304));
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ecx = self.m.r32(ebp.wrapping_add(0x308));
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
                self.m.w32(ebp.wrapping_add(0x58), (eax));
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ecx = self.m.r32(ebp.wrapping_add(0x310));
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
                edi = self.m.r32(ebp.wrapping_add(0x13C));
                self.m.w32(ebp.wrapping_add(0x5C), (eax));
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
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
                edx = self.m.r32(ebp.wrapping_add(0x138));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebp;
                self.m.w32(ebp.wrapping_add(0x60), (eax));
                self.m.w32(ebp.wrapping_add(0x40), (ebx));
                self.m.w32(ebp.wrapping_add(0x3C), (1));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5081F1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x5081F1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x507D10, 0x5081F1);
                fl_a = eax & eax; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a != 0 { pc = 0x508250; continue; }
                pc = 0x5081F6;
                continue;
            }
            0x5081F6 => {
                eax = self.m.r32(ebp.wrapping_add(0x13C));
                ecx = self.m.r32(ebp.wrapping_add(0x138));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50820B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_509ac0(&mut r) { self.gen_bt.push(0x50820B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x507D10, 0x50820B);
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                fl_a = (((self.m.r8(eax.wrapping_add(0x7E2A)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x50823F; continue; }
                pc = 0x508216;
                continue;
            }
            0x508216 => {
                ecx = 0xFFFFFFF4;
                fl_a = self.m.r32(eax.wrapping_add(0x5DC)); fl_b = ecx;
                edx = 0xC;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50822E; continue; }
                pc = 0x508228;
                continue;
            }
            0x508228 => {
                self.m.w32(eax.wrapping_add(0x5DC), (edx));
                pc = 0x50822E;
                continue;
            }
            0x50822E => {
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x7E48)); fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50823F; continue; }
                pc = 0x508239;
                continue;
            }
            0x508239 => {
                self.m.w32(eax.wrapping_add(0x7E48), (edx));
                pc = 0x50823F;
                continue;
            }
            0x50823F => {
                edx = self.m.r32(ebp);
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50824B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50824B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x507D10, 0x50824B);
                pc = 0x5082E2;
                continue;
            }
            0x508250 => {
                eax = self.m.r32(ebp.wrapping_add(0x330));
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 4;
                if fl_a > fl_b { pc = 0x50829E; continue; }
                pc = 0x50825E;
                continue;
            }
            0x50825E => {
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x508314));
                continue;
            }
            0x508265 => {
                ecx = self.m.r32(ebp.wrapping_add(0x2D4));
                ecx = ecx | 0x400002;
                fl_a = ecx; fl_b = 0;
                pc = 0x50829B;
                continue;
            }
            0x508273 => {
                edx = self.m.r32(ebp.wrapping_add(0x334));
                edx = edx | self.m.r32(ebp.wrapping_add(0x2D4));
                fl_a = edx; fl_b = 0;
                self.m.w32(ebp.wrapping_add(0x34), (edx));
                pc = 0x50829E;
                continue;
            }
            0x508284 => {
                eax = self.m.r32(ebp.wrapping_add(0x334));
                eax = eax | self.m.r32(ebp.wrapping_add(0x2D4));
                fl_a = eax; fl_b = 0;
                self.m.w32(ebp.wrapping_add(0x34), (eax));
                pc = 0x50829E;
                continue;
            }
            0x508295 => {
                ecx = self.m.r32(ebp.wrapping_add(0x2D4));
                pc = 0x50829B;
                continue;
            }
            0x50829B => {
                self.m.w32(ebp.wrapping_add(0x34), (ecx));
                pc = 0x50829E;
                continue;
            }
            0x50829E => {
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                ecx = 0xFFFFFFF4;
                fl_a = self.m.r32(eax.wrapping_add(0x5DC)); fl_b = ecx;
                edx = 0xC;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5082B9; continue; }
                pc = 0x5082B3;
                continue;
            }
            0x5082B3 => {
                self.m.w32(eax.wrapping_add(0x5DC), (edx));
                pc = 0x5082B9;
                continue;
            }
            0x5082B9 => {
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x7E48)); fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5082CA; continue; }
                pc = 0x5082C4;
                continue;
            }
            0x5082C4 => {
                self.m.w32(eax.wrapping_add(0x7E48), (edx));
                pc = 0x5082CA;
                continue;
            }
            0x5082CA => {
                edx = self.m.r32(ebp.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD973)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x5082E2; continue; }
                pc = 0x5082D8;
                continue;
            }
            0x5082D8 => {
                self.m.w32(ebp.wrapping_add(0xAC), (0xFFFFFFFF));
                pc = 0x5082E2;
                continue;
            }
            0x5082E2 => {
                ecx = self.m.r32(esp.wrapping_add(0x418));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x418;
                esp = esp.wrapping_add(0x418);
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
