//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x5902e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5902e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5902E0, 0);
        let mut pc = 0x5902E0u32;
        loop {
            match pc {
            0x5902E0 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                edx = 0;
                fl_a = 0; fl_b = 0;
                { let n = ((edx as u64) << 32) | eax as u64; let d = ecx as u64; if d == 0 { return Err(Gap::Insn(0x5902E5)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                fl_a = eax; fl_b = 4;
                if fl_a >= fl_b { pc = 0x59031B; continue; }
                pc = 0x5902EF;
                continue;
            }
            0x5902EF => {
                eax = esp;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(8);
                self.m.w32(esp.wrapping_add(4), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x590304);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1321(&mut r) { self.gen_bt.push(0x590304); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5902E0, 0x590304);
                { let v = 0x681DA8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(8);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0xC), (0x622BC4));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59031B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8c87(&mut r) { self.gen_bt.push(0x59031B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5902E0, 0x59031B);
                pc = 0x59031B;
                continue;
            }
            0x59031B => {
                edx = ecx.wrapping_mul(4);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x590328);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ab8(&mut r) { self.gen_bt.push(0x590328); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5902E0, 0x590328);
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

    /// WA 0x5913f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5913f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5913F0, 0);
        let mut pc = 0x5913F0u32;
        loop {
            match pc {
            0x5913F0 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x80000000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi, (0));
                self.m.w32(esi.wrapping_add(4), (0));
                self.m.w32(esi.wrapping_add(0xC), (0));
                let tgt = self.m.r32(0x61A388);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59141A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x59141A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5913F0, 0x59141A);
                fl_a = eax; fl_b = 0xFFFFFFFF;
                self.m.w32(esi, (eax));
                if fl_a == fl_b { pc = 0x59145A; continue; }
                pc = 0x591421;
                continue;
            }
            0x591421 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A368);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59142A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x59142A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5913F0, 0x59142A);
                ecx = self.m.r32(esi);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(8), (eax));
                let tgt = self.m.r32(0x61A130);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59143F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x59143F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5913F0, 0x59143F);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(4), (eax));
                if fl_a == 0 { pc = 0x59145A; continue; }
                pc = 0x591446;
                continue;
            }
            0x591446 => {
                edx = self.m.r32(esi.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A134);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x591457);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x591457); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5913F0, 0x591457);
                self.m.w32(esi.wrapping_add(0xC), (eax));
                pc = 0x59145A;
                continue;
            }
            0x59145A => {
                eax = esi;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x591580 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_591580(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x591580, 0);
        let mut pc = 0x591580u32;
        loop {
            match pc {
            0x591580 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x591584;
                continue;
            }
            0x591584 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                eax = edi;
                eax = eax & 1;
                fl_a = eax; fl_b = 0;
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                ecx = ecx.wrapping_add(0xFFFFFFFF).wrapping_add((fl_a < fl_b) as u32);
                eax = !eax;
                eax = eax & 0xD7870F42;
                fl_a = eax; fl_b = 0;
                ecx = !ecx;
                ecx = ecx & 0xC96C5795;
                fl_a = ecx; fl_b = 0;
                esi = edi;
                esi = (esi >> 1) | (edx.wrapping_shl(31));
                fl_a = esi; fl_b = 0;
                eax = eax ^ esi;
                fl_a = eax; fl_b = 0;
                fl_c = (edx >> (1 - 1)) & 1;
                edx = (edx >> (1 & 31));
                fl_a = edx; fl_b = 0;
                ecx = ecx ^ edx;
                fl_a = ecx; fl_b = 0;
                esi = 0;
                fl_a = 0; fl_b = 0;
                edx = eax;
                edx = edx & 1;
                fl_a = edx; fl_b = 0;
                let addo = 0xFFFFFFFF;
                edx = edx.wrapping_add(0xFFFFFFFF);
                fl_a = edx; fl_b = addo;
                esi = esi.wrapping_add(0xFFFFFFFF).wrapping_add((fl_a < fl_b) as u32);
                eax = (eax >> 1) | (ecx.wrapping_shl(31));
                fl_a = eax; fl_b = 0;
                edx = !edx;
                edx = edx & 0xD7870F42;
                fl_a = edx; fl_b = 0;
                edx = edx ^ eax;
                fl_a = edx; fl_b = 0;
                fl_c = (ecx >> (1 - 1)) & 1;
                ecx = (ecx >> (1 & 31));
                fl_a = ecx; fl_b = 0;
                esi = !esi;
                esi = esi & 0xC96C5795;
                fl_a = esi; fl_b = 0;
                esi = esi ^ ecx;
                fl_a = esi; fl_b = 0;
                eax = edx;
                eax = eax & 1;
                fl_a = eax; fl_b = 0;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                ecx = ecx.wrapping_add(0xFFFFFFFF).wrapping_add((fl_a < fl_b) as u32);
                edx = (edx >> 1) | (esi.wrapping_shl(31));
                fl_a = edx; fl_b = 0;
                eax = !eax;
                eax = eax & 0xD7870F42;
                fl_a = eax; fl_b = 0;
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_c = (esi >> (1 - 1)) & 1;
                esi = (esi >> (1 & 31));
                fl_a = esi; fl_b = 0;
                ecx = !ecx;
                ecx = ecx & 0xC96C5795;
                fl_a = ecx; fl_b = 0;
                ecx = ecx ^ esi;
                fl_a = ecx; fl_b = 0;
                edx = eax;
                edx = edx & 1;
                fl_a = edx; fl_b = 0;
                esi = 0;
                fl_a = 0; fl_b = 0;
                let addo = 0xFFFFFFFF;
                edx = edx.wrapping_add(0xFFFFFFFF);
                fl_a = edx; fl_b = addo;
                esi = esi.wrapping_add(0xFFFFFFFF).wrapping_add((fl_a < fl_b) as u32);
                eax = (eax >> 1) | (ecx.wrapping_shl(31));
                fl_a = eax; fl_b = 0;
                edx = !edx;
                edx = edx & 0xD7870F42;
                fl_a = edx; fl_b = 0;
                edx = edx ^ eax;
                fl_a = edx; fl_b = 0;
                esi = !esi;
                fl_c = (ecx >> (1 - 1)) & 1;
                ecx = (ecx >> (1 & 31));
                fl_a = ecx; fl_b = 0;
                esi = esi & 0xC96C5795;
                fl_a = esi; fl_b = 0;
                esi = esi ^ ecx;
                fl_a = esi; fl_b = 0;
                eax = edx;
                eax = eax & 1;
                fl_a = eax; fl_b = 0;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                ecx = ecx.wrapping_add(0xFFFFFFFF).wrapping_add((fl_a < fl_b) as u32);
                edx = (edx >> 1) | (esi.wrapping_shl(31));
                fl_a = edx; fl_b = 0;
                eax = !eax;
                eax = eax & 0xD7870F42;
                fl_a = eax; fl_b = 0;
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_c = (esi >> (1 - 1)) & 1;
                esi = (esi >> (1 & 31));
                fl_a = esi; fl_b = 0;
                ecx = !ecx;
                ecx = ecx & 0xC96C5795;
                fl_a = ecx; fl_b = 0;
                ecx = ecx ^ esi;
                fl_a = ecx; fl_b = 0;
                edx = eax;
                edx = edx & 1;
                fl_a = edx; fl_b = 0;
                esi = 0;
                fl_a = 0; fl_b = 0;
                let addo = 0xFFFFFFFF;
                edx = edx.wrapping_add(0xFFFFFFFF);
                fl_a = edx; fl_b = addo;
                esi = esi.wrapping_add(0xFFFFFFFF).wrapping_add((fl_a < fl_b) as u32);
                eax = (eax >> 1) | (ecx.wrapping_shl(31));
                fl_a = eax; fl_b = 0;
                edx = !edx;
                esi = !esi;
                edx = edx & 0xD7870F42;
                fl_a = edx; fl_b = 0;
                edx = edx ^ eax;
                fl_a = edx; fl_b = 0;
                esi = esi & 0xC96C5795;
                fl_a = esi; fl_b = 0;
                fl_c = (ecx >> (1 - 1)) & 1;
                ecx = (ecx >> (1 & 31));
                fl_a = ecx; fl_b = 0;
                esi = esi ^ ecx;
                fl_a = esi; fl_b = 0;
                eax = edx;
                eax = eax & 1;
                fl_a = eax; fl_b = 0;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                ecx = ecx.wrapping_add(0xFFFFFFFF).wrapping_add((fl_a < fl_b) as u32);
                edx = (edx >> 1) | (esi.wrapping_shl(31));
                fl_a = edx; fl_b = 0;
                eax = !eax;
                eax = eax & 0xD7870F42;
                fl_a = eax; fl_b = 0;
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_c = (esi >> (1 - 1)) & 1;
                esi = (esi >> (1 & 31));
                fl_a = esi; fl_b = 0;
                ecx = !ecx;
                ecx = ecx & 0xC96C5795;
                fl_a = ecx; fl_b = 0;
                ecx = ecx ^ esi;
                fl_a = ecx; fl_b = 0;
                esi = 0;
                fl_a = 0; fl_b = 0;
                edx = eax;
                edx = edx & 1;
                fl_a = edx; fl_b = 0;
                let addo = 0xFFFFFFFF;
                edx = edx.wrapping_add(0xFFFFFFFF);
                fl_a = edx; fl_b = addo;
                esi = esi.wrapping_add(0xFFFFFFFF).wrapping_add((fl_a < fl_b) as u32);
                eax = (eax >> 1) | (ecx.wrapping_shl(31));
                fl_a = eax; fl_b = 0;
                edx = !edx;
                esi = !esi;
                edx = edx & 0xD7870F42;
                fl_a = edx; fl_b = 0;
                esi = esi & 0xC96C5795;
                fl_a = esi; fl_b = 0;
                fl_c = (ecx >> (1 - 1)) & 1;
                ecx = (ecx >> (1 & 31));
                fl_a = ecx; fl_b = 0;
                edx = edx ^ eax;
                fl_a = edx; fl_b = 0;
                esi = esi ^ ecx;
                fl_a = esi; fl_b = 0;
                self.m.w32(edi.wrapping_mul(8).wrapping_add(0x778C28), (edx));
                self.m.w32(edi.wrapping_mul(8).wrapping_add(0x778C2C), (esi));
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = 0x100;
                if fl_a < fl_b { pc = 0x591584; continue; }
                pc = 0x5916D9;
                continue;
            }
            0x5916D9 => {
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

    /// WA 0x5916e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5916e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5916E0, 0);
        let mut pc = 0x5916E0u32;
        loop {
            match pc {
            0x5916E0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                edx = edx | 0xFFFFFFFF;
                fl_a = edx; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                if fl_a == 0 { pc = 0x591722; continue; }
                pc = 0x5916F0;
                continue;
            }
            0x5916F0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5916F1;
                continue;
            }
            0x5916F1 => {
                ecx = (self.m.r8(edi) as u32);
                ecx = ecx ^ eax;
                fl_a = ecx; fl_b = 0;
                eax = (eax >> 8) | (edx.wrapping_shl(24));
                fl_a = eax; fl_b = 0;
                ecx = ecx & 0xFF;
                fl_a = ecx; fl_b = 0;
                ebx = eax;
                eax = ecx;
                ebx = ebx ^ self.m.r32(eax.wrapping_mul(8).wrapping_add(0x778C28));
                fl_a = ebx; fl_b = 0;
                fl_c = (edx >> (8 - 1)) & 1;
                edx = (edx >> (8 & 31));
                fl_a = edx; fl_b = 0;
                edx = edx ^ self.m.r32(eax.wrapping_mul(8).wrapping_add(0x778C2C));
                fl_a = edx; fl_b = 0;
                fl_a = esi; fl_b = 1;
                esi = esi.wrapping_sub(1);
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                eax = ebx;
                if fl_a != 0 { pc = 0x5916F1; continue; }
                pc = 0x591721;
                continue;
            }
            0x591721 => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x591722;
                continue;
            }
            0x591722 => {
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

    /// WA 0x591730 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_591730(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x591730, 0);
        let mut pc = 0x591730u32;
        loop {
            match pc {
            0x591730 => {
                fl_a = esp; fl_b = 0x18;
                esp = esp.wrapping_sub(0x18);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esp.wrapping_add(0x10);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59173F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5913f0(&mut r) { self.gen_bt.push(0x59173F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x591730, 0x59173F);
                ebx = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a != 0 { pc = 0x59176E; continue; }
                pc = 0x591747;
                continue;
            }
            0x591747 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                fl_a = eax & eax; fl_b = 0;
                esi = self.m.r32(0x61A378);
                if fl_a == 0 { pc = 0x591758; continue; }
                pc = 0x591755;
                continue;
            }
            0x591755 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x591758);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x591758); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x591730, 0x591758);
                pc = 0x591758;
                continue;
            }
            0x591758 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x591763; continue; }
                pc = 0x591760;
                continue;
            }
            0x591760 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x591763);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x591763); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x591730, 0x591763);
                pc = 0x591763;
                continue;
            }
            0x591763 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                edx = 0;
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x59176E => {
                fl_a = self.m.r32(0x7A0EC4); fl_b = 0;
                if fl_a != fl_b { pc = 0x591786; continue; }
                pc = 0x591777;
                continue;
            }
            0x591777 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59177C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_591580(&mut r) { self.gen_bt.push(0x59177C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x591730, 0x59177C);
                self.m.w32(0x7A0EC4, (1));
                pc = 0x591786;
                continue;
            }
            0x591786 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x591791);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5916e0(&mut r) { self.gen_bt.push(0x591791); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x591730, 0x591791);
                esi = eax;
                edi = edx;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = !esi;
                edi = !edi;
                let tgt = self.m.r32(0x61A138);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5917A0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5917A0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x591730, 0x5917A0);
                eax = self.m.r32(esp.wrapping_add(0x14));
                fl_a = eax & eax; fl_b = 0;
                ebx = self.m.r32(0x61A378);
                if fl_a == 0 { pc = 0x5917B1; continue; }
                pc = 0x5917AE;
                continue;
            }
            0x5917AE => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5917B1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5917B1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x591730, 0x5917B1);
                pc = 0x5917B1;
                continue;
            }
            0x5917B1 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5917BC; continue; }
                pc = 0x5917B9;
                continue;
            }
            0x5917B9 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5917BC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5917BC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x591730, 0x5917BC);
                pc = 0x5917BC;
                continue;
            }
            0x5917BC => {
                edx = edi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x591c50 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_591c50(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x591C50, 0);
        let mut pc = 0x591C50u32;
        loop {
            match pc {
            0x591C50 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = eax.wrapping_add(0x100);
                edi = eax;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi; fl_b = edx;
                edi = edi.wrapping_sub(edx);
                pc = 0x591C60;
                continue;
            }
            0x591C60 => {
                esi = edx.wrapping_add(ecx.wrapping_mul(1));
                self.m.w8(edi.wrapping_add(esi.wrapping_mul(1)), ((ecx & 0xFF)) as u8);
                self.m.w8(esi, ((ecx & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 0x80;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x591C60; continue; }
                pc = 0x591C73;
                continue;
            }
            0x591C73 => {
                fl_a = ecx; fl_b = 0x100;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x591C97; continue; }
                pc = 0x591C7D;
                continue;
            }
            0x591C7D => {
                pc = 0x591C80;
                continue;
            }
            0x591C80 => {
                self.m.w8(edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(0x100), (0x7F) as u8);
                self.m.w8(edx.wrapping_add(ecx.wrapping_mul(1)), (0x3F) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 0x100;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x591C80; continue; }
                pc = 0x591C97;
                continue;
            }
            0x591C97 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x591de0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_591de0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x591DE0, 0);
        let mut pc = 0x591DE0u32;
        loop {
            match pc {
            0x591DE0 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x591DE5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_591c50(&mut r) { self.gen_bt.push(0x591DE5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x591DE0, 0x591DE5);
                ecx = 0x9F;
                pc = 0x591DF0;
                continue;
            }
            0x591DF0 => {
                fl_a = ecx; fl_b = 0xBF;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x591E10; continue; }
                pc = 0x591DF8;
                continue;
            }
            0x591DF8 => {
                fl_a = ecx; fl_b = 0x9F;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x591E08; continue; }
                pc = 0x591E00;
                continue;
            }
            0x591E00 => {
                fl_a = ecx; fl_b = 0xA1;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x591E10; continue; }
                pc = 0x591E08;
                continue;
            }
            0x591E08 => {
                fl_a = ecx; fl_b = 0xA3;
                if fl_a != fl_b { pc = 0x591E1A; continue; }
                pc = 0x591E10;
                continue;
            }
            0x591E10 => {
                self.m.w8(ecx.wrapping_add(eax.wrapping_mul(1)), ((ecx & 0xFF)) as u8);
                self.m.w8(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x100), ((ecx & 0xFF)) as u8);
                pc = 0x591E1A;
                continue;
            }
            0x591E1A => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 0x100;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x591DF0; continue; }
                pc = 0x591E25;
                continue;
            }
            0x591E25 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x591e30 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_591e30(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x591E30, 0);
        let mut pc = 0x591E30u32;
        loop {
            match pc {
            0x591E30 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x591E35);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_591c50(&mut r) { self.gen_bt.push(0x591E35); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x591E30, 0x591E35);
                self.m.w8(eax.wrapping_add(0xA0), (0xA0) as u8);
                self.m.w8(eax.wrapping_add(0xC1), (0xC1) as u8);
                self.m.w8(eax.wrapping_add(0xC2), (0xC2) as u8);
                self.m.w8(eax.wrapping_add(0xC4), (0xC4) as u8);
                self.m.w8(eax.wrapping_add(0xC7), (0xC7) as u8);
                self.m.w8(eax.wrapping_add(0xC9), (0xC9) as u8);
                self.m.w8(eax.wrapping_add(0xCB), (0xCB) as u8);
                self.m.w8(eax.wrapping_add(0xCD), (0xCD) as u8);
                self.m.w8(eax.wrapping_add(0xCE), (0xCE) as u8);
                self.m.w8(eax.wrapping_add(0xD3), (0xD3) as u8);
                self.m.w8(eax.wrapping_add(0xD4), (0xD4) as u8);
                self.m.w8(eax.wrapping_add(0xD5), (0xB5) as u8);
                self.m.w8(eax.wrapping_add(0xD6), (0xD6) as u8);
                self.m.w8(eax.wrapping_add(0xD7), (0xD7) as u8);
                self.m.w8(eax.wrapping_add(0xDA), (0xDA) as u8);
                self.m.w8(eax.wrapping_add(0xDB), (0xB7) as u8);
                self.m.w8(eax.wrapping_add(0xDC), (0xDC) as u8);
                self.m.w8(eax.wrapping_add(0xDD), (0xDD) as u8);
                self.m.w8(eax.wrapping_add(0xDF), (0xDF) as u8);
                self.m.w8(eax.wrapping_add(0xE1), (0xE1) as u8);
                self.m.w8(eax.wrapping_add(0xE2), (0xE2) as u8);
                self.m.w8(eax.wrapping_add(0xE4), (0xE4) as u8);
                self.m.w8(eax.wrapping_add(0xE7), (0xE7) as u8);
                self.m.w8(eax.wrapping_add(0xE9), (0xE9) as u8);
                self.m.w8(eax.wrapping_add(0xEB), (0xEB) as u8);
                self.m.w8(eax.wrapping_add(0xED), (0xED) as u8);
                self.m.w8(eax.wrapping_add(0xEE), (0xEE) as u8);
                self.m.w8(eax.wrapping_add(0xF3), (0xF3) as u8);
                self.m.w8(eax.wrapping_add(0xF4), (0xF4) as u8);
                self.m.w8(eax.wrapping_add(0xF5), (0xB6) as u8);
                self.m.w8(eax.wrapping_add(0xF6), (0xF6) as u8);
                self.m.w8(eax.wrapping_add(0xF7), (0xF7) as u8);
                self.m.w8(eax.wrapping_add(0xFA), (0xFA) as u8);
                self.m.w8(eax.wrapping_add(0xFB), (0xB8) as u8);
                self.m.w8(eax.wrapping_add(0xFC), (0xFC) as u8);
                self.m.w8(eax.wrapping_add(0xFD), (0xFD) as u8);
                self.m.w8(eax.wrapping_add(0xD0), (0xD0) as u8);
                ecx = 0x80;
                pc = 0x591F40;
                continue;
            }
            0x591F40 => {
                edx = (ecx & 0xFF);
                edx = (edx & !0xFF) | (((self.m.r8(edx.wrapping_add(eax.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = ((0x80) & 0xFF);
                if fl_a < fl_b { pc = 0x591F55; continue; }
                pc = 0x591F4B;
                continue;
            }
            0x591F4B => {
                edx = (edx & 0xFF);
                self.m.w8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x100), ((ecx & 0xFF)) as u8);
                pc = 0x591F55;
                continue;
            }
            0x591F55 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 0x100;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x591F40; continue; }
                pc = 0x591F60;
                continue;
            }
            0x591F60 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x591f70 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_591f70(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x591F70, 0);
        let mut pc = 0x591F70u32;
        loop {
            match pc {
            0x591F70 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x591F75);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_591c50(&mut r) { self.gen_bt.push(0x591F75); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x591F70, 0x591F75);
                self.m.w8(eax.wrapping_add(0xC1), (0x80) as u8);
                self.m.w8(eax.wrapping_add(0xC3), (0x81) as u8);
                self.m.w8(eax.wrapping_add(0xC4), (0x82) as u8);
                self.m.w8(eax.wrapping_add(0xC6), (0x83) as u8);
                self.m.w8(eax.wrapping_add(0xC7), (0x84) as u8);
                self.m.w8(eax.wrapping_add(0xC8), (0x85) as u8);
                self.m.w8(eax.wrapping_add(0xC9), (0x86) as u8);
                self.m.w8(eax.wrapping_add(0xCA), (0x87) as u8);
                self.m.w8(eax.wrapping_add(0xCB), (0x88) as u8);
                self.m.w8(eax.wrapping_add(0xCF), (0x89) as u8);
                self.m.w8(eax.wrapping_add(0xD3), (0x8A) as u8);
                self.m.w8(eax.wrapping_add(0xD4), (0x8B) as u8);
                self.m.w8(eax.wrapping_add(0xD6), (0x8C) as u8);
                self.m.w8(eax.wrapping_add(0xD7), (0x8D) as u8);
                self.m.w8(eax.wrapping_add(0xD8), (0x8E) as u8);
                self.m.w8(eax.wrapping_add(0xD9), (0x8F) as u8);
                self.m.w8(eax.wrapping_add(0xDA), (0x90) as u8);
                self.m.w8(eax.wrapping_add(0xDB), (0x91) as u8);
                self.m.w8(eax.wrapping_add(0xDC), (0x92) as u8);
                self.m.w8(eax.wrapping_add(0xDD), (0x93) as u8);
                self.m.w8(eax.wrapping_add(0xDE), (0x94) as u8);
                self.m.w8(eax.wrapping_add(0xDF), (0x96) as u8);
                self.m.w8(eax.wrapping_add(0xE1), (0x97) as u8);
                self.m.w8(eax.wrapping_add(0xE2), (0x98) as u8);
                self.m.w8(eax.wrapping_add(0xE3), (0x99) as u8);
                self.m.w8(eax.wrapping_add(0xE4), (0x9A) as u8);
                self.m.w8(eax.wrapping_add(0xE6), (0x9B) as u8);
                self.m.w8(eax.wrapping_add(0xE7), (0x9C) as u8);
                self.m.w8(eax.wrapping_add(0xE8), (0x9D) as u8);
                self.m.w8(eax.wrapping_add(0xE9), (0x9E) as u8);
                self.m.w8(eax.wrapping_add(0xEA), (0xA2) as u8);
                self.m.w8(eax.wrapping_add(0xEB), (0xA5) as u8);
                self.m.w8(eax.wrapping_add(0xEC), (0xA6) as u8);
                self.m.w8(eax.wrapping_add(0xED), (0xA7) as u8);
                self.m.w8(eax.wrapping_add(0xEF), (0xA8) as u8);
                self.m.w8(eax.wrapping_add(0xF2), (0xA9) as u8);
                self.m.w8(eax.wrapping_add(0xF4), (0xAA) as u8);
                self.m.w8(eax.wrapping_add(0xF6), (0xAB) as u8);
                self.m.w8(eax.wrapping_add(0xF7), (0xAC) as u8);
                self.m.w8(eax.wrapping_add(0xF8), (0xAD) as u8);
                self.m.w8(eax.wrapping_add(0xF9), (0xAE) as u8);
                self.m.w8(eax.wrapping_add(0xFA), (0xAF) as u8);
                self.m.w8(eax.wrapping_add(0xFB), (0xB0) as u8);
                self.m.w8(eax.wrapping_add(0xFC), (0xB1) as u8);
                self.m.w8(eax.wrapping_add(0xFD), (0xB2) as u8);
                self.m.w8(eax.wrapping_add(0xFE), (0xB3) as u8);
                self.m.w8(eax.wrapping_add(0xFF), (0xB4) as u8);
                self.m.w8(eax.wrapping_add(0xC0), (0x41) as u8);
                self.m.w8(eax.wrapping_add(0xC2), (0x42) as u8);
                self.m.w8(eax.wrapping_add(0xC5), (0x45) as u8);
                self.m.w8(eax.wrapping_add(0xA8), (0xCB) as u8);
                self.m.w8(eax.wrapping_add(0xCC), (0x4D) as u8);
                self.m.w8(eax.wrapping_add(0xCD), (0x48) as u8);
                self.m.w8(eax.wrapping_add(0xCE), (0x4F) as u8);
                self.m.w8(eax.wrapping_add(0xD0), (0x50) as u8);
                self.m.w8(eax.wrapping_add(0xD1), (0x43) as u8);
                self.m.w8(eax.wrapping_add(0xD2), (0x54) as u8);
                self.m.w8(eax.wrapping_add(0xD5), (0x58) as u8);
                self.m.w8(eax.wrapping_add(0xE0), (0x61) as u8);
                self.m.w8(eax.wrapping_add(0xE5), (0x65) as u8);
                self.m.w8(eax.wrapping_add(0xB8), (0xEB) as u8);
                self.m.w8(eax.wrapping_add(0xEE), (0x6F) as u8);
                self.m.w8(eax.wrapping_add(0xF0), (0x70) as u8);
                self.m.w8(eax.wrapping_add(0xF1), (0x63) as u8);
                self.m.w8(eax.wrapping_add(0xF3), (0x79) as u8);
                self.m.w8(eax.wrapping_add(0xF5), (0x78) as u8);
                ecx = 0x80;
                pc = 0x592150;
                continue;
            }
            0x592150 => {
                edx = (ecx & 0xFF);
                edx = (edx & !0xFF) | (((self.m.r8(edx.wrapping_add(eax.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = ((0x80) & 0xFF);
                if fl_a < fl_b { pc = 0x592165; continue; }
                pc = 0x59215B;
                continue;
            }
            0x59215B => {
                edx = (edx & 0xFF);
                self.m.w8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x100), ((ecx & 0xFF)) as u8);
                pc = 0x592165;
                continue;
            }
            0x592165 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 0x100;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x592150; continue; }
                pc = 0x592170;
                continue;
            }
            0x592170 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x592250 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_592250(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x592250, 0);
        let mut pc = 0x592250u32;
        loop {
            match pc {
            0x592250 => {
                eax = self.m.r32(0x7A0ED4);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x59227C; continue; }
                pc = 0x592259;
                continue;
            }
            0x592259 => {
                { let v = 0x200; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x592263);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ab8(&mut r) { self.gen_bt.push(0x592263); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x592250, 0x592263);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x592275; continue; }
                pc = 0x59226A;
                continue;
            }
            0x59226A => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59226F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_591f70(&mut r) { self.gen_bt.push(0x59226F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x592250, 0x59226F);
                self.m.w32(0x7A0ED4, (eax));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x592275 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(0x7A0ED4, (eax));
                pc = 0x59227C;
                continue;
            }
            0x59227C => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x592280 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_592280(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x592280, 0);
        let mut pc = 0x592280u32;
        loop {
            match pc {
            0x5921F0 => {
                eax = self.m.r32(0x7A0ECC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x59221C; continue; }
                pc = 0x5921F9;
                continue;
            }
            0x5921F9 => {
                { let v = 0x200; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x592203);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ab8(&mut r) { self.gen_bt.push(0x592203); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x592280, 0x592203);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x592215; continue; }
                pc = 0x59220A;
                continue;
            }
            0x59220A => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59220F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_591de0(&mut r) { self.gen_bt.push(0x59220F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x592280, 0x59220F);
                self.m.w32(0x7A0ECC, (eax));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x592215 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(0x7A0ECC, (eax));
                pc = 0x59221C;
                continue;
            }
            0x59221C => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x592220 => {
                eax = self.m.r32(0x7A0ED0);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x59224C; continue; }
                pc = 0x592229;
                continue;
            }
            0x592229 => {
                { let v = 0x200; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x592233);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ab8(&mut r) { self.gen_bt.push(0x592233); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x592280, 0x592233);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x592245; continue; }
                pc = 0x59223A;
                continue;
            }
            0x59223A => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59223F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_591e30(&mut r) { self.gen_bt.push(0x59223F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x592280, 0x59223F);
                self.m.w32(0x7A0ED0, (eax));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x592245 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(0x7A0ED0, (eax));
                pc = 0x59224C;
                continue;
            }
            0x59224C => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x592280 => {
                fl_a = eax; fl_b = 0x4E3;
                if fl_a != fl_b { pc = 0x5922B4; continue; }
                pc = 0x592287;
                continue;
            }
            0x592287 => {
                eax = self.m.r32(0x7A0ED4);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5922B3; continue; }
                pc = 0x592290;
                continue;
            }
            0x592290 => {
                { let v = 0x200; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59229A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ab8(&mut r) { self.gen_bt.push(0x59229A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x592280, 0x59229A);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5922AC; continue; }
                pc = 0x5922A1;
                continue;
            }
            0x5922A1 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5922A6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_591f70(&mut r) { self.gen_bt.push(0x5922A6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x592280, 0x5922A6);
                self.m.w32(0x7A0ED4, (eax));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5922AC => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(0x7A0ED4, (eax));
                pc = 0x5922B3;
                continue;
            }
            0x5922B3 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5922B4 => {
                fl_a = eax; fl_b = 0x6FB0;
                if fl_a != fl_b { pc = 0x5922E8; continue; }
                pc = 0x5922BB;
                continue;
            }
            0x5922BB => {
                eax = self.m.r32(0x7A0ED0);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5922B3; continue; }
                pc = 0x5922C4;
                continue;
            }
            0x5922C4 => {
                { let v = 0x200; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5922CE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ab8(&mut r) { self.gen_bt.push(0x5922CE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x592280, 0x5922CE);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5922E0; continue; }
                pc = 0x5922D5;
                continue;
            }
            0x5922D5 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5922DA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_591e30(&mut r) { self.gen_bt.push(0x5922DA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x592280, 0x5922DA);
                self.m.w32(0x7A0ED0, (eax));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5922E0 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(0x7A0ED0, (eax));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5922E8 => {
                fl_a = eax; fl_b = 0x4E2;
                if fl_a != fl_b { pc = 0x5922F4; continue; }
                pc = 0x5922EF;
                continue;
            }
            0x5922EF => {
                pc = 0x592220;
                continue;
            }
            0x5922F4 => {
                pc = 0x5921F0;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x592300 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_592300(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x592300, 0);
        let mut pc = 0x592300u32;
        loop {
            match pc {
            0x592300 => {
                eax = self.m.r32(0x7A0ED8);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x592319; continue; }
                pc = 0x592309;
                continue;
            }
            0x592309 => {
                let tgt = self.m.r32(0x61A2EC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59230F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x59230F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x592300, 0x59230F);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x592314);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_592280(&mut r) { self.gen_bt.push(0x592314); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x592300, 0x592314);
                self.m.w32(0x7A0ED8, (eax));
                pc = 0x592319;
                continue;
            }
            0x592319 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x592380 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_592380(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x592380, 0);
        let mut pc = 0x592380u32;
        loop {
            match pc {
            0x592380 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A44C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59238B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x59238B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x592380, 0x59238B);
                eax = (eax & 0xFFFF);
                { let v = 7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(4);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = (eax & 0xFFFF);
                { let v = 0x1004; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A13C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5923A4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5923A4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x592380, 0x5923A4);
                eax = esp;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5923AD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d5193(&mut r) { self.gen_bt.push(0x5923AD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x592380, 0x5923AD);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5923B5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_592280(&mut r) { self.gen_bt.push(0x5923B5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x592380, 0x5923B5);
                ecx = (self.m.r8(esp.wrapping_add(0xC)) as u32);
                eax = (eax & !0xFF) | (((self.m.r8(ecx.wrapping_add(eax.wrapping_mul(1))) as u32)) & 0xFF);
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

    /// WA 0x5923d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5923d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5923D0, 0);
        let mut pc = 0x5923D0u32;
        loop {
            match pc {
            0x5923D0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                fl_a = (((ebx & 0xFFFF)) & 0xFFFF); fl_b = ((0x80) & 0xFFFF);
                if fl_a >= fl_b { pc = 0x5923E2; continue; }
                pc = 0x5923DC;
                continue;
            }
            0x5923DC => {
                eax = (eax & !0xFF) | (((ebx & 0xFF)) & 0xFF);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5923E2 => {
                fl_a = (((ebx & 0xFFFF)) & 0xFFFF); fl_b = ((0x100) & 0xFFFF);
                if fl_a >= fl_b { pc = 0x59240B; continue; }
                pc = 0x5923E9;
                continue;
            }
            0x5923E9 => {
                fl_a = (((ebx & 0xFFFF)) & 0xFFFF); fl_b = ((0xBF) & 0xFFFF);
                if fl_a >= fl_b { pc = 0x5923DC; continue; }
                pc = 0x5923F0;
                continue;
            }
            0x5923F0 => {
                fl_a = (((ebx & 0xFFFF)) & 0xFFFF); fl_b = ((0xA0) & 0xFFFF);
                if fl_a == fl_b { pc = 0x5923DC; continue; }
                pc = 0x5923F7;
                continue;
            }
            0x5923F7 => {
                fl_a = (((ebx & 0xFFFF)) & 0xFFFF); fl_b = ((0xA1) & 0xFFFF);
                if fl_a == fl_b { pc = 0x5923DC; continue; }
                pc = 0x5923FE;
                continue;
            }
            0x5923FE => {
                fl_a = (((ebx & 0xFFFF)) & 0xFFFF); fl_b = ((0xA3) & 0xFFFF);
                if fl_a == fl_b { pc = 0x5923DC; continue; }
                pc = 0x592405;
                continue;
            }
            0x592405 => {
                eax = (eax & !0xFF) | ((0x7F) & 0xFF);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x59240B => {
                eax = (ebx & 0xFFFF);
                ecx = eax.wrapping_sub(0x11E);
                fl_a = ecx; fl_b = 0x53;
                if fl_a > fl_b { pc = 0x592468; continue; }
                pc = 0x592419;
                continue;
            }
            0x592419 => {
                edx = eax;
                fl_c = (edx >> (1 - 1)) & 1;
                edx = (edx >> (1 & 31));
                fl_a = edx; fl_b = 0;
                ecx = edx.wrapping_sub(0x8F);
                fl_a = ecx; fl_b = 0x29;
                if fl_a > fl_b { pc = 0x592405; continue; }
                pc = 0x592428;
                continue;
            }
            0x592428 => {
                ecx = (self.m.r8(ecx.wrapping_add(0x5924C0)) as u32);
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x5924A8));
                continue;
            }
            0x592436 => {
                eax = eax & 1;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x4B;
                eax = eax.wrapping_sub(0x4B);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x592440 => {
                eax = eax & 1;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x49;
                eax = eax.wrapping_sub(0x49);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x59244A => {
                eax = eax & 1;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x47;
                eax = eax.wrapping_sub(0x47);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x592454 => {
                eax = eax & 1;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x45;
                eax = eax.wrapping_sub(0x45);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x59245E => {
                eax = eax & 1;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x43;
                eax = eax.wrapping_sub(0x43);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x592468 => {
                edx = ebx.wrapping_sub(0x410);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = ((0x3F) & 0xFFFF);
                if fl_a > fl_b { pc = 0x592486; continue; }
                pc = 0x592474;
                continue;
            }
            0x592474 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x592479);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_592250(&mut r) { self.gen_bt.push(0x592479); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5923D0, 0x592479);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = ((0x50) & 0xFF);
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_sub(0x50)) & 0xFF);
                ecx = (ebx & 0xFF);
                eax = (eax & !0xFF) | (((self.m.r8(ecx.wrapping_add(eax.wrapping_mul(1))) as u32)) & 0xFF);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x592486 => {
                fl_a = (((ebx & 0xFFFF)) & 0xFFFF); fl_b = ((0x401) & 0xFFFF);
                if fl_a != fl_b { pc = 0x592493; continue; }
                pc = 0x59248D;
                continue;
            }
            0x59248D => {
                eax = (eax & !0xFF) | ((0xCB) & 0xFF);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x592493 => {
                fl_a = (((ebx & 0xFFFF)) & 0xFFFF); fl_b = ((0x451) & 0xFFFF);
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((1) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF).wrapping_sub(1)) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & 0x6C) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                let addo = ((0x7F) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF).wrapping_add(0x7F)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = addo;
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

    /// WA 0x5926d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5926d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5926D0, 0);
        let mut pc = 0x5926D0u32;
        loop {
            match pc {
            0x5926D0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5926D2;
                continue;
            }
            0x5926D2 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(8));
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5926DB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5926DB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5926D0, 0x5926DB);
                edi = eax;
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0xB);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5926ED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5926ED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5926D0, 0x5926ED);
                fl_a = eax; fl_b = 1;
                if fl_a == fl_b { pc = 0x5926F6; continue; }
                pc = 0x5926F2;
                continue;
            }
            0x5926F2 => {
                eax = (eax & !0xFF) | (((eax & 0xFF) | 0xFF) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                pc = 0x5926FA;
                continue;
            }
            0x5926F6 => {
                eax = (eax & !0xFF) | (((self.m.r8(esp.wrapping_add(7)) as u32)) & 0xFF);
                pc = 0x5926FA;
                continue;
            }
            0x5926FA => {
                eax = (((eax & 0xFF) as u8 as i8 as i32) as u32);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x59271F; continue; }
                pc = 0x592701;
                continue;
            }
            0x592701 => {
                fl_a = eax; fl_b = 0x20;
                if fl_a == fl_b { pc = 0x5926D2; continue; }
                pc = 0x592706;
                continue;
            }
            0x592706 => {
                fl_a = eax; fl_b = 9;
                if fl_a == fl_b { pc = 0x5926D2; continue; }
                pc = 0x59270B;
                continue;
            }
            0x59270B => {
                fl_a = eax; fl_b = 0xD;
                if fl_a == fl_b { pc = 0x5926D2; continue; }
                pc = 0x592710;
                continue;
            }
            0x592710 => {
                fl_a = eax; fl_b = 0xA;
                if fl_a == fl_b { pc = 0x5926D2; continue; }
                pc = 0x592715;
                continue;
            }
            0x592715 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59271F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x59271F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5926D0, 0x59271F);
                pc = 0x59271F;
                continue;
            }
            0x59271F => {
                edi = self.m.r32(esp);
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

    /// WA 0x592730 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_592730(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x592730, 0);
        let mut pc = 0x592730u32;
        loop {
            match pc {
            0x592730 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                self.m.w32(edi, (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x592740);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5926d0(&mut r) { self.gen_bt.push(0x592740); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x592730, 0x592740);
                pc = 0x592740;
                continue;
            }
            0x592740 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(8));
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x592749);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x592749); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x592730, 0x592749);
                ebx = eax;
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0xF);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59275B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x59275B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x592730, 0x59275B);
                fl_a = eax; fl_b = 1;
                if fl_a == fl_b { pc = 0x592764; continue; }
                pc = 0x592760;
                continue;
            }
            0x592760 => {
                eax = (eax & !0xFF) | (((eax & 0xFF) | 0xFF) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                pc = 0x592768;
                continue;
            }
            0x592764 => {
                eax = (eax & !0xFF) | (((self.m.r8(esp.wrapping_add(0xB)) as u32)) & 0xFF);
                pc = 0x592768;
                continue;
            }
            0x592768 => {
                eax = (((eax & 0xFF) as u8 as i8 as i32) as u32);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x59278E; continue; }
                pc = 0x59276F;
                continue;
            }
            0x59276F => {
                ecx = eax.wrapping_sub(0x30);
                fl_a = ecx; fl_b = 9;
                if fl_a > fl_b { pc = 0x592784; continue; }
                pc = 0x592777;
                continue;
            }
            0x592777 => {
                ecx = self.m.r32(edi);
                edx = ecx.wrapping_add(ecx.wrapping_mul(4));
                eax = eax.wrapping_add(edx.wrapping_mul(2)).wrapping_sub(0x30);
                self.m.w32(edi, (eax));
                pc = 0x592740;
                continue;
            }
            0x592784 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59278E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x59278E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x592730, 0x59278E);
                pc = 0x59278E;
                continue;
            }
            0x59278E => {
                eax = self.m.r32(edi);
                esi = self.m.r32(esp);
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

    /// WA 0x5927a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5927a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5927A0, 0);
        let mut pc = 0x5927A0u32;
        loop {
            match pc {
            0x5927A0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                edi = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5927B1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5926d0(&mut r) { self.gen_bt.push(0x5927B1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5927A0, 0x5927B1);
                pc = 0x5927B1;
                continue;
            }
            0x5927B1 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(8));
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5927BA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5927BA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5927A0, 0x5927BA);
                ebp = eax;
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5927CC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5927CC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5927A0, 0x5927CC);
                fl_a = eax; fl_b = 1;
                if fl_a == fl_b { pc = 0x5927D5; continue; }
                pc = 0x5927D1;
                continue;
            }
            0x5927D1 => {
                eax = (eax & !0xFF) | (((eax & 0xFF) | 0xFF) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                pc = 0x5927D9;
                continue;
            }
            0x5927D5 => {
                eax = (eax & !0xFF) | (((self.m.r8(esp.wrapping_add(0x14)) as u32)) & 0xFF);
                pc = 0x5927D9;
                continue;
            }
            0x5927D9 => {
                eax = (((eax & 0xFF) as u8 as i8 as i32) as u32);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x592816; continue; }
                pc = 0x5927E0;
                continue;
            }
            0x5927E0 => {
                fl_a = eax; fl_b = 0x20;
                if fl_a == fl_b { pc = 0x59280C; continue; }
                pc = 0x5927E5;
                continue;
            }
            0x5927E5 => {
                fl_a = eax; fl_b = 9;
                if fl_a == fl_b { pc = 0x59280C; continue; }
                pc = 0x5927EA;
                continue;
            }
            0x5927EA => {
                fl_a = eax; fl_b = 0xD;
                if fl_a == fl_b { pc = 0x59280C; continue; }
                pc = 0x5927EF;
                continue;
            }
            0x5927EF => {
                fl_a = eax; fl_b = 0xA;
                if fl_a == fl_b { pc = 0x59280C; continue; }
                pc = 0x5927F4;
                continue;
            }
            0x5927F4 => {
                self.m.w8(edi.wrapping_add(ebx.wrapping_mul(1)), ((eax & 0xFF)) as u8);
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = 0x1F;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5927B1; continue; }
                pc = 0x5927FF;
                continue;
            }
            0x5927FF => {
                self.m.w8(edi.wrapping_add(ebx.wrapping_mul(1)), (0) as u8);
                eax = edi;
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
            0x59280C => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x592816);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x592816); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5927A0, 0x592816);
                pc = 0x592816;
                continue;
            }
            0x592816 => {
                self.m.w8(edi.wrapping_add(ebx.wrapping_mul(1)), (0) as u8);
                eax = edi;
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

    /// WA 0x592830 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_592830(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x592830, 0);
        let mut pc = 0x592830u32;
        loop {
            match pc {
            0x592830 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esi, (0x66B86C));
                if fl_a == 0 { pc = 0x592849; continue; }
                pc = 0x592840;
                continue;
            }
            0x592840 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x592846);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d399b(&mut r) { self.gen_bt.push(0x592846); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x592830, 0x592846);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x592849;
                continue;
            }
            0x592849 => {
                fl_a = (((self.m.r8(esp.wrapping_add(8)) as u32) & 1) & 0xFF); fl_b = 0;
                self.m.w32(esi, (0x66A198));
                if fl_a == 0 { pc = 0x59285F; continue; }
                pc = 0x592856;
                continue;
            }
            0x592856 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59285C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x59285C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x592830, 0x59285C);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x59285F;
                continue;
            }
            0x59285F => {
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

    /// WA 0x592890 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_592890(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x592890, 0);
        let mut pc = 0x592890u32;
        loop {
            match pc {
            0x592890 => {
                eax = self.m.r32(ecx.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5928A7; continue; }
                pc = 0x592897;
                continue;
            }
            0x592897 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59289D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d50f7(&mut r) { self.gen_bt.push(0x59289D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x592890, 0x59289D);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5928A7 => {
                eax = 1;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5928b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5928b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5928B0, 0);
        let mut pc = 0x5928B0u32;
        loop {
            match pc {
            0x5928B0 => {
                eax = self.m.r32(ecx.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5928C1; continue; }
                pc = 0x5928B7;
                continue;
            }
            0x5928B7 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5928BD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3eb5(&mut r) { self.gen_bt.push(0x5928BD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5928B0, 0x5928BD);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5928C1 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5928d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5928d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5928D0, 0);
        let mut pc = 0x5928D0u32;
        loop {
            match pc {
            0x5928D0 => {
                eax = self.m.r32(ecx.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5928F1; continue; }
                pc = 0x5928D7;
                continue;
            }
            0x5928D7 => {
                ecx = self.m.r32(esp.wrapping_add(4));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5928E4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d38a4(&mut r) { self.gen_bt.push(0x5928E4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5928D0, 0x5928E4);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5928F1 => {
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

    /// WA 0x592900 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_592900(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x592900, 0);
        let mut pc = 0x592900u32;
        loop {
            match pc {
            0x592900 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x59290F; continue; }
                pc = 0x59290A;
                continue;
            }
            0x59290A => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x59290F => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x592917);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3eb5(&mut r) { self.gen_bt.push(0x592917); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x592900, 0x592917);
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                eax = self.m.r32(esi.wrapping_add(4));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x592926);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d38a4(&mut r) { self.gen_bt.push(0x592926); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x592900, 0x592926);
                ecx = self.m.r32(esi.wrapping_add(4));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59292F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3eb5(&mut r) { self.gen_bt.push(0x59292F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x592900, 0x59292F);
                edx = self.m.r32(esi.wrapping_add(4));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59293D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d38a4(&mut r) { self.gen_bt.push(0x59293D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x592900, 0x59293D);
                let addo = 0x20;
                esp = esp.wrapping_add(0x20);
                fl_a = esp; fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebx;
                ebx = self.m.r32(esp);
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

    /// WA 0x592950 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_592950(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x592950, 0);
        let mut pc = 0x592950u32;
        loop {
            match pc {
            0x592950 => {
                eax = self.m.r32(ecx.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x59296F; continue; }
                pc = 0x592957;
                continue;
            }
            0x592957 => {
                ecx = self.m.r32(esp.wrapping_add(4));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x592969);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d4531(&mut r) { self.gen_bt.push(0x592969); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x592950, 0x592969);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x59296F => {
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

    /// WA 0x592a50 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_592a50(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x592A50, 0);
        let mut pc = 0x592A50u32;
        loop {
            match pc {
            0x592A50 => {
                eax = 1;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x593180 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_593180(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x593180, 0);
        let mut pc = 0x593180u32;
        loop {
            match pc {
            0x593180 => {
                eax = self.m.r32(0x7A0EE0);
                fl_a = eax & eax; fl_b = 0;
                edx = self.m.r32(esp.wrapping_add(4));
                if fl_a == 0 { pc = 0x5931A1; continue; }
                pc = 0x59318D;
                continue;
            }
            0x59318D => {
                ecx = self.m.r32(eax.wrapping_add(8));
                fl_a = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(4))); fl_b = 0;
                ecx = ecx.wrapping_add(edx.wrapping_mul(4));
                if fl_a == fl_b { pc = 0x5931A1; continue; }
                pc = 0x593199;
                continue;
            }
            0x593199 => {
                eax = self.m.r32(eax.wrapping_add(4));
                let addo = self.m.r32(ecx);
                eax = eax.wrapping_add(self.m.r32(ecx));
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5931A1 => {
                eax = self.m.r32(0x7A0EDC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5931B6; continue; }
                pc = 0x5931AA;
                continue;
            }
            0x5931AA => {
                ecx = self.m.r32(eax.wrapping_add(8));
                fl_a = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(4))); fl_b = 0;
                ecx = ecx.wrapping_add(edx.wrapping_mul(4));
                if fl_a != fl_b { pc = 0x593199; continue; }
                pc = 0x5931B6;
                continue;
            }
            0x5931B6 => {
                eax = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x697708));
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5931c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5931c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5931C0, 0);
        let mut pc = 0x5931C0u32;
        loop {
            match pc {
            0x5931C0 => {
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5937b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5937b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5937B0, 0);
        let mut pc = 0x5937B0u32;
        loop {
            match pc {
            0x5937B0 => {
                fl_a = eax; fl_b = 0x186A0;
                if fl_a >= fl_b { pc = 0x5937DD; continue; }
                pc = 0x5937B7;
                continue;
            }
            0x5937B7 => {
                fl_a = eax; fl_b = 0x3E8;
                if fl_a >= fl_b { pc = 0x5937D2; continue; }
                pc = 0x5937BE;
                continue;
            }
            0x5937BE => {
                fl_a = eax; fl_b = 0xA;
                if fl_a >= fl_b { pc = 0x5937C9; continue; }
                pc = 0x5937C3;
                continue;
            }
            0x5937C3 => {
                eax = 1;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5937C9 => {
                fl_a = eax; fl_b = 0x64;
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5937D2 => {
                fl_a = eax; fl_b = 0x2710;
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = 5;
                eax = eax.wrapping_add(5);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5937DD => {
                fl_a = eax; fl_b = 0x989680;
                if fl_a >= fl_b { pc = 0x5937EF; continue; }
                pc = 0x5937E4;
                continue;
            }
            0x5937E4 => {
                fl_a = eax; fl_b = 0xF4240;
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = 7;
                eax = eax.wrapping_add(7);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5937EF => {
                fl_a = eax; fl_b = 0x5F5E100;
                if fl_a >= fl_b { pc = 0x5937FC; continue; }
                pc = 0x5937F6;
                continue;
            }
            0x5937F6 => {
                eax = 8;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5937FC => {
                fl_a = eax; fl_b = 0x3B9ACA00;
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = 0xA;
                eax = eax.wrapping_add(0xA);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x593810 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_593810(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x593810, 0);
        let mut pc = 0x593810u32;
        loop {
            match pc {
            0x5937B0 => {
                fl_a = eax; fl_b = 0x186A0;
                if fl_a >= fl_b { pc = 0x5937DD; continue; }
                pc = 0x5937B7;
                continue;
            }
            0x5937B7 => {
                fl_a = eax; fl_b = 0x3E8;
                if fl_a >= fl_b { pc = 0x5937D2; continue; }
                pc = 0x5937BE;
                continue;
            }
            0x5937BE => {
                fl_a = eax; fl_b = 0xA;
                if fl_a >= fl_b { pc = 0x5937C9; continue; }
                pc = 0x5937C3;
                continue;
            }
            0x5937C3 => {
                eax = 1;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5937C9 => {
                fl_a = eax; fl_b = 0x64;
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5937D2 => {
                fl_a = eax; fl_b = 0x2710;
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = 5;
                eax = eax.wrapping_add(5);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5937DD => {
                fl_a = eax; fl_b = 0x989680;
                if fl_a >= fl_b { pc = 0x5937EF; continue; }
                pc = 0x5937E4;
                continue;
            }
            0x5937E4 => {
                fl_a = eax; fl_b = 0xF4240;
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = 7;
                eax = eax.wrapping_add(7);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5937EF => {
                fl_a = eax; fl_b = 0x5F5E100;
                if fl_a >= fl_b { pc = 0x5937FC; continue; }
                pc = 0x5937F6;
                continue;
            }
            0x5937F6 => {
                eax = 8;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5937FC => {
                fl_a = eax; fl_b = 0x3B9ACA00;
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = 0xA;
                eax = eax.wrapping_add(0xA);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x593810 => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x59382C; continue; }
                pc = 0x593814;
                continue;
            }
            0x593814 => {
                fl_a = eax; fl_b = 0x80000000;
                if fl_a != fl_b { pc = 0x593821; continue; }
                pc = 0x59381B;
                continue;
            }
            0x59381B => {
                eax = 0xB;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x593821 => {
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x593828);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5937b0(&mut r) { self.gen_bt.push(0x593828); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x593810, 0x593828);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x59382C => {
                pc = 0x5937B0;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x593840 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_593840(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x593840, 0);
        let mut pc = 0x593840u32;
        loop {
            match pc {
            0x593840 => {
                ecx = self.m.r32(esi);
                fl_a = ecx; fl_b = 0x3E8;
                if fl_a < fl_b { pc = 0x5938ED; continue; }
                pc = 0x59384E;
                continue;
            }
            0x59384E => {
                fl_a = ecx; fl_b = 0xFA000;
                eax = ecx;
                if fl_a < fl_b { pc = 0x5938C1; continue; }
                pc = 0x593858;
                continue;
            }
            0x593858 => {
                fl_a = ecx; fl_b = 0x3E800000;
                if fl_a < fl_b { pc = 0x593895; continue; }
                pc = 0x593860;
                continue;
            }
            0x593860 => {
                eax = eax & 0x3FFFFFFF;
                fl_a = eax; fl_b = 0;
                edx = 0xA;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (ecx >> (30 - 1)) & 1;
                ecx = (ecx >> (0x1E & 31));
                fl_a = ecx; fl_b = 0;
                let addo = 0x20000000;
                eax = eax.wrapping_add(0x20000000);
                fl_a = eax; fl_b = addo;
                edx = edx.wrapping_add(0).wrapping_add((fl_a < fl_b) as u32);
                eax = (eax >> 30) | (edx.wrapping_shl(2));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (30 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x1E & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = eax; fl_b = 0xA;
                self.m.w32(esi, (ecx));
                self.m.w32(edi, (eax));
                if fl_a != fl_b { pc = 0x593892; continue; }
                pc = 0x593887;
                continue;
            }
            0x593887 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esi, (ecx));
                self.m.w32(edi, (0));
                pc = 0x593892;
                continue;
            }
            0x593892 => {
                eax = (eax & !0xFF) | ((0x47) & 0xFF);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x593895 => {
                eax = eax & 0xFFFFF;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(eax.wrapping_mul(4));
                eax = eax.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x80000);
                fl_c = (eax >> (20 - 1)) & 1;
                eax = (eax >> (0x14 & 31));
                fl_a = eax; fl_b = 0;
                fl_c = (ecx >> (20 - 1)) & 1;
                ecx = (ecx >> (0x14 & 31));
                fl_a = ecx; fl_b = 0;
                fl_a = eax; fl_b = 0xA;
                self.m.w32(esi, (ecx));
                self.m.w32(edi, (eax));
                if fl_a != fl_b { pc = 0x5938BE; continue; }
                pc = 0x5938B3;
                continue;
            }
            0x5938B3 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esi, (ecx));
                self.m.w32(edi, (0));
                pc = 0x5938BE;
                continue;
            }
            0x5938BE => {
                eax = (eax & !0xFF) | ((0x4D) & 0xFF);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5938C1 => {
                eax = eax & 0x3FF;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(eax.wrapping_mul(4));
                eax = eax.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x200);
                fl_c = (eax >> (10 - 1)) & 1;
                eax = (eax >> (0xA & 31));
                fl_a = eax; fl_b = 0;
                fl_c = (ecx >> (10 - 1)) & 1;
                ecx = (ecx >> (0xA & 31));
                fl_a = ecx; fl_b = 0;
                fl_a = eax; fl_b = 0xA;
                self.m.w32(esi, (ecx));
                self.m.w32(edi, (eax));
                if fl_a != fl_b { pc = 0x5938EA; continue; }
                pc = 0x5938DF;
                continue;
            }
            0x5938DF => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esi, (ecx));
                self.m.w32(edi, (0));
                pc = 0x5938EA;
                continue;
            }
            0x5938EA => {
                eax = (eax & !0xFF) | ((0x6B) & 0xFF);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5938ED => {
                eax = (eax & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5938f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5938f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5938F0, 0);
        let mut pc = 0x5938F0u32;
        loop {
            match pc {
            0x5938F0 => {
                fl_a = (((self.m.r8(0x8ACE84) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                edx = 1;
                if fl_a != fl_b { pc = 0x5939F3; continue; }
                pc = 0x593902;
                continue;
            }
            0x593902 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(0x7A0EDC);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(0x7A0EE0);
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x59392D; continue; }
                pc = 0x593916;
                continue;
            }
            0x593916 => {
                ecx = self.m.r32(edi.wrapping_add(8));
                fl_a = self.m.r32(ecx.wrapping_add(0x98)); fl_b = 0;
                if fl_a == fl_b { pc = 0x59392D; continue; }
                pc = 0x593922;
                continue;
            }
            0x593922 => {
                eax = self.m.r32(edi.wrapping_add(4));
                let addo = self.m.r32(ecx.wrapping_add(0x98));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(0x98)));
                fl_a = eax; fl_b = addo;
                pc = 0x59394D;
                continue;
            }
            0x59392D => {
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x593948; continue; }
                pc = 0x593931;
                continue;
            }
            0x593931 => {
                ecx = self.m.r32(ebp.wrapping_add(8));
                fl_a = self.m.r32(ecx.wrapping_add(0x98)); fl_b = 0;
                if fl_a == fl_b { pc = 0x593948; continue; }
                pc = 0x59393D;
                continue;
            }
            0x59393D => {
                eax = self.m.r32(ebp.wrapping_add(4));
                let addo = self.m.r32(ecx.wrapping_add(0x98));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(0x98)));
                fl_a = eax; fl_b = addo;
                pc = 0x59394D;
                continue;
            }
            0x593948 => {
                eax = self.m.r32(0x6977A0);
                pc = 0x59394D;
                continue;
            }
            0x59394D => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x59397C; continue; }
                pc = 0x593953;
                continue;
            }
            0x593953 => {
                ecx = (ecx & 0xFF);
                esi = ecx;
                fl_c = (esi >> (3 - 1)) & 1;
                esi = (esi >> (3 & 31));
                fl_a = esi; fl_b = 0;
                ecx = ecx & 0x80000007;
                fl_a = ecx; fl_b = 0;
                esi = esi.wrapping_add(0x8ACE44);
                if (fl_a as i32) >= 0 { pc = 0x59396E; continue; }
                pc = 0x593969;
                continue;
            }
            0x593969 => {
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                ecx = ecx | 0xFFFFFFF8;
                fl_a = ecx; fl_b = 0;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = 0;
                pc = 0x59396E;
                continue;
            }
            0x59396E => {
                ebx = (ebx & !0xFF) | (((edx & 0xFF)) & 0xFF);
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_shl((ecx & 0xFF) & 31)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                { let v = ((self.m.r8(esi) as u32) | (ebx & 0xFF)) as u8; self.m.w8(esi, v); }
                fl_a = (((self.m.r8(esi) as u32)) & 0xFF); fl_b = 0;
                ecx = (ecx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x593953; continue; }
                pc = 0x59397C;
                continue;
            }
            0x59397C => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x593997; continue; }
                pc = 0x593980;
                continue;
            }
            0x593980 => {
                ecx = self.m.r32(edi.wrapping_add(8));
                fl_a = self.m.r32(ecx.wrapping_add(0x9C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x593997; continue; }
                pc = 0x59398C;
                continue;
            }
            0x59398C => {
                eax = self.m.r32(edi.wrapping_add(4));
                let addo = self.m.r32(ecx.wrapping_add(0x9C));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(0x9C)));
                fl_a = eax; fl_b = addo;
                pc = 0x5939B7;
                continue;
            }
            0x593997 => {
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x5939B2; continue; }
                pc = 0x59399B;
                continue;
            }
            0x59399B => {
                ecx = self.m.r32(ebp.wrapping_add(8));
                fl_a = self.m.r32(ecx.wrapping_add(0x9C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5939B2; continue; }
                pc = 0x5939A7;
                continue;
            }
            0x5939A7 => {
                eax = self.m.r32(ebp.wrapping_add(4));
                let addo = self.m.r32(ecx.wrapping_add(0x9C));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(0x9C)));
                fl_a = eax; fl_b = addo;
                pc = 0x5939B7;
                continue;
            }
            0x5939B2 => {
                eax = self.m.r32(0x6977A4);
                pc = 0x5939B7;
                continue;
            }
            0x5939B7 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5939E9; continue; }
                pc = 0x5939BD;
                continue;
            }
            0x5939BD => {
                pc = 0x5939C0;
                continue;
            }
            0x5939C0 => {
                ecx = (ecx & 0xFF);
                esi = ecx;
                fl_c = (esi >> (3 - 1)) & 1;
                esi = (esi >> (3 & 31));
                fl_a = esi; fl_b = 0;
                ecx = ecx & 0x80000007;
                fl_a = ecx; fl_b = 0;
                esi = esi.wrapping_add(0x8ACE64);
                if (fl_a as i32) >= 0 { pc = 0x5939DB; continue; }
                pc = 0x5939D6;
                continue;
            }
            0x5939D6 => {
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                ecx = ecx | 0xFFFFFFF8;
                fl_a = ecx; fl_b = 0;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = 0;
                pc = 0x5939DB;
                continue;
            }
            0x5939DB => {
                ebx = (ebx & !0xFF) | (((edx & 0xFF)) & 0xFF);
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_shl((ecx & 0xFF) & 31)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                { let v = ((self.m.r8(esi) as u32) | (ebx & 0xFF)) as u8; self.m.w8(esi, v); }
                fl_a = (((self.m.r8(esi) as u32)) & 0xFF); fl_b = 0;
                ecx = (ecx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5939C0; continue; }
                pc = 0x5939E9;
                continue;
            }
            0x5939E9 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(0x8ACE84, ((edx & 0xFF)) as u8);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5939F3;
                continue;
            }
            0x5939F3 => {
                ecx = (self.m.r8(esp.wrapping_add(4)) as u32);
                eax = ecx;
                fl_c = (eax >> (3 - 1)) & 1;
                eax = (eax >> (3 & 31));
                fl_a = eax; fl_b = 0;
                ecx = ecx & 0x80000007;
                fl_a = ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x593A0A; continue; }
                pc = 0x593A05;
                continue;
            }
            0x593A05 => {
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                ecx = ecx | 0xFFFFFFF8;
                fl_a = ecx; fl_b = 0;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = 0;
                pc = 0x593A0A;
                continue;
            }
            0x593A0A => {
                edx = edx.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = edx; fl_b = 0;
                fl_a = (((self.m.r8(eax.wrapping_add(0x8ACE44)) as u32) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x593A19; continue; }
                pc = 0x593A14;
                continue;
            }
            0x593A14 => {
                eax = (eax & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x593A19 => {
                eax = (eax & !0xFF) | (((self.m.r8(eax.wrapping_add(0x8ACE64)) as u32)) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (edx & 0xFF)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | ((if fl_a < fl_b { 0xFFFF_FFFF } else { 0 }) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & 0x2F) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                let addo = ((0x3A) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF).wrapping_add(0x3A)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x593a30 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_593a30(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x593A30, 0);
        let mut pc = 0x593A30u32;
        loop {
            match pc {
            0x593A30 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi);
                ecx = (self.m.r8(eax.wrapping_add(0x593C28)) as u32);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x593BFC));
                continue;
            }
            0x593A4F => {
                eax = self.m.r32(esi.wrapping_add(4));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x593A57);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593810(&mut r) { self.gen_bt.push(0x593A57); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x593A30, 0x593A57);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x593A5F => {
                eax = self.m.r32(esi.wrapping_add(4));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x593A67);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5937b0(&mut r) { self.gen_bt.push(0x593A67); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x593A30, 0x593A67);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x593A6F => {
                eax = self.m.r32(esi.wrapping_add(4));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x593A77);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593810(&mut r) { self.gen_bt.push(0x593A77); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x593A30, 0x593A77);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x593A82 => {
                eax = 8;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x593A8F => {
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x593A9C => {
                eax = self.m.r32(esi.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x593AB9; continue; }
                pc = 0x593AA3;
                continue;
            }
            0x593AA3 => {
                edx = eax.wrapping_add(1);
                pc = 0x593AA6;
                continue;
            }
            0x593AA6 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x593AA6; continue; }
                pc = 0x593AAF;
                continue;
            }
            0x593AAF => {
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x593AB9 => {
                eax = 6;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x593AC6 => {
                esi = self.m.r32(esi.wrapping_add(4));
                eax = 0x91A2B3C5;
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                let addo = esi;
                edx = edx.wrapping_add(esi);
                fl_a = edx; fl_b = addo;
                fl_c = (((edx as i32) >> (11 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0xB & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x593AE1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593810(&mut r) { self.gen_bt.push(0x593AE1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x593A30, 0x593AE1);
                let addo = 6;
                eax = eax.wrapping_add(6);
                fl_a = eax; fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x593AEC => {
                eax = 0x13;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x593AF9 => {
                edx = self.m.r32(esi.wrapping_add(4));
                edi = esp.wrapping_add(0x14);
                esi = esp.wrapping_add(0x10);
                self.m.w32(esp.wrapping_add(0x10), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x593B0D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593840(&mut r) { self.gen_bt.push(0x593B0D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x593A30, 0x593B0D);
                ecx = (ecx & !0xFF) | (((eax & 0xFF)) & 0xFF);
                eax = self.m.r32(esp.wrapping_add(0x10));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x593B18);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5937b0(&mut r) { self.gen_bt.push(0x593B18); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x593A30, 0x593B18);
                fl_a = 0; fl_b = (((ecx & 0xFF)) & 0xFF);
                ecx = (ecx & !0xFF) | ((0u32.wrapping_sub((ecx & 0xFF))) & 0xFF);
                ecx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                ecx = ecx & 4;
                fl_a = ecx; fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x593B29 => {
                ecx = self.m.r32(esi.wrapping_add(4));
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x593B34);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593a30(&mut r) { self.gen_bt.push(0x593B34); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x593A30, 0x593B34);
                ecx = self.m.r32(esi.wrapping_add(4));
                ecx = self.m.r32(ecx);
                fl_a = ecx; fl_b = eax;
                if fl_a <= fl_b { pc = 0x593BF1; continue; }
                pc = 0x593B41;
                continue;
            }
            0x593B41 => {
                eax = ecx;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x593B4B => {
                eax = self.m.r32(esi.wrapping_add(4));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = self.m.r32(eax);
                fl_a = eax; fl_b = 0x838;
                if fl_a >= fl_b { pc = 0x593B61; continue; }
                pc = 0x593B5B;
                continue;
            }
            0x593B5B => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x593B61);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x593B61); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x593A30, 0x593B61);
                pc = 0x593B61;
                continue;
            }
            0x593B61 => {
                ebx = (ebx & !0xFF) | (((self.m.r8(esi) as u32)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = ((0xA) & 0xFF);
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_sub(0xA)) & 0xFF);
                edi = 0;
                fl_a = 0; fl_b = 0;
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                self.m.w8(esp.wrapping_add(0x10), (0) as u8);
                ebp = eax;
                if fl_a == fl_b { pc = 0x593BEF; continue; }
                pc = 0x593B76;
                continue;
            }
            0x593B76 => {
                eax = (eax & !0xFF) | (((self.m.r8(ebp) as u32)) & 0xFF);
                ecx = (((eax & 0xFF) as u8 as i8 as i32) as u32);
                edx = ecx.wrapping_sub(0x11);
                fl_a = edx; fl_b = 8;
                if fl_a >= fl_b { pc = 0x593BAE; continue; }
                pc = 0x593B84;
                continue;
            }
            0x593B84 => {
                edx = (ebx & 0xFF);
                eax = (eax & 0xFF);
                let addo = 0x11;
                edx = edx.wrapping_add(0x11);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x593BA7; continue; }
                pc = 0x593B91;
                continue;
            }
            0x593B91 => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                esi = edx.wrapping_add(ecx.wrapping_mul(8)).wrapping_sub(0x84);
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x593BA3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593a30(&mut r) { self.gen_bt.push(0x593BA3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x593A30, 0x593BA3);
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                pc = 0x593BE6;
                continue;
            }
            0x593BA7 => {
                self.m.w8(esp.wrapping_add(0x10), (0x3F) as u8);
                pc = 0x593BE1;
                continue;
            }
            0x593BAE => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x1F) & 0xFF);
                if fl_a != fl_b { pc = 0x593BDD; continue; }
                pc = 0x593BB2;
                continue;
            }
            0x593BB2 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x593BC8; continue; }
                pc = 0x593BB6;
                continue;
            }
            0x593BB6 => {
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x593BBD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593c40(&mut r) { self.gen_bt.push(0x593BBD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x593A30, 0x593BBD);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                ecx = (ecx & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                pc = 0x593BE6;
                continue;
            }
            0x593BC8 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x593BD2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5938f0(&mut r) { self.gen_bt.push(0x593BD2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x593A30, 0x593BD2);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                ecx = (ecx & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                pc = 0x593BE6;
                continue;
            }
            0x593BDD => {
                self.m.w8(esp.wrapping_add(0x10), ((eax & 0xFF)) as u8);
                pc = 0x593BE1;
                continue;
            }
            0x593BE1 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                pc = 0x593BE6;
                continue;
            }
            0x593BE6 => {
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = (((self.m.r8(ebp) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x593B76; continue; }
                pc = 0x593BEF;
                continue;
            }
            0x593BEF => {
                eax = edi;
                pc = 0x593BF1;
                continue;
            }
            0x593BF1 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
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

    /// WA 0x593c40 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_593c40(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x593C40, 0);
        let mut pc = 0x593C40u32;
        loop {
            match pc {
            0x593C40 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                pc = 0x593C45;
                continue;
            }
            0x593C45 => {
                eax = self.m.r32(esi);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x593D10));
                continue;
            }
            0x593C4E => {
                esi = self.m.r32(esi.wrapping_add(4));
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                pc = 0x593C45;
                continue;
            }
            0x593C56 => {
                edi = self.m.r32(esi.wrapping_add(4));
                eax = self.m.r32(edi);
                fl_a = eax; fl_b = 0x838;
                if fl_a >= fl_b { pc = 0x593C68; continue; }
                pc = 0x593C62;
                continue;
            }
            0x593C62 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x593C68);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x593C68); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x593C40, 0x593C68);
                pc = 0x593C68;
                continue;
            }
            0x593C68 => {
                edx = (edx & !0xFF) | (((self.m.r8(esi) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = ((0xA) & 0xFF);
                edx = (edx & !0xFF) | (((edx & 0xFF).wrapping_sub(0xA)) & 0xFF);
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                ecx = eax;
                if fl_a == fl_b { pc = 0x593CA7; continue; }
                pc = 0x593C74;
                continue;
            }
            0x593C74 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x593C74; continue; }
                pc = 0x593C7C;
                continue;
            }
            0x593C7C => {
                fl_a = ecx; fl_b = eax;
                if fl_a == fl_b { pc = 0x593CA7; continue; }
                pc = 0x593C80;
                continue;
            }
            0x593C80 => {
                eax = (eax & !0xFF) | (((self.m.r8(ecx.wrapping_sub(1)) as u32)) & 0xFF);
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                esi = (((eax & 0xFF) as u8 as i8 as i32) as u32);
                ebx = esi.wrapping_sub(0x11);
                fl_a = ebx; fl_b = 8;
                if fl_a >= fl_b { pc = 0x593D00; continue; }
                pc = 0x593C91;
                continue;
            }
            0x593C91 => {
                ecx = (edx & 0xFF);
                edx = (eax & 0xFF);
                let addo = 0x11;
                ecx = ecx.wrapping_add(0x11);
                fl_a = ecx; fl_b = addo;
                fl_a = edx; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x593CA7; continue; }
                pc = 0x593C9E;
                continue;
            }
            0x593C9E => {
                esi = edi.wrapping_add(esi.wrapping_mul(8)).wrapping_sub(0x84);
                pc = 0x593C45;
                continue;
            }
            0x593CA7 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | ((0x3A) & 0xFF);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x593CAD => {
                eax = (self.m.r8(esi.wrapping_add(4)) as u32);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x593CB7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5938f0(&mut r) { self.gen_bt.push(0x593CB7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x593C40, 0x593CB7);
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
            0x593CBB => {
                esi = self.m.r32(esi.wrapping_add(4));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x593CA7; continue; }
                pc = 0x593CC2;
                continue;
            }
            0x593CC2 => {
                eax = esi;
                edx = eax.wrapping_add(1);
                pc = 0x593CC7;
                continue;
            }
            0x593CC7 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x593CC7; continue; }
                pc = 0x593CD0;
                continue;
            }
            0x593CD0 => {
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                if fl_a == fl_b { pc = 0x593CA7; continue; }
                pc = 0x593CD4;
                continue;
            }
            0x593CD4 => {
                ecx = (self.m.r8(esi.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(1)) as u32);
                pc = 0x593CD9;
                continue;
            }
            0x593CD9 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x593CDF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5938f0(&mut r) { self.gen_bt.push(0x593CDF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x593C40, 0x593CDF);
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
            0x593CE3 => {
                ecx = self.m.r32(esi.wrapping_add(4));
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x593CEE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593a30(&mut r) { self.gen_bt.push(0x593CEE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x593C40, 0x593CEE);
                esi = self.m.r32(esi.wrapping_add(4));
                fl_a = self.m.r32(esi); fl_b = eax;
                if fl_a > fl_b { pc = 0x593CA7; continue; }
                pc = 0x593CF5;
                continue;
            }
            0x593CF5 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = esi.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x593C40;
                continue;
            }
            0x593D00 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(ecx) as u32)) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = ((0x1F) & 0xFF);
                if fl_a != fl_b { pc = 0x593CD9; continue; }
                pc = 0x593D07;
                continue;
            }
            0x593D07 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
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

    /// WA 0x593d60 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_593d60(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x593D60, 0);
        let mut pc = 0x593D60u32;
        loop {
            match pc {
            0x593D60 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ebp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                pc = 0x593D71;
                continue;
            }
            0x593D71 => {
                eax = self.m.r32(esi);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x594100));
                continue;
            }
            0x593D7A => {
                ecx = self.m.r32(esi.wrapping_add(4));
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x593D85);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593a30(&mut r) { self.gen_bt.push(0x593D85); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x593D60, 0x593D85);
                ecx = self.m.r32(esi.wrapping_add(4));
                ecx = self.m.r32(ecx);
                fl_a = ecx; fl_b = eax;
                if fl_a <= fl_b { pc = 0x593D92; continue; }
                pc = 0x593D8E;
                continue;
            }
            0x593D8E => {
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                pc = 0x593D94;
                continue;
            }
            0x593D92 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x593D94;
                continue;
            }
            0x593D94 => {
                eax = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if (fl_a.wrapping_sub(fl_b) as i32) < 0 { pc = 0x5940F6; continue; }
                pc = 0x593DA2;
                continue;
            }
            0x593DA2 => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x593DB3; continue; }
                pc = 0x593DA6;
                continue;
            }
            0x593DA6 => {
                edx = self.m.r32(ebx);
                self.m.w8(edx, (0x20) as u8);
                let addo = 1;
                { let v = (self.m.r32(ebx).wrapping_add(1)); self.m.w32(ebx, v); }
                fl_a = self.m.r32(ebx); fl_b = addo;
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x593DA6; continue; }
                pc = 0x593DB3;
                continue;
            }
            0x593DB3 => {
                esi = self.m.r32(esi.wrapping_add(4));
                self.m.w32(ebp.wrapping_add(0xC), (eax));
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                pc = 0x593D71;
                continue;
            }
            0x593DBE => {
                eax = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = eax; fl_b = 1;
                if fl_a > fl_b { pc = 0x593DD4; continue; }
                pc = 0x593DC6;
                continue;
            }
            0x593DC6 => {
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
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x593DD4 => {
                ecx = self.m.r32(esi.wrapping_add(4));
                edx = self.m.r32(ebx);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x64CBDC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x593DE9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d85a2(&mut r) { self.gen_bt.push(0x593DE9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x593D60, 0x593DE9);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x593FD0;
                continue;
            }
            0x593DF1 => {
                eax = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = eax; fl_b = 1;
                if fl_a <= fl_b { pc = 0x593DC6; continue; }
                pc = 0x593DF9;
                continue;
            }
            0x593DF9 => {
                ecx = self.m.r32(esi.wrapping_add(4));
                edx = self.m.r32(ebx);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x66B8C4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x593E0E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d85a2(&mut r) { self.gen_bt.push(0x593E0E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x593D60, 0x593E0E);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x593FD0;
                continue;
            }
            0x593E16 => {
                eax = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = eax; fl_b = 1;
                if fl_a <= fl_b { pc = 0x593DC6; continue; }
                pc = 0x593E1E;
                continue;
            }
            0x593E1E => {
                ecx = self.m.r32(esi.wrapping_add(4));
                edx = self.m.r32(ebx);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x66B8C8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x593E33);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d85a2(&mut r) { self.gen_bt.push(0x593E33); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x593D60, 0x593E33);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x593FD0;
                continue;
            }
            0x593E3B => {
                eax = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = eax; fl_b = 1;
                if fl_a <= fl_b { pc = 0x593DC6; continue; }
                pc = 0x593E43;
                continue;
            }
            0x593E43 => {
                ecx = self.m.r32(esi.wrapping_add(4));
                edx = self.m.r32(ebx);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x652774; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x593E58);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d85a2(&mut r) { self.gen_bt.push(0x593E58); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x593D60, 0x593E58);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x593FD0;
                continue;
            }
            0x593E60 => {
                eax = 1;
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = eax;
                if fl_a <= fl_b { pc = 0x5940F6; continue; }
                pc = 0x593E6E;
                continue;
            }
            0x593E6E => {
                ecx = self.m.r32(ebx);
                edx = (edx & !0xFF) | (((self.m.r8(esi.wrapping_add(4)) as u32)) & 0xFF);
                self.m.w8(ecx, ((edx & 0xFF)) as u8);
                let addo = eax;
                { let v = (self.m.r32(ebx).wrapping_add(eax)); self.m.w32(ebx, v); }
                fl_a = self.m.r32(ebx); fl_b = addo;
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
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x593E82 => {
                esi = self.m.r32(esi.wrapping_add(4));
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x593EB6; continue; }
                pc = 0x593E89;
                continue;
            }
            0x593E89 => {
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = 6;
                if fl_a <= fl_b { pc = 0x593DC6; continue; }
                pc = 0x593E93;
                continue;
            }
            0x593E93 => {
                eax = self.m.r32(ebx);
                ecx = self.m.r32(0x66B8CC);
                self.m.w32(eax, (ecx));
                edx = (edx & !0xFFFF) | (((self.m.r16(0x66B8D0) as u32)) & 0xFFFF);
                self.m.w16(eax.wrapping_add(4), ((edx & 0xFFFF)) as u16);
                let addo = 6;
                { let v = (self.m.r32(ebx).wrapping_add(6)); self.m.w32(ebx, v); }
                fl_a = self.m.r32(ebx); fl_b = addo;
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
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x593EB6 => {
                eax = esi;
                edx = eax.wrapping_add(1);
                pc = 0x593EC0;
                continue;
            }
            0x593EC0 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x593EC0; continue; }
                pc = 0x593EC9;
                continue;
            }
            0x593EC9 => {
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edi = eax;
                fl_a = edi; fl_b = self.m.r32(ebp.wrapping_add(0xC));
                if fl_a >= fl_b { pc = 0x593DC6; continue; }
                pc = 0x593ED6;
                continue;
            }
            0x593ED6 => {
                eax = self.m.r32(ebx);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x593EE0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x593EE0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x593D60, 0x593EE0);
                let addo = edi;
                { let v = (self.m.r32(ebx).wrapping_add(edi)); self.m.w32(ebx, v); }
                fl_a = self.m.r32(ebx); fl_b = addo;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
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
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x593EF0 => {
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = ecx; fl_b = 1;
                if fl_a <= fl_b { pc = 0x593DC6; continue; }
                pc = 0x593EFC;
                continue;
            }
            0x593EFC => {
                esi = self.m.r32(esi.wrapping_add(4));
                eax = esi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = 0;
                fl_a = 0; fl_b = 0;
                edi = 0x3C;
                { let n = ((edx as u64) << 32) | eax as u64; let d = edi as u64; if d == 0 { return Err(Gap::Insn(0x593F0D)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 0;
                fl_a = 0; fl_b = 0;
                { let n = ((edx as u64) << 32) | eax as u64; let d = edi as u64; if d == 0 { return Err(Gap::Insn(0x593F12)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                eax = 0x91A2B3C5;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                let addo = esi;
                edx = edx.wrapping_add(esi);
                fl_a = edx; fl_b = addo;
                fl_c = (((edx as i32) >> (11 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0xB & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x66B8D4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0xFFFFFFFF;
                ecx = ecx.wrapping_add(0xFFFFFFFF);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x593FC5;
                continue;
            }
            0x593F37 => {
                eax = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = eax; fl_b = 1;
                if fl_a <= fl_b { pc = 0x593DC6; continue; }
                pc = 0x593F43;
                continue;
            }
            0x593F43 => {
                esi = self.m.r32(esi.wrapping_add(4));
                edx = self.m.r32(esi);
                ecx = self.m.r32(esi.wrapping_add(4));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0xC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x14));
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebx);
                let addo = 0x76C;
                ecx = ecx.wrapping_add(0x76C);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x65A114; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x593F77);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d85a2(&mut r) { self.gen_bt.push(0x593F77); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x593D60, 0x593F77);
                let addo = 0x24;
                esp = esp.wrapping_add(0x24);
                fl_a = esp; fl_b = addo;
                pc = 0x593FD0;
                continue;
            }
            0x593F7C => {
                eax = 1;
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = eax;
                if fl_a <= fl_b { pc = 0x5940F6; continue; }
                pc = 0x593F8A;
                continue;
            }
            0x593F8A => {
                eax = self.m.r32(esi.wrapping_add(4));
                edi = esp.wrapping_add(0x14);
                esi = esp.wrapping_add(0x10);
                self.m.w32(esp.wrapping_add(0x10), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x593F9E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593840(&mut r) { self.gen_bt.push(0x593F9E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x593D60, 0x593F9E);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                ecx = 0x66B8E4;
                if fl_a != 0 { pc = 0x593FAC; continue; }
                pc = 0x593FA7;
                continue;
            }
            0x593FA7 => {
                ecx = 0x66B8C4;
                pc = 0x593FAC;
                continue;
            }
            0x593FAC => {
                edx = (((eax & 0xFF) as u8 as i8 as i32) as u32);
                eax = self.m.r32(esp.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x14));
                let addo = 0x30;
                eax = eax.wrapping_add(0x30);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0xC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x593FC5;
                continue;
            }
            0x593FC5 => {
                ecx = self.m.r32(ebx);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x593FCD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d85a2(&mut r) { self.gen_bt.push(0x593FCD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x593D60, 0x593FCD);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                pc = 0x593FD0;
                continue;
            }
            0x593FD0 => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x5940F6; continue; }
                pc = 0x593FD8;
                continue;
            }
            0x593FD8 => {
                let addo = eax;
                { let v = (self.m.r32(ebx).wrapping_add(eax)); self.m.w32(ebx, v); }
                fl_a = self.m.r32(ebx); fl_b = addo;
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
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x593FE5 => {
                edi = self.m.r32(ebp.wrapping_add(0xC));
                ecx = self.m.r32(esi.wrapping_add(4));
                edx = self.m.r32(ebx);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x593FFB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593d60(&mut r) { self.gen_bt.push(0x593FFB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x593D60, 0x593FFB);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5940F6; continue; }
                pc = 0x594003;
                continue;
            }
            0x594003 => {
                eax = self.m.r32(ebx);
                ecx = self.m.r32(esi.wrapping_add(4));
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x14));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x14)));
                ecx = self.m.r32(ecx);
                fl_a = ecx; fl_b = eax;
                if fl_a <= fl_b { pc = 0x594016; continue; }
                pc = 0x594012;
                continue;
            }
            0x594012 => {
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                pc = 0x594018;
                continue;
            }
            0x594016 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x594018;
                continue;
            }
            0x594018 => {
                fl_a = edi; fl_b = ecx;
                edi = edi.wrapping_sub(ecx);
                fl_a = edi; fl_b = eax;
                edi = edi.wrapping_sub(eax);
                fl_a = edi; fl_b = 1;
                edi = edi.wrapping_sub(1);
                if (fl_a.wrapping_sub(fl_b) as i32) >= 0 { pc = 0x59402C; continue; }
                pc = 0x594021;
                continue;
            }
            0x594021 => {
                eax = edi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x59402C => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5940F4; continue; }
                pc = 0x594034;
                continue;
            }
            0x594034 => {
                edx = self.m.r32(ebx);
                self.m.w8(edx, (0x20) as u8);
                let addo = 1;
                { let v = (self.m.r32(ebx).wrapping_add(1)); self.m.w32(ebx, v); }
                fl_a = self.m.r32(ebx); fl_b = addo;
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x594034; continue; }
                pc = 0x594041;
                continue;
            }
            0x594041 => {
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
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x59404C => {
                eax = self.m.r32(esi.wrapping_add(4));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = self.m.r32(eax);
                fl_a = eax; fl_b = 0x838;
                if fl_a >= fl_b { pc = 0x594062; continue; }
                pc = 0x59405C;
                continue;
            }
            0x59405C => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x594062);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x594062); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x593D60, 0x594062);
                pc = 0x594062;
                continue;
            }
            0x594062 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(esi) as u32)) & 0xFF);
                edx = self.m.r32(ebx);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = ((0xA) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_sub(0xA)) & 0xFF);
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                self.m.w8(esp.wrapping_add(0xF), ((ecx & 0xFF)) as u8);
                self.m.w32(esp.wrapping_add(0x10), (edx));
                edi = eax;
                if fl_a == fl_b { pc = 0x5940F4; continue; }
                pc = 0x594078;
                continue;
            }
            0x594078 => {
                pc = 0x594084;
                continue;
            }
            0x594080 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(esp.wrapping_add(0xF)) as u32)) & 0xFF);
                pc = 0x594084;
                continue;
            }
            0x594084 => {
                eax = (eax & !0xFF) | (((self.m.r8(edi) as u32)) & 0xFF);
                esi = (((eax & 0xFF) as u8 as i8 as i32) as u32);
                edx = esi.wrapping_sub(0x11);
                fl_a = edx; fl_b = 8;
                if fl_a >= fl_b { pc = 0x5940C0; continue; }
                pc = 0x594091;
                continue;
            }
            0x594091 => {
                ecx = (ecx & 0xFF);
                edx = (eax & 0xFF);
                let addo = 0x11;
                ecx = ecx.wrapping_add(0x11);
                fl_a = ecx; fl_b = addo;
                fl_a = edx; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5940B9; continue; }
                pc = 0x59409E;
                continue;
            }
            0x59409E => {
                eax = self.m.r32(ebp.wrapping_add(0xC));
                ecx = self.m.r32(esp.wrapping_add(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ecx.wrapping_add(esi.wrapping_mul(8)).wrapping_sub(0x84);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5940B3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593d60(&mut r) { self.gen_bt.push(0x5940B3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x593D60, 0x5940B3);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5940F6; continue; }
                pc = 0x5940B7;
                continue;
            }
            0x5940B7 => {
                pc = 0x5940EC;
                continue;
            }
            0x5940B9 => {
                edx = self.m.r32(ebx);
                self.m.w8(edx, (0x3F) as u8);
                pc = 0x5940E9;
                continue;
            }
            0x5940C0 => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x1F) & 0xFF);
                if fl_a != fl_b { pc = 0x5940E5; continue; }
                pc = 0x5940C4;
                continue;
            }
            0x5940C4 => {
                eax = self.m.r32(ebx);
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x10));
                if fl_a != fl_b { pc = 0x5940D1; continue; }
                pc = 0x5940CC;
                continue;
            }
            0x5940CC => {
                self.m.w8(eax, (0x3A) as u8);
                pc = 0x5940E9;
                continue;
            }
            0x5940D1 => {
                eax = (self.m.r8(eax.wrapping_sub(1)) as u32);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5940DB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5938f0(&mut r) { self.gen_bt.push(0x5940DB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x593D60, 0x5940DB);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5940EC; continue; }
                pc = 0x5940DF;
                continue;
            }
            0x5940DF => {
                ecx = self.m.r32(ebx);
                self.m.w8(ecx, ((eax & 0xFF)) as u8);
                pc = 0x5940E9;
                continue;
            }
            0x5940E5 => {
                edx = self.m.r32(ebx);
                self.m.w8(edx, ((eax & 0xFF)) as u8);
                pc = 0x5940E9;
                continue;
            }
            0x5940E9 => {
                let addo = 1;
                { let v = (self.m.r32(ebx).wrapping_add(1)); self.m.w32(ebx, v); }
                fl_a = self.m.r32(ebx); fl_b = addo;
                pc = 0x5940EC;
                continue;
            }
            0x5940EC => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = (((self.m.r8(edi) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x594080; continue; }
                pc = 0x5940F4;
                continue;
            }
            0x5940F4 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5940F6;
                continue;
            }
            0x5940F6 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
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

}
