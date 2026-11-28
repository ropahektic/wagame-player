//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x548020 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_548020(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x548020, 0);
        let mut pc = 0x548020u32;
        loop {
            match pc {
            0x548020 => {
                fl_a = esp; fl_b = 0x40C;
                esp = esp.wrapping_sub(0x40C);
                edx = self.m.r32(esp.wrapping_add(0x410));
                self.m.w32(esp.wrapping_add(8), (ecx));
                self.m.w32(esp, (eax));
                eax = self.m.r32(esp.wrapping_add(0x414));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (edx));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x14);
                self.m.w32(esp.wrapping_add(8), (1));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x548056);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x548056); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548020, 0x548056);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54806F; continue; }
                pc = 0x54805A;
                continue;
            }
            0x54805A => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x55; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54806F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54806F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548020, 0x54806F);
                pc = 0x54806F;
                continue;
            }
            0x54806F => {
                let addo = 0x40C;
                esp = esp.wrapping_add(0x40C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x548080 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_548080(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x548080, 0);
        let mut pc = 0x548080u32;
        loop {
            match pc {
            0x548080 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0x408;
                esp = esp.wrapping_sub(0x408);
                edx = self.m.r32(ebp.wrapping_add(8));
                self.m.w32(esp.wrapping_add(8), (ecx));
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = self.m.r32(ebp.wrapping_add(0x14));
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                self.m.w32(esp.wrapping_add(4), (eax));
                eax = self.m.r32(ebp.wrapping_add(0xC));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (edx));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x14);
                self.m.w32(esp.wrapping_add(4), (1));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5480C3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x5480C3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548080, 0x5480C3);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5480DC; continue; }
                pc = 0x5480C7;
                continue;
            }
            0x5480C7 => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5480DC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5480DC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548080, 0x5480DC);
                pc = 0x5480DC;
                continue;
            }
            0x5480DC => {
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

    /// WA 0x5480f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5480f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5480F0, 0);
        let mut pc = 0x5480F0u32;
        loop {
            match pc {
            0x5480F0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x14));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp); fl_b = ecx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                if fl_a == fl_b { pc = 0x5481D3; continue; }
                pc = 0x548106;
                continue;
            }
            0x548106 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(ebp.wrapping_add(ecx.wrapping_mul(4))); fl_b = 0;
                if fl_a != fl_b { pc = 0x548106; continue; }
                pc = 0x548110;
                continue;
            }
            0x548110 => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5481D3; continue; }
                pc = 0x548118;
                continue;
            }
            0x548118 => {
                ebx = self.m.r32(esp.wrapping_add(0x18));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(eax.wrapping_add(0x5CC));
                let addo = self.m.r32(eax.wrapping_add(0x45EC));
                edx = edx.wrapping_add(self.m.r32(eax.wrapping_add(0x45EC)));
                fl_a = edx; fl_b = addo;
                edx = edx.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                edx = edx.wrapping_add(0x3C6EF35F);
                fl_a = edx; fl_b = addo;
                esi = (edx & 0xFF);
                self.m.w32(eax.wrapping_add(0x45EC), (edx));
                edx = 0;
                fl_a = 0; fl_b = 0;
                eax = esi;
                { let n = ((edx as u64) << 32) | eax as u64; let d = ecx as u64; if d == 0 { return Err(Gap::Insn(0x548144)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = edi & edi; fl_b = 0;
                eax = edx;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                if (fl_a as i32) >= 0 { pc = 0x5481A7; continue; }
                pc = 0x548150;
                continue;
            }
            0x548150 => {
                ebp = self.m.r32(ebx.wrapping_add(0x2C));
                fl_a = (((self.m.r8(ebp.wrapping_add(0x7E2B)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x5481A1; continue; }
                pc = 0x54815C;
                continue;
            }
            0x54815C => {
                edx = self.m.r32(esp.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx) as u32)) & 0xFF); fl_b = ((0x21) & 0xFF);
                if fl_a != fl_b { pc = 0x5481A1; continue; }
                pc = 0x548165;
                continue;
            }
            0x548165 => {
                edi = !edi;
                ebx = (self.m.r8(edi.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(0x554)) as u32);
                fl_a = ecx; fl_b = ebx;
                if fl_a != fl_b { pc = 0x548186; continue; }
                pc = 0x548173;
                continue;
            }
            0x548173 => {
                ecx = self.m.r32(ebp.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0x56C));
                ebx = self.m.r32(esp.wrapping_add(0x18));
                edx = eax;
                edi = (self.m.r8(edx.wrapping_add(ecx.wrapping_mul(1))) as u32);
                pc = 0x5481A3;
                continue;
            }
            0x548186 => {
                eax = esi;
                edx = 0;
                fl_a = 0; fl_b = 0;
                { let n = ((edx as u64) << 32) | eax as u64; let d = ebx as u64; if d == 0 { return Err(Gap::Insn(0x54818A)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                ecx = self.m.r32(ebp.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0x56C));
                eax = self.m.r32(esp.wrapping_add(0x10));
                ebx = self.m.r32(esp.wrapping_add(0x18));
                edi = (self.m.r8(edx.wrapping_add(ecx.wrapping_mul(1))) as u32);
                pc = 0x5481A3;
                continue;
            }
            0x5481A1 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5481A3;
                continue;
            }
            0x5481A3 => {
                ebp = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x5481A7;
                continue;
            }
            0x5481A7 => {
                eax = self.m.r32(ebp.wrapping_add(eax.wrapping_mul(4)));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5481D3; continue; }
                pc = 0x5481AF;
                continue;
            }
            0x5481AF => {
                edx = self.m.r32(esp.wrapping_add(0x24));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 5;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5481C2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x5481C2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5480F0, 0x5481C2);
                ecx = self.m.r32(esp.wrapping_add(0x30));
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5481D3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547fc0(&mut r) { self.gen_bt.push(0x5481D3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5480F0, 0x5481D3);
                pc = 0x5481D3;
                continue;
            }
            0x5481D3 => {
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

    /// WA 0x5481e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5481e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5481E0, 0);
        let mut pc = 0x5481E0u32;
        loop {
            match pc {
            0x5481E0 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x18));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp); fl_b = ecx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                if fl_a == fl_b { pc = 0x5482D5; continue; }
                pc = 0x5481F8;
                continue;
            }
            0x5481F8 => {
                pc = 0x548200;
                continue;
            }
            0x548200 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(ebp.wrapping_add(ecx.wrapping_mul(4))); fl_b = 0;
                if fl_a != fl_b { pc = 0x548200; continue; }
                pc = 0x54820A;
                continue;
            }
            0x54820A => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5482D5; continue; }
                pc = 0x548212;
                continue;
            }
            0x548212 => {
                ebx = self.m.r32(esp.wrapping_add(0x1C));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(eax.wrapping_add(0x5CC));
                let addo = self.m.r32(eax.wrapping_add(0x45EC));
                edx = edx.wrapping_add(self.m.r32(eax.wrapping_add(0x45EC)));
                fl_a = edx; fl_b = addo;
                edx = edx.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                edx = edx.wrapping_add(0x3C6EF35F);
                fl_a = edx; fl_b = addo;
                esi = (edx & 0xFF);
                self.m.w32(eax.wrapping_add(0x45EC), (edx));
                edx = 0;
                fl_a = 0; fl_b = 0;
                eax = esi;
                { let n = ((edx as u64) << 32) | eax as u64; let d = ecx as u64; if d == 0 { return Err(Gap::Insn(0x54823E)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = edi & edi; fl_b = 0;
                eax = edx;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                if (fl_a as i32) >= 0 { pc = 0x5482A1; continue; }
                pc = 0x54824A;
                continue;
            }
            0x54824A => {
                ebp = self.m.r32(ebx.wrapping_add(0x2C));
                fl_a = (((self.m.r8(ebp.wrapping_add(0x7E2B)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x54829B; continue; }
                pc = 0x548256;
                continue;
            }
            0x548256 => {
                edx = self.m.r32(esp.wrapping_add(0x28));
                fl_a = (((self.m.r8(edx) as u32)) & 0xFF); fl_b = ((0x21) & 0xFF);
                if fl_a != fl_b { pc = 0x54829B; continue; }
                pc = 0x54825F;
                continue;
            }
            0x54825F => {
                edi = !edi;
                ebx = (self.m.r8(edi.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(0x554)) as u32);
                fl_a = ecx; fl_b = ebx;
                if fl_a != fl_b { pc = 0x548280; continue; }
                pc = 0x54826D;
                continue;
            }
            0x54826D => {
                ecx = self.m.r32(ebp.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0x56C));
                ebx = self.m.r32(esp.wrapping_add(0x1C));
                edx = eax;
                edi = (self.m.r8(edx.wrapping_add(ecx.wrapping_mul(1))) as u32);
                pc = 0x54829D;
                continue;
            }
            0x548280 => {
                eax = esi;
                edx = 0;
                fl_a = 0; fl_b = 0;
                { let n = ((edx as u64) << 32) | eax as u64; let d = ebx as u64; if d == 0 { return Err(Gap::Insn(0x548284)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                ecx = self.m.r32(ebp.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0x56C));
                eax = self.m.r32(esp.wrapping_add(0x14));
                ebx = self.m.r32(esp.wrapping_add(0x1C));
                edi = (self.m.r8(edx.wrapping_add(ecx.wrapping_mul(1))) as u32);
                pc = 0x54829D;
                continue;
            }
            0x54829B => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x54829D;
                continue;
            }
            0x54829D => {
                ebp = self.m.r32(esp.wrapping_add(0x20));
                pc = 0x5482A1;
                continue;
            }
            0x5482A1 => {
                edx = self.m.r32(ebp.wrapping_add(eax.wrapping_mul(4)));
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x5482D5; continue; }
                pc = 0x5482A9;
                continue;
            }
            0x5482A9 => {
                esi = self.m.r32(esp.wrapping_add(0x2C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x30));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 5;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5482C4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x5482C4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5481E0, 0x5482C4);
                ecx = self.m.r32(esp.wrapping_add(0x3C));
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5482D5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547fc0(&mut r) { self.gen_bt.push(0x5482D5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5481E0, 0x5482D5);
                pc = 0x5482D5;
                continue;
            }
            0x5482D5 => {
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

    /// WA 0x5482e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5482e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5482E0, 0);
        let mut pc = 0x5482E0u32;
        loop {
            match pc {
            0x5482E0 => {
                ecx = self.m.r32(eax.wrapping_add(0x2C));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5482F0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5625a0(&mut r) { self.gen_bt.push(0x5482F0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5482E0, 0x5482F0);
                eax = self.m.r32(esp.wrapping_add(0xC));
                edx = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(esi.wrapping_add(0x40), (ebx));
                let addo = edi;
                ebx = ebx.wrapping_add(edi);
                fl_a = ebx; fl_b = addo;
                ebx = ebx & 0xFFFF;
                fl_a = ebx; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x30), (eax));
                eax = self.m.r32(esp.wrapping_add(8));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                self.m.w32(esi.wrapping_add(0x34), (ebx));
                self.m.w32(esi, (0x669D38));
                self.m.w32(esi.wrapping_add(0x20), (0x17));
                self.m.w32(esi.wrapping_add(0x44), (edi));
                self.m.w32(esi.wrapping_add(0x48), (edx));
                self.m.w32(esi.wrapping_add(0x4C), (ecx));
                self.m.w32(esi.wrapping_add(0x50), (ecx));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == fl_b { pc = 0x54835D; continue; }
                pc = 0x54832D;
                continue;
            }
            0x54832D => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x54834A; continue; }
                pc = 0x548332;
                continue;
            }
            0x548332 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                eax = esi;
                if fl_a != fl_b { pc = 0x54836D; continue; }
                pc = 0x548339;
                continue;
            }
            0x548339 => {
                self.m.w32(esi.wrapping_add(0x38), (0xCC));
                self.m.w32(esi.wrapping_add(0x3C), (0x26A));
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x54834A => {
                self.m.w32(esi.wrapping_add(0x38), (0x166));
                self.m.w32(esi.wrapping_add(0x3C), (0x269));
                eax = esi;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x54835D => {
                self.m.w32(esi.wrapping_add(0x38), (0x200));
                self.m.w32(esi.wrapping_add(0x3C), (0x268));
                eax = esi;
                pc = 0x54836D;
                continue;
            }
            0x54836D => {
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x548370 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_548370(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x548370, 0);
        let mut pc = 0x548370u32;
        loop {
            match pc {
            0x548370 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x548379);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5469c0(&mut r) { self.gen_bt.push(0x548379); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548370, 0x548379);
                self.m.w32(edi, (0x669D38));
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0xFFFFFFFF;
                eax = self.m.r32(esi.wrapping_add(0xC));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x548406; continue; }
                pc = 0x548395;
                continue;
            }
            0x548395 => {
                ecx = eax.wrapping_add(3);
                eax = self.m.r32(esi);
                ecx = ecx & 0xFFFFFFFC;
                fl_a = ecx; fl_b = 0;
                self.m.w32(esi.wrapping_add(0xC), (ecx));
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                ecx = self.m.r32(eax);
                self.m.w32(edi.wrapping_add(0x30), (ecx));
                edx = self.m.r32(eax.wrapping_add(4));
                self.m.w32(edi.wrapping_add(0x34), (edx));
                eax = self.m.r32(eax.wrapping_add(8));
                self.m.w32(edi.wrapping_add(0x38), (eax));
                ecx = self.m.r32(esi.wrapping_add(0xC));
                edx = self.m.r32(esi);
                let addo = 0xF;
                ecx = ecx.wrapping_add(0xF);
                fl_a = ecx; fl_b = addo;
                ecx = ecx & 0xFFFFFFFC;
                fl_a = ecx; fl_b = 0;
                self.m.w32(esi.wrapping_add(0xC), (ecx));
                eax = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(1)));
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esi.wrapping_add(0xC), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5483CF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5238e0(&mut r) { self.gen_bt.push(0x5483CF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548370, 0x5483CF);
                self.m.w32(edi.wrapping_add(0x3C), (eax));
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
                self.m.w32(edi.wrapping_add(0x40), (ecx));
                edx = self.m.r32(eax.wrapping_add(4));
                self.m.w32(edi.wrapping_add(0x44), (edx));
                ecx = self.m.r32(eax.wrapping_add(8));
                self.m.w32(edi.wrapping_add(0x48), (ecx));
                edx = self.m.r32(eax.wrapping_add(0xC));
                self.m.w32(edi.wrapping_add(0x4C), (edx));
                eax = self.m.r32(eax.wrapping_add(0x10));
                self.m.w32(edi.wrapping_add(0x50), (eax));
                let addo = 0x14;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(0x14)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = edi;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x548406 => {
                ecx = self.m.r32(esi);
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                { let v = 0x24; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi.wrapping_add(0x30);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0xC), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54841F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x54841F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548370, 0x54841F);
                let addo = 0x24;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(0x24)); self.m.w32(esi.wrapping_add(0xC), v); }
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

    /// WA 0x548430 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_548430(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x548430, 0);
        let mut pc = 0x548430u32;
        loop {
            match pc {
            0x548430 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0xC));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54843F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562710(&mut r) { self.gen_bt.push(0x54843F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548430, 0x54843F);
                ecx = self.m.r32(esi.wrapping_add(0xC));
                eax = self.m.r32(esi);
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)), (2) as u8);
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0xC));
                edx = self.m.r32(esi);
                self.m.w8(eax.wrapping_add(edx.wrapping_mul(1)), (0x17) as u8);
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0xC));
                self.m.w32(esi.wrapping_add(8), (eax));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0xFFFFFFFF;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5484A3; continue; }
                pc = 0x54846E;
                continue;
            }
            0x54846E => {
                edx = ebx.wrapping_add(0x30);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0xC;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54847C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x54847C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548430, 0x54847C);
                eax = self.m.r32(ebx.wrapping_add(0x3C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x548484);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523850(&mut r) { self.gen_bt.push(0x548484); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548430, 0x548484);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54848C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460b0(&mut r) { self.gen_bt.push(0x54848C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548430, 0x54848C);
                let addo = 0x40;
                ebx = ebx.wrapping_add(0x40);
                fl_a = ebx; fl_b = addo;
                edi = 0x14;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54849A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x54849A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548430, 0x54849A);
                eax = edi.wrapping_sub(0x13);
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
            0x5484A3 => {
                let addo = 0x30;
                ebx = ebx.wrapping_add(0x30);
                fl_a = ebx; fl_b = addo;
                edi = 0x24;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5484B1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x5484B1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548430, 0x5484B1);
                eax = edi.wrapping_sub(0x23);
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

    /// HandleMessage (vtable slot 2; the viewer's render message 3)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5484c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5484C0, 0);
        let mut pc = 0x5484C0u32;
        loop {
            match pc {
            0x5484C0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0xC));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x18));
                eax = ebx;
                fl_a = eax; fl_b = 2;
                eax = eax.wrapping_sub(2);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                if fl_a == fl_b { pc = 0x548536; continue; }
                pc = 0x5484D4;
                continue;
            }
            0x5484D4 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x5484ED; continue; }
                pc = 0x5484D9;
                continue;
            }
            0x5484D9 => {
                fl_a = eax; fl_b = 0x51;
                eax = eax.wrapping_sub(0x51);
                if fl_a != fl_b { pc = 0x5485AA; continue; }
                pc = 0x5484E2;
                continue;
            }
            0x5484E2 => {
                eax = self.m.r32(ebp);
                self.m.w32(esi.wrapping_add(0x50), (eax));
                pc = 0x5485AA;
                continue;
            }
            0x5484ED => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(ecx.wrapping_add(0x764C)); fl_b = 5;
                if fl_a != fl_b { pc = 0x5485AA; continue; }
                pc = 0x5484FD;
                continue;
            }
            0x5484FD => {
                edx = self.m.r32(esi.wrapping_add(0x34));
                eax = self.m.r32(esi.wrapping_add(0x3C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x4C));
                edx = eax.wrapping_add(eax.wrapping_mul(4));
                eax = self.m.r32(esi.wrapping_add(0x48));
                eax = eax.wrapping_add(edx.wrapping_mul(2));
                { let p = (eax as i32 as i64) * (self.m.r32(ecx.wrapping_add(0x8150)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ecx = self.m.r32(ecx.wrapping_add(0x524));
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esi.wrapping_add(0x40));
                eax = eax.wrapping_add(self.m.r32(esi.wrapping_add(0x40)));
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(esi.wrapping_add(0x30));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x44));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x548534);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542060(&mut r) { self.gen_bt.push(0x548534); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5484C0, 0x548534);
                pc = 0x5485AA;
                continue;
            }
            0x548536 => {
                eax = self.m.r32(esi.wrapping_add(0x38));
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x34)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x34), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x34)); fl_b = addo;
                ecx = self.m.r32(esi.wrapping_add(0x4C));
                eax = self.m.r32(esi.wrapping_add(0x48));
                edx = ecx.wrapping_add(ecx.wrapping_mul(4));
                edx = eax.wrapping_add(edx.wrapping_mul(2));
                let addo = edx;
                { let v = (self.m.r32(esi.wrapping_add(0x40)).wrapping_add(edx)); self.m.w32(esi.wrapping_add(0x40), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x40)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(esi.wrapping_add(0x40));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(eax.wrapping_add(0x779C));
                eax = self.m.r32(eax.wrapping_add(0x77A0));
                let addo = 0xFF800000;
                edi = edi.wrapping_add(0xFF800000);
                fl_a = edi; fl_b = addo;
                let addo = 0x800000;
                eax = eax.wrapping_add(0x800000);
                fl_a = eax; fl_b = addo;
                fl_a = edx; fl_b = edi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x548572; continue; }
                pc = 0x54856D;
                continue;
            }
            0x54856D => {
                self.m.w32(esi.wrapping_add(0x40), (eax));
                pc = 0x548579;
                continue;
            }
            0x548572 => {
                fl_a = edx; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x548579; continue; }
                pc = 0x548576;
                continue;
            }
            0x548576 => {
                self.m.w32(esi.wrapping_add(0x40), (edi));
                pc = 0x548579;
                continue;
            }
            0x548579 => {
                edi = self.m.r32(esi.wrapping_add(0x50));
                eax = edi;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x147;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5485A6; continue; }
                pc = 0x54858C;
                continue;
            }
            0x54858C => {
                fl_a = ecx; fl_b = edi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54859B; continue; }
                pc = 0x548590;
                continue;
            }
            0x548590 => {
                let addo = 0x147;
                ecx = ecx.wrapping_add(0x147);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x4C), (ecx));
                pc = 0x5485A9;
                continue;
            }
            0x54859B => {
                let addo = 0xFFFFFEB9;
                ecx = ecx.wrapping_add(0xFFFFFEB9);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x4C), (ecx));
                pc = 0x5485A9;
                continue;
            }
            0x5485A6 => {
                self.m.w32(esi.wrapping_add(0x4C), (edi));
                pc = 0x5485A9;
                continue;
            }
            0x5485A9 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5485AA;
                continue;
            }
            0x5485AA => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                edx = self.m.r32(esp.wrapping_add(0x10));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5485BD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562f30(&mut r) { self.gen_bt.push(0x5485BD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5484C0, 0x5485BD);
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

    /// WA 0x5485d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5485d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5485D0, 0);
        let mut pc = 0x5485D0u32;
        loop {
            match pc {
            0x5485D0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60ABD8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x14));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                ecx = self.m.r32(eax.wrapping_add(0x2C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x548602);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5625a0(&mut r) { self.gen_bt.push(0x548602); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5485D0, 0x548602);
                ebp = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esi.wrapping_add(0xC4), (0x10000));
                self.m.w32(esi.wrapping_add(0x34), (ebp));
                self.m.w32(esi.wrapping_add(0x30), (0x12345678));
                self.m.w32(esi.wrapping_add(0xB8), (ebp));
                fl_a = edi; fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x18), (ebp));
                self.m.w32(esi, (0x669D54));
                self.m.w32(esi.wrapping_add(0x20), (0x1F));
                self.m.w32(esi.wrapping_add(0xC8), (ebx));
                self.m.w32(esi.wrapping_add(0x2944), (ebp));
                self.m.w32(esi.wrapping_add(0x2940), (ebp));
                self.m.w32(esi.wrapping_add(0x2920), (ebp));
                self.m.w32(esi.wrapping_add(0x346C), (ebp));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x548655; continue; }
                pc = 0x548651;
                continue;
            }
            0x548651 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x54865F;
                continue;
            }
            0x548655 => {
                fl_a = edi; fl_b = 0x64;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54865F; continue; }
                pc = 0x54865A;
                continue;
            }
            0x54865A => {
                edi = 0x64;
                pc = 0x54865F;
                continue;
            }
            0x54865F => {
                eax = self.m.r32(esp.wrapping_add(0x2C));
                fl_a = eax; fl_b = ebp;
                self.m.w32(esi.wrapping_add(0xD0), (edi));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x548671; continue; }
                pc = 0x54866D;
                continue;
            }
            0x54866D => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x54867B;
                continue;
            }
            0x548671 => {
                fl_a = eax; fl_b = 0x64;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54867B; continue; }
                pc = 0x548676;
                continue;
            }
            0x548676 => {
                eax = 0x64;
                pc = 0x54867B;
                continue;
            }
            0x54867B => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(esi.wrapping_add(0xCC), (eax));
                eax = ebx;
                eax = eax.wrapping_mul(0x51C);
                self.m.w32(esi.wrapping_add(0xE0), (ebp));
                edx = self.m.r32(ecx.wrapping_add(0x45EC));
                edi = 1;
                self.m.w32(esi.wrapping_add(0x2948), (edx));
                self.m.w32(esi.wrapping_add(0x3468), (ebp));
                fl_a = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4624)); fl_b = edi;
                edx = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5486DE; continue; }
                pc = 0x5486B4;
                continue;
            }
            0x5486B4 => {
                ecx = eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4188);
                pc = 0x5486C0;
                continue;
            }
            0x5486C0 => {
                fl_a = self.m.r32(ecx); fl_b = ebp;
                if fl_a == fl_b { pc = 0x5486CA; continue; }
                pc = 0x5486C4;
                continue;
            }
            0x5486C4 => {
                let addo = edi;
                { let v = (self.m.r32(esi.wrapping_add(0x3468)).wrapping_add(edi)); self.m.w32(esi.wrapping_add(0x3468), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x3468)); fl_b = addo;
                pc = 0x5486CA;
                continue;
            }
            0x5486CA => {
                ebx = self.m.r32(esi.wrapping_add(0x2C));
                let addo = edi;
                edx = edx.wrapping_add(edi);
                fl_a = edx; fl_b = addo;
                let addo = 0x9C;
                ecx = ecx.wrapping_add(0x9C);
                fl_a = ecx; fl_b = addo;
                fl_a = edx; fl_b = self.m.r32(ebx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4624));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5486C0; continue; }
                pc = 0x5486DE;
                continue;
            }
            0x5486DE => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5486E4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_548830(&mut r) { self.gen_bt.push(0x5486E4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5485D0, 0x5486E4);
                edi = self.m.r32(esi.wrapping_add(0xC8));
                ebx = self.m.r32(esi.wrapping_add(0x24));
                { let v = 0x30; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x293C), (ebp));
                self.m.w32(esi.wrapping_add(0x2928), (0xA));
                self.m.w32(esi.wrapping_add(0xD4), (0x64));
                self.m.w32(esi.wrapping_add(0x1C), (0x12));
                self.m.w32(esi.wrapping_add(0x18), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x548718);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x548718); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5485D0, 0x548718);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax, (ecx));
                self.m.w32(eax.wrapping_add(4), (ecx));
                self.m.w32(eax.wrapping_add(8), (ecx));
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                ecx = edi;
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                ecx = ecx.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x12);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                ecx = ecx & 0x800000FF;
                fl_a = ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x548741; continue; }
                pc = 0x548739;
                continue;
            }
            0x548739 => {
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                ecx = ecx | 0xFFFFFF00;
                fl_a = ecx; fl_b = 0;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = 0;
                pc = 0x548741;
                continue;
            }
            0x548741 => {
                edx = self.m.r32(ebx.wrapping_add(ecx.wrapping_mul(4)));
                self.m.w32(eax.wrapping_add(8), (edi));
                self.m.w32(eax.wrapping_add(0xC), (esi));
                self.m.w32(eax, (edx));
                self.m.w32(eax.wrapping_add(4), (0x12));
                self.m.w32(ebx.wrapping_add(ecx.wrapping_mul(4)), (eax));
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

    /// WA 0x548770 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_548770(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x548770, 0);
        let mut pc = 0x548770u32;
        loop {
            match pc {
            0x548770 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x548778);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_548990(&mut r) { self.gen_bt.push(0x548778); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548770, 0x548778);
                fl_a = (((self.m.r8(esp.wrapping_add(8)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x548788; continue; }
                pc = 0x54877F;
                continue;
            }
            0x54877F => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x548785);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x548785); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548770, 0x548785);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x548788;
                continue;
            }
            0x548788 => {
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

    /// WA 0x548790 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_548790(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x548790, 0);
        let mut pc = 0x548790u32;
        loop {
            match pc {
            0x548790 => {
                eax = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60ABD8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x14));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5487B7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5469c0(&mut r) { self.gen_bt.push(0x5487B7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548790, 0x5487B7);
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esi.wrapping_add(0xC4), (0x10000));
                self.m.w32(esi.wrapping_add(0x34), (eax));
                self.m.w32(esi.wrapping_add(0x30), (0x12345678));
                self.m.w32(esi.wrapping_add(0xB8), (eax));
                self.m.w32(esp.wrapping_add(0xC), (eax));
                self.m.w32(esi, (0x669D54));
                eax = self.m.r32(edi.wrapping_add(0xC));
                ecx = self.m.r32(edi);
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                { let v = 0x33A8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esi.wrapping_add(0xC8);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(0xC), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5487FF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5487FF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548790, 0x5487FF);
                let addo = 0x33A8;
                { let v = (self.m.r32(edi.wrapping_add(0xC)).wrapping_add(0x33A8)); self.m.w32(edi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(edi.wrapping_add(0xC)); fl_b = addo;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54880F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_548830(&mut r) { self.gen_bt.push(0x54880F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548790, 0x54880F);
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

    /// WA 0x548830 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_548830(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x548830, 0);
        let mut pc = 0x548830u32;
        loop {
            match pc {
            0x548830 => {
                eax = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60A1E0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x18));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                { let v = 0x3C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_add(0x347C), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54885C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x54885C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548830, 0x54885C);
                esi = eax;
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esi, (eax));
                self.m.w32(esi.wrapping_add(4), (eax));
                self.m.w32(esi.wrapping_add(8), (eax));
                self.m.w32(esi.wrapping_add(0xC), (eax));
                self.m.w32(esi.wrapping_add(0x10), (eax));
                self.m.w32(esi.wrapping_add(0x14), (eax));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x18), (eax));
                self.m.w32(esp.wrapping_add(0x20), (esi));
                fl_a = esi; fl_b = edi;
                self.m.w32(esp.wrapping_add(0x18), (edi));
                if fl_a == fl_b { pc = 0x5488B8; continue; }
                pc = 0x548883;
                continue;
            }
            0x548883 => {
                { let v = 0x120; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(4), (0x100));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x548894);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x548894); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548830, 0x548894);
                { let v = 0x100; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = eax;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5488A2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5488A2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548830, 0x5488A2);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esi, (ebx));
                self.m.w32(esi.wrapping_add(0x18), (edi));
                self.m.w32(esi.wrapping_add(0x14), (edi));
                self.m.w32(esi.wrapping_add(0x10), (edi));
                self.m.w32(esi.wrapping_add(0xC), (edi));
                self.m.w32(esi.wrapping_add(8), (edi));
                pc = 0x5488BA;
                continue;
            }
            0x5488B8 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5488BA;
                continue;
            }
            0x5488BA => {
                self.m.w32(esp.wrapping_add(0x18), (0xFFFFFFFF));
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_add(0x3478), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5488CF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5488CF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548830, 0x5488CF);
                esi = eax;
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esi, (eax));
                self.m.w32(esi.wrapping_add(4), (eax));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(esi.wrapping_add(8), (eax));
                self.m.w32(esp.wrapping_add(0x20), (esi));
                fl_a = esi; fl_b = edi;
                self.m.w32(esp.wrapping_add(0x18), (1));
                if fl_a == fl_b { pc = 0x548917; continue; }
                pc = 0x5488EE;
                continue;
            }
            0x5488EE => {
                { let v = 0x258; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(4), (0x47));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5488FF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5488FF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548830, 0x5488FF);
                { let v = 0x238; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = eax;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54890D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x54890D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548830, 0x54890D);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esi.wrapping_add(8), (ebx));
                self.m.w32(esi, (edi));
                pc = 0x548919;
                continue;
            }
            0x548917 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x548919;
                continue;
            }
            0x548919 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(ebp.wrapping_add(0x3484), (edi));
                self.m.w32(ebp.wrapping_add(0x3488), (edi));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp.wrapping_add(0x3480), (esi));
                esi = self.m.r32(esp);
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

    /// WA 0x548940 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_548940(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x548940, 0);
        let mut pc = 0x548940u32;
        loop {
            match pc {
            0x548940 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54894E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562710(&mut r) { self.gen_bt.push(0x54894E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548940, 0x54894E);
                ecx = self.m.r32(esi.wrapping_add(0xC));
                eax = self.m.r32(esi);
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)), (2) as u8);
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0xC));
                edx = self.m.r32(esi);
                self.m.w8(eax.wrapping_add(edx.wrapping_mul(1)), (0x1F) as u8);
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0xC));
                let addo = 0xC8;
                edi = edi.wrapping_add(0xC8);
                fl_a = edi; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x33A8;
                self.m.w32(esi.wrapping_add(8), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54897F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x54897F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548940, 0x54897F);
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

    /// WA 0x548990 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_548990(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x548990, 0);
        let mut pc = 0x548990u32;
        loop {
            match pc {
            0x548990 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                fl_a = self.m.r32(esi.wrapping_add(0x3484)); fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi, (0x669D54));
                if fl_a == fl_b { pc = 0x5489AD; continue; }
                pc = 0x5489A3;
                continue;
            }
            0x5489A3 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(eax.wrapping_add(0x9890)).wrapping_add(0xFFFFFFFF)); self.m.w32(eax.wrapping_add(0x9890), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x9890)); fl_b = addo;
                pc = 0x5489AD;
                continue;
            }
            0x5489AD => {
                edi = self.m.r32(esi.wrapping_add(0x3478));
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x5489C8; continue; }
                pc = 0x5489B7;
                continue;
            }
            0x5489B7 => {
                eax = self.m.r32(edi);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5489BF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x5489BF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548990, 0x5489BF);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5489C5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x5489C5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548990, 0x5489C5);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x5489C8;
                continue;
            }
            0x5489C8 => {
                edi = self.m.r32(esi.wrapping_add(0x3480));
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x5489E4; continue; }
                pc = 0x5489D2;
                continue;
            }
            0x5489D2 => {
                ecx = self.m.r32(edi.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5489DB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x5489DB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548990, 0x5489DB);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5489E1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x5489E1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548990, 0x5489E1);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x5489E4;
                continue;
            }
            0x5489E4 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi, (0x669D1C));
                ecx = esi;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x562820;
                continue;
            }
            0x562820 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60A67B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ecx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(8), (ebx));
                self.m.w32(ebx, (0x669F8C));
                self.m.w32(esp.wrapping_add(0x14), (0));
                eax = self.m.r32(ebx.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x562864; continue; }
                pc = 0x562853;
                continue;
            }
            0x562853 => {
                ecx = eax.wrapping_add(8);
                edi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56285D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdce0(&mut r) { self.gen_bt.push(0x56285D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548990, 0x56285D);
                self.m.w32(ebx.wrapping_add(4), (0));
                pc = 0x562864;
                continue;
            }
            0x562864 => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56286B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562e90(&mut r) { self.gen_bt.push(0x56286B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548990, 0x56286B);
                edi = self.m.r32(ebx.wrapping_add(0x1C));
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x562880; continue; }
                pc = 0x562872;
                continue;
            }
            0x562872 => {
                eax = self.m.r32(ebx.wrapping_add(0x24));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebx.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56287F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_540700(&mut r) { self.gen_bt.push(0x56287F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548990, 0x56287F);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x562880;
                continue;
            }
            0x562880 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x28)); fl_b = 0;
                if fl_a == fl_b { pc = 0x562896; continue; }
                pc = 0x562886;
                continue;
            }
            0x562886 => {
                eax = self.m.r32(ebx.wrapping_add(0x24));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x562896; continue; }
                pc = 0x56288D;
                continue;
            }
            0x56288D => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562893);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x562893); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548990, 0x562893);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x562896;
                continue;
            }
            0x562896 => {
                ecx = self.m.r32(ebx.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56289F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x56289F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548990, 0x56289F);
                ecx = self.m.r32(esp.wrapping_add(0x10));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                edi = self.m.r32(esp);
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

    /// WA 0x548a00 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_548a00(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x548A00, 0);
        let mut pc = 0x548A00u32;
        loop {
            match pc {
            0x548A00 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(eax.wrapping_add(0x3474));
                eax = self.m.r32(eax.wrapping_add(0x2C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(eax.wrapping_add(0x528));
                eax = self.m.r32(edi.wrapping_add(0x20));
                esi = 0;
                fl_a = 0; fl_b = 0;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x548A20;
                continue;
            }
            0x548A20 => {
                fl_a = esi; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x548A8A; continue; }
                pc = 0x548A24;
                continue;
            }
            0x548A24 => {
                ecx = self.m.r32(edi.wrapping_add(0x24));
                ecx = self.m.r32(ecx.wrapping_add(esi.wrapping_mul(4)));
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x548A20; continue; }
                pc = 0x548A31;
                continue;
            }
            0x548A31 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x548A32;
                continue;
            }
            0x548A32 => {
                fl_a = ecx; fl_b = ebp;
                if fl_a == fl_b { pc = 0x548A72; continue; }
                pc = 0x548A36;
                continue;
            }
            0x548A36 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x30)); fl_b = 2;
                if fl_a != fl_b { pc = 0x548A72; continue; }
                pc = 0x548A3C;
                continue;
            }
            0x548A3C => {
                eax = self.m.r32(ebp.wrapping_add(0x84));
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0x84));
                eax = eax.wrapping_sub(self.m.r32(ecx.wrapping_add(0x84)));
                ebx = self.m.r32(ecx.wrapping_add(0x88));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0xA0000;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x548A72; continue; }
                pc = 0x548A5A;
                continue;
            }
            0x548A5A => {
                edx = self.m.r32(ebp.wrapping_add(0x88));
                fl_a = edx; fl_b = ebx;
                edx = edx.wrapping_sub(ebx);
                fl_a = edx; fl_b = 0x110000;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x548A72; continue; }
                pc = 0x548A6A;
                continue;
            }
            0x548A6A => {
                fl_a = ebx; fl_b = self.m.r32(ebp.wrapping_add(0x88));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x548A9F; continue; }
                pc = 0x548A72;
                continue;
            }
            0x548A72 => {
                eax = self.m.r32(edi.wrapping_add(0x20));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x548A77;
                continue;
            }
            0x548A77 => {
                fl_a = esi; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x548A94; continue; }
                pc = 0x548A7B;
                continue;
            }
            0x548A7B => {
                ecx = self.m.r32(edi.wrapping_add(0x24));
                ecx = self.m.r32(ecx.wrapping_add(esi.wrapping_mul(4)));
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x548A77; continue; }
                pc = 0x548A88;
                continue;
            }
            0x548A88 => {
                pc = 0x548A32;
                continue;
            }
            0x548A8A => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x548A31; continue; }
                pc = 0x548A8E;
                continue;
            }
            0x548A8E => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x548A94 => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x548A32; continue; }
                pc = 0x548A98;
                continue;
            }
            0x548A98 => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x548A9F => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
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

    /// WA 0x548ab0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_548ab0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x548AB0, 0);
        let mut pc = 0x548AB0u32;
        loop {
            match pc {
            0x548AB0 => {
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi.wrapping_add(0x3474));
                ebp = self.m.r32(eax.wrapping_add(0x84));
                ebx = self.m.r32(eax.wrapping_add(0x88));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x548AD2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_549c40(&mut r) { self.gen_bt.push(0x548AD2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548AB0, 0x548AD2);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x548B16; continue; }
                pc = 0x548AD6;
                continue;
            }
            0x548AD6 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x548ADD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_549650(&mut r) { self.gen_bt.push(0x548ADD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548AB0, 0x548ADD);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x548B16; continue; }
                pc = 0x548AE1;
                continue;
            }
            0x548AE1 => {
                eax = self.m.r32(esi.wrapping_add(0x24E4));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi.wrapping_add(0x20E4);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x548AFA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_549870(&mut r) { self.gen_bt.push(0x548AFA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548AB0, 0x548AFA);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x548B16; continue; }
                pc = 0x548AFE;
                continue;
            }
            0x548AFE => {
                ecx = esi.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x20E4);
                { let v = 0x64; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x548B0E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54aec0(&mut r) { self.gen_bt.push(0x548B0E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548AB0, 0x548B0E);
                pc = 0x548B0E;
                continue;
            }
            0x548B0E => {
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
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x548B16 => {
                fl_a = self.m.r32(esi.wrapping_add(0x29C0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x548B81; continue; }
                pc = 0x548B1F;
                continue;
            }
            0x548B1F => {
                fl_a = self.m.r32(esi.wrapping_add(0x29B8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x548B81; continue; }
                pc = 0x548B28;
                continue;
            }
            0x548B28 => {
                fl_a = self.m.r32(esi.wrapping_add(0x2D4C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x548B81; continue; }
                pc = 0x548B31;
                continue;
            }
            0x548B31 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                ecx = (self.m.r8(ecx.wrapping_add(0xD93D)) as u32);
                eax = self.m.r32(eax.wrapping_add(0x5E0));
                edx = ecx.wrapping_add(ecx.wrapping_mul(4));
                ecx = ebx;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x548B81; continue; }
                pc = 0x548B52;
                continue;
            }
            0x548B52 => {
                edx = esp.wrapping_add(0x14);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x548B63);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54e6c0(&mut r) { self.gen_bt.push(0x548B63); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548AB0, 0x548B63);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x548B81; continue; }
                pc = 0x548B67;
                continue;
            }
            0x548B67 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                fl_a = ecx; fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x548B81; continue; }
                pc = 0x548B6F;
                continue;
            }
            0x548B6F => {
                edx = self.m.r32(esp.wrapping_add(0x18));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x548B79);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54e3d0(&mut r) { self.gen_bt.push(0x548B79); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548AB0, 0x548B79);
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
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x548B81 => {
                fl_a = self.m.r32(esi.wrapping_add(0x293C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x548BBA; continue; }
                pc = 0x548B8A;
                continue;
            }
            0x548B8A => {
                ecx = self.m.r32(esi.wrapping_add(0x3474));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(8));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1A; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x548B9E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x548B9E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548AB0, 0x548B9E);
                self.m.w32(esi.wrapping_add(0x2928), (0x32));
                self.m.w32(esi.wrapping_add(0x293C), (1));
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
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x548BBA => {
                edx = self.m.r32(esi.wrapping_add(0xC8));
                eax = self.m.r32(esi.wrapping_add(0x3474));
                edx = edx.wrapping_mul(0x51C);
                ebx = self.m.r32(eax.wrapping_add(0x84));
                ebp = self.m.r32(eax.wrapping_add(0x88));
                eax = self.m.r32(esi.wrapping_add(0x2940));
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4620));
                if fl_a != 0 { pc = 0x548C40; continue; }
                pc = 0x548BEC;
                continue;
            }
            0x548BEC => {
                self.m.w32(esi.wrapping_add(0x2940), (edx));
                pc = 0x548BF2;
                continue;
            }
            0x548BF2 => {
                self.m.w32(esi.wrapping_add(0x2944), (edx));
                fl_a = self.m.r32(ecx.wrapping_add(0x5DC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x548B0E; continue; }
                pc = 0x548C05;
                continue;
            }
            0x548C05 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x548C0C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_549650(&mut r) { self.gen_bt.push(0x548C0C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548AB0, 0x548C0C);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x548DB4; continue; }
                pc = 0x548C14;
                continue;
            }
            0x548C14 => {
                self.m.w32(esi.wrapping_add(0xD8), (0x7B));
                self.m.w32(esi.wrapping_add(0x293C), (eax));
                self.m.w32(esi.wrapping_add(0x2928), (0xA));
                self.m.w32(esi.wrapping_add(0xD4), (0x7C));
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
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x548C40 => {
                fl_a = eax; fl_b = edx;
                if fl_a != fl_b { pc = 0x548BF2; continue; }
                pc = 0x548C44;
                continue;
            }
            0x548C44 => {
                fl_a = self.m.r32(esi.wrapping_add(0x2964)); fl_b = 0;
                if fl_a != fl_b { pc = 0x548C5F; continue; }
                pc = 0x548C4D;
                continue;
            }
            0x548C4D => {
                edi = 1;
                fl_a = self.m.r32(esi.wrapping_add(0x3468)); fl_b = edi;
                if fl_a == fl_b { pc = 0x548CCA; continue; }
                pc = 0x548C5A;
                continue;
            }
            0x548C5A => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x548C5F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f320(&mut r) { self.gen_bt.push(0x548C5F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548AB0, 0x548C5F);
                pc = 0x548C5F;
                continue;
            }
            0x548C5F => {
                eax = self.m.r32(esi.wrapping_add(0x2964));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x548CF3; continue; }
                pc = 0x548C6D;
                continue;
            }
            0x548C6D => {
                fl_a = self.m.r32(esi.wrapping_add(0x2958)); fl_b = 0;
                if fl_a != fl_b { pc = 0x548CA0; continue; }
                pc = 0x548C76;
                continue;
            }
            0x548C76 => {
                fl_a = self.m.r32(esi.wrapping_add(0x29C0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x548CA0; continue; }
                pc = 0x548C7F;
                continue;
            }
            0x548C7F => {
                fl_a = self.m.r32(esi.wrapping_add(0x29B8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x548CA0; continue; }
                pc = 0x548C88;
                continue;
            }
            0x548C88 => {
                ecx = self.m.r32(esi.wrapping_add(0x2948));
                ecx = ecx.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                ecx = ecx.wrapping_add(0x3C6EF35F);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x2948), (ecx));
                pc = 0x548CA0;
                continue;
            }
            0x548CA0 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x548CF3; continue; }
                pc = 0x548CA4;
                continue;
            }
            0x548CA4 => {
                self.m.w32(esi.wrapping_add(0x293C), (0));
                self.m.w32(esi.wrapping_add(0x2928), (0xA));
                self.m.w32(esi.wrapping_add(0xD4), (0x7D));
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
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x548CCA => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x548CD1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_548a00(&mut r) { self.gen_bt.push(0x548CD1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548AB0, 0x548CD1);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x548C5F; continue; }
                pc = 0x548CD5;
                continue;
            }
            0x548CD5 => {
                fl_a = self.m.r32(esi.wrapping_add(0x346C)); fl_b = 5;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x548C5F; continue; }
                pc = 0x548CDE;
                continue;
            }
            0x548CDE => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x548CE5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5490d0(&mut r) { self.gen_bt.push(0x548CE5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548AB0, 0x548CE5);
                let addo = edi;
                { let v = (self.m.r32(esi.wrapping_add(0x346C)).wrapping_add(edi)); self.m.w32(esi.wrapping_add(0x346C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x346C)); fl_b = addo;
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
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x548CF3 => {
                fl_a = self.m.r32(esi.wrapping_add(0x29C0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x548D4E; continue; }
                pc = 0x548CFC;
                continue;
            }
            0x548CFC => {
                fl_a = self.m.r32(esi.wrapping_add(0x29B8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x548D4E; continue; }
                pc = 0x548D05;
                continue;
            }
            0x548D05 => {
                edx = esp.wrapping_add(0x14);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x548D16);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54e6c0(&mut r) { self.gen_bt.push(0x548D16); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548AB0, 0x548D16);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x548D4E; continue; }
                pc = 0x548D1A;
                continue;
            }
            0x548D1A => {
                eax = self.m.r32(esi.wrapping_add(0x2948));
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                fl_a = eax & 0x10000; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x2948), (eax));
                if fl_a == 0 { pc = 0x548D4E; continue; }
                pc = 0x548D38;
                continue;
            }
            0x548D38 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(esp.wrapping_add(0x18));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x548D46);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54e3d0(&mut r) { self.gen_bt.push(0x548D46); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548AB0, 0x548D46);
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
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x548D4E => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x548D55);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_549650(&mut r) { self.gen_bt.push(0x548D55); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548AB0, 0x548D55);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x548D8E; continue; }
                pc = 0x548D59;
                continue;
            }
            0x548D59 => {
                ecx = self.m.r32(esi.wrapping_add(0x24E4));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi.wrapping_add(0x20E4);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x548D72);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_549870(&mut r) { self.gen_bt.push(0x548D72); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548AB0, 0x548D72);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x548D8E; continue; }
                pc = 0x548D76;
                continue;
            }
            0x548D76 => {
                ecx = esi.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x20E4);
                { let v = 0x7E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x548D86);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54aec0(&mut r) { self.gen_bt.push(0x548D86); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548AB0, 0x548D86);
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
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x548D8E => {
                self.m.w32(esi.wrapping_add(0x293C), (0));
                self.m.w32(esi.wrapping_add(0x2928), (0xA));
                self.m.w32(esi.wrapping_add(0xD4), (0x7E));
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
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x548DB4 => {
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x548DC0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_549160(&mut r) { self.gen_bt.push(0x548DC0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548AB0, 0x548DC0);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x548DEE; continue; }
                pc = 0x548DC4;
                continue;
            }
            0x548DC4 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                ecx = esi.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x20E4);
                { let v = 0x64; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x548DD8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54aec0(&mut r) { self.gen_bt.push(0x548DD8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548AB0, 0x548DD8);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x548B0E; continue; }
                pc = 0x548DE0;
                continue;
            }
            0x548DE0 => {
                eax = esi;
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
                pc = 0x5490D0;
                continue;
            }
            0x548DEE => {
                fl_a = self.m.r32(esi.wrapping_add(0x29B8)); fl_b = 0;
                if fl_a != fl_b { pc = 0x548E0A; continue; }
                pc = 0x548DF7;
                continue;
            }
            0x548DF7 => {
                ecx = 0x7B;
                eax = esi;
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
                pc = 0x5490A0;
                continue;
            }
            0x548E0A => {
                ecx = esi.wrapping_add(0x294C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x548E18);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_549470(&mut r) { self.gen_bt.push(0x548E18); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548AB0, 0x548E18);
                eax = self.m.r32(esi.wrapping_add(0x2964));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = ecx;
                if fl_a == fl_b { pc = 0x548DF7; continue; }
                pc = 0x548E24;
                continue;
            }
            0x548E24 => {
                fl_a = self.m.r32(esi.wrapping_add(0x2D50)); fl_b = 0x4E20;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x548E52; continue; }
                pc = 0x548E30;
                continue;
            }
            0x548E30 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0x293C), (ecx));
                self.m.w32(esi.wrapping_add(0x2928), (0xA));
                self.m.w32(esi.wrapping_add(0xD4), (0x7D));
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
            0x548E52 => {
                fl_a = eax; fl_b = ecx;
                if fl_a == fl_b { pc = 0x548DF7; continue; }
                pc = 0x548E56;
                continue;
            }
            0x548E56 => {
                fl_a = self.m.r32(esi.wrapping_add(0xD0)); fl_b = 0x32;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x548DF7; continue; }
                pc = 0x548E5F;
                continue;
            }
            0x548E5F => {
                pc = 0x548E30;
                continue;
            }
            0x5490A0 => {
                self.m.w32(eax.wrapping_add(0xD8), (ecx));
                self.m.w32(eax.wrapping_add(0x293C), (0));
                self.m.w32(eax.wrapping_add(0x2928), (0xA));
                self.m.w32(eax.wrapping_add(0xD4), (0x7C));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5490D0 => {
                self.m.w32(eax.wrapping_add(0xD8), (0x64));
                self.m.w32(eax.wrapping_add(0xE0), (0x65));
                self.m.w32(eax.wrapping_add(0x293C), (0));
                self.m.w32(eax.wrapping_add(0x2928), (0xA));
                self.m.w32(eax.wrapping_add(0xD4), (0x6B));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x548e70 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_548e70(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x548E70, 0);
        let mut pc = 0x548E70u32;
        loop {
            match pc {
            0x548E70 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi.wrapping_add(0xC8));
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = eax.wrapping_mul(0x51C);
                edx = self.m.r32(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x4620));
                ecx = self.m.r32(esi.wrapping_add(0x3474));
                eax = self.m.r32(esi.wrapping_add(0x294C));
                fl_a = edx; fl_b = eax;
                ebx = self.m.r32(ecx.wrapping_add(0x84));
                ebp = self.m.r32(ecx.wrapping_add(0x88));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi.wrapping_add(0x294C);
                if fl_a == fl_b { pc = 0x548EDD; continue; }
                pc = 0x548EAF;
                continue;
            }
            0x548EAF => {
                self.m.w32(esi.wrapping_add(0xD8), (0x7D));
                self.m.w32(esi.wrapping_add(0x293C), (0));
                self.m.w32(esi.wrapping_add(0x2928), (0xA));
                self.m.w32(esi.wrapping_add(0xD4), (0x7C));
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
            0x548EDD => {
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x2944));
                if fl_a == fl_b { pc = 0x548F73; continue; }
                pc = 0x548EE9;
                continue;
            }
            0x548EE9 => {
                fl_a = self.m.r32(esi.wrapping_add(0x293C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x548F1A; continue; }
                pc = 0x548EF2;
                continue;
            }
            0x548EF2 => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(8));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1A; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x548F00);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x548F00); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548E70, 0x548F00);
                self.m.w32(esi.wrapping_add(0x2928), (0x32));
                self.m.w32(esi.wrapping_add(0x293C), (1));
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
            0x548F1A => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x2944), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x548F27);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_549650(&mut r) { self.gen_bt.push(0x548F27); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548E70, 0x548F27);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x548F55; continue; }
                pc = 0x548F2B;
                continue;
            }
            0x548F2B => {
                self.m.w32(esi.wrapping_add(0xD8), (0x7E));
                self.m.w32(esi.wrapping_add(0x293C), (eax));
                self.m.w32(esi.wrapping_add(0x2928), (0xA));
                self.m.w32(esi.wrapping_add(0xD4), (0x7C));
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
            0x548F55 => {
                eax = self.m.r32(esi.wrapping_add(0x2960));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi;
                self.m.w32(esi.wrapping_add(0x2948), (eax));
                self.m.w32(esi.wrapping_add(0x2964), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x548F73);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_549470(&mut r) { self.gen_bt.push(0x548F73); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548E70, 0x548F73);
                pc = 0x548F73;
                continue;
            }
            0x548F73 => {
                eax = self.m.r32(esi.wrapping_add(0x2964));
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x548F9D; continue; }
                pc = 0x548F7D;
                continue;
            }
            0x548F7D => {
                self.m.w32(esi.wrapping_add(0x293C), (eax));
                self.m.w32(esi.wrapping_add(0x2928), (0xA));
                self.m.w32(esi.wrapping_add(0xD4), (0x64));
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
            0x548F9D => {
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 4;
                if fl_a > fl_b { pc = 0x549036; continue; }
                pc = 0x548FA9;
                continue;
            }
            0x548FA9 => {
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x54903C));
                continue;
            }
            0x548FB0 => {
                ecx = self.m.r32(esi.wrapping_add(0x2984));
                ecx = esi.wrapping_add(ecx.wrapping_mul(8)).wrapping_add(0x20E4);
                { let v = 0x6F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x548FC6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54aec0(&mut r) { self.gen_bt.push(0x548FC6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548E70, 0x548FC6);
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
            0x548FCC => {
                edx = self.m.r32(esi.wrapping_add(0x2994));
                { let v = 0x6C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi.wrapping_add(edx.wrapping_mul(8)).wrapping_add(0x20E4);
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x548FE2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54aec0(&mut r) { self.gen_bt.push(0x548FE2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548E70, 0x548FE2);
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
            0x548FE8 => {
                eax = self.m.r32(esi.wrapping_add(0x29A8));
                ecx = esi.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x20E4);
                { let v = 0x67; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x548FFE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54aec0(&mut r) { self.gen_bt.push(0x548FFE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548E70, 0x548FFE);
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
            0x549004 => {
                ecx = self.m.r32(esi.wrapping_add(0x2994));
                ecx = esi.wrapping_add(ecx.wrapping_mul(8)).wrapping_add(0x20E4);
                { let v = 0x72; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54901A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54aec0(&mut r) { self.gen_bt.push(0x54901A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548E70, 0x54901A);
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
            0x549020 => {
                edx = self.m.r32(esi.wrapping_add(0x2988));
                { let v = 0x78; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi.wrapping_add(edx.wrapping_mul(8)).wrapping_add(0x20E4);
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x549036);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54aec0(&mut r) { self.gen_bt.push(0x549036); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x548E70, 0x549036);
                pc = 0x549036;
                continue;
            }
            0x549036 => {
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

    /// WA 0x549050 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_549050(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x549050, 0);
        let mut pc = 0x549050u32;
        loop {
            match pc {
            0x549050 => {
                fl_a = self.m.r32(eax.wrapping_add(0x2920)); fl_b = 5;
                self.m.w32(eax.wrapping_add(0x2928), (0xA));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x549078; continue; }
                pc = 0x549063;
                continue;
            }
            0x549063 => {
                self.m.w32(eax.wrapping_add(0x293C), (0));
                self.m.w32(eax.wrapping_add(0xD4), (0x7E));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x549078 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax.wrapping_add(0x2964), (ecx));
                self.m.w32(eax.wrapping_add(0x2944), (ecx));
                self.m.w32(eax.wrapping_add(0x2940), (ecx));
                self.m.w32(eax.wrapping_add(0x293C), (ecx));
                self.m.w32(eax.wrapping_add(0xD4), (0x7B));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5490d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5490d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5490D0, 0);
        let mut pc = 0x5490D0u32;
        loop {
            match pc {
            0x5490D0 => {
                self.m.w32(eax.wrapping_add(0xD8), (0x64));
                self.m.w32(eax.wrapping_add(0xE0), (0x65));
                self.m.w32(eax.wrapping_add(0x293C), (0));
                self.m.w32(eax.wrapping_add(0x2928), (0xA));
                self.m.w32(eax.wrapping_add(0xD4), (0x6B));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x549110 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_549110(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x549110, 0);
        let mut pc = 0x549110u32;
        loop {
            match pc {
            0x549110 => {
                ecx = self.m.r32(eax.wrapping_add(0x30DC));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = 0x65;
                self.m.w32(eax.wrapping_add(0xE0), (edx));
                if fl_a == fl_b { pc = 0x54912B; continue; }
                pc = 0x549123;
                continue;
            }
            0x549123 => {
                fl_a = ecx; fl_b = 0x8B;
                if fl_a != fl_b { pc = 0x549152; continue; }
                pc = 0x54912B;
                continue;
            }
            0x54912B => {
                ecx = self.m.r32(eax.wrapping_add(0xD8));
                fl_a = ecx; fl_b = 0x69;
                self.m.w32(eax.wrapping_add(0x293C), (edx));
                self.m.w32(eax.wrapping_add(0x2928), (0xA));
                if fl_a != fl_b { pc = 0x54914C; continue; }
                pc = 0x549146;
                continue;
            }
            0x549146 => {
                self.m.w32(eax.wrapping_add(0x2924), (edx));
                pc = 0x54914C;
                continue;
            }
            0x54914C => {
                self.m.w32(eax.wrapping_add(0xD4), (ecx));
                pc = 0x549152;
                continue;
            }
            0x549152 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x549160 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_549160(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x549160, 0);
        let mut pc = 0x549160u32;
        loop {
            match pc {
            0x549160 => {
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                ecx = self.m.r32(eax.wrapping_add(0x24E4));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                ebp = 0;
                fl_a = 0; fl_b = 0;
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                if (fl_a as i32) <= 0 { pc = 0x5491E2; continue; }
                pc = 0x54917B;
                continue;
            }
            0x54917B => {
                ecx = self.m.r32(eax.wrapping_add(0x2C));
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                edi = eax.wrapping_add(0x20E4);
                pc = 0x549190;
                continue;
            }
            0x549190 => {
                eax = (((self.m.r16(edi.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                ecx = (((self.m.r16(edi) as u32) as u16 as i16 as i32) as u32);
                { let v = 0x1800; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x1C));
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5491B2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f340(&mut r) { self.gen_bt.push(0x5491B2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549160, 0x5491B2);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5491EE; continue; }
                pc = 0x5491B6;
                continue;
            }
            0x5491B6 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                fl_a = eax; fl_b = 0x1C0000;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5491D6; continue; }
                pc = 0x5491C1;
                continue;
            }
            0x5491C1 => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x5491C9; continue; }
                pc = 0x5491C5;
                continue;
            }
            0x5491C5 => {
                fl_a = eax; fl_b = ebp;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5491D6; continue; }
                pc = 0x5491C9;
                continue;
            }
            0x5491C9 => {
                edx = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(edx, (esi));
                ebx = 1;
                ebp = eax;
                pc = 0x5491D6;
                continue;
            }
            0x5491D6 => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 8;
                edi = edi.wrapping_add(8);
                fl_a = edi; fl_b = addo;
                fl_a = esi; fl_b = self.m.r32(esp.wrapping_add(0x18));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x549190; continue; }
                pc = 0x5491E2;
                continue;
            }
            0x5491E2 => {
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
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5491EE => {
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

    /// WA 0x549200 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_549200(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x549200, 0);
        let mut pc = 0x549200u32;
        loop {
            match pc {
            0x549200 => {
                fl_a = esp; fl_b = 0x74;
                esp = esp.wrapping_sub(0x74);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x88));
                eax = self.m.r32(edi.wrapping_add(0x3480));
                self.m.w32(eax, (0));
                eax = self.m.r32(esp.wrapping_add(0x90));
                fl_a = self.m.r32(eax); fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (4));
                self.m.w32(esp.wrapping_add(0x18), (0));
                if fl_a == fl_b { pc = 0x549372; continue; }
                pc = 0x54923A;
                continue;
            }
            0x54923A => {
                pc = 0x549240;
                continue;
            }
            0x549240 => {
                ebx = self.m.r32(eax);
                eax = self.m.r32(edi.wrapping_add(0xC8));
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                eax = eax.wrapping_mul(0x51C);
                esi = self.m.r32(edi.wrapping_add(0x3480));
                edx = eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4628);
                eax = self.m.r32(edx.wrapping_add(4));
                eax = eax.wrapping_mul(0x8E);
                ebp = eax.wrapping_add(ebx.wrapping_mul(1));
                fl_a = self.m.r32(ecx.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(0x65F8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x549296; continue; }
                pc = 0x549274;
                continue;
            }
            0x549274 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x7234)); fl_b = 0;
                if fl_a == fl_b { pc = 0x54934F; continue; }
                pc = 0x549281;
                continue;
            }
            0x549281 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x7250)); fl_b = 0x1E4;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x549296; continue; }
                pc = 0x54928D;
                continue;
            }
            0x54928D => {
                fl_a = ebx; fl_b = 0x28;
                if fl_a != fl_b { pc = 0x54934F; continue; }
                pc = 0x549296;
                continue;
            }
            0x549296 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x7250)); fl_b = 0xFFFFFFFE;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5492E2; continue; }
                pc = 0x54929F;
                continue;
            }
            0x54929F => {
                fl_a = ebx; fl_b = 0x3B;
                if fl_a != fl_b { pc = 0x5492E2; continue; }
                pc = 0x5492A4;
                continue;
            }
            0x5492A4 => {
                edi = self.m.r32(edx.wrapping_sub(4));
                fl_a = edi; fl_b = 1;
                self.m.w32(esp.wrapping_add(0x14), (0));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x549348; continue; }
                pc = 0x5492B8;
                continue;
            }
            0x5492B8 => {
                eax = edx.wrapping_sub(0x4A0);
                pc = 0x5492C0;
                continue;
            }
            0x5492C0 => {
                fl_a = self.m.r32(eax); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5492CA; continue; }
                pc = 0x5492C5;
                continue;
            }
            0x5492C5 => {
                let addo = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x14)).wrapping_add(1)); self.m.w32(esp.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = addo;
                pc = 0x5492CA;
                continue;
            }
            0x5492CA => {
                let addo = 0x9C;
                eax = eax.wrapping_add(0x9C);
                fl_a = eax; fl_b = addo;
                fl_a = edi; fl_b = 1;
                edi = edi.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x5492C0; continue; }
                pc = 0x5492D4;
                continue;
            }
            0x5492D4 => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 1;
                edi = self.m.r32(esp.wrapping_add(0x88));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54934F; continue; }
                pc = 0x5492E2;
                continue;
            }
            0x5492E2 => {
                eax = self.m.r32(ecx.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(0x64DC));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54934F; continue; }
                pc = 0x5492ED;
                continue;
            }
            0x5492ED => {
                if (fl_a as i32) < 0 { pc = 0x5492F4; continue; }
                pc = 0x5492EF;
                continue;
            }
            0x5492EF => {
                fl_a = eax; fl_b = 0x14;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5492F9; continue; }
                pc = 0x5492F4;
                continue;
            }
            0x5492F4 => {
                eax = 0x14;
                pc = 0x5492F9;
                continue;
            }
            0x5492F9 => {
                ecx = self.m.r32(ecx.wrapping_add(0x510));
                ebp = ebx;
                ebp = ebp.wrapping_mul(0x1D0);
                edx = eax.wrapping_add(1);
                edx = edx.wrapping_mul(self.m.r32(ecx.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(0x1C8)));
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x54934F; continue; }
                pc = 0x549316;
                continue;
            }
            0x549316 => {
                ebp = self.m.r32(esi);
                fl_a = ebp; fl_b = self.m.r32(esi.wrapping_add(4));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54934F; continue; }
                pc = 0x54931D;
                continue;
            }
            0x54931D => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebp & ebp; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x549334; continue; }
                pc = 0x549323;
                continue;
            }
            0x549323 => {
                ecx = self.m.r32(esi.wrapping_add(8));
                pc = 0x549326;
                continue;
            }
            0x549326 => {
                fl_a = self.m.r32(ecx); fl_b = ebx;
                if fl_a == fl_b { pc = 0x54934F; continue; }
                pc = 0x54932A;
                continue;
            }
            0x54932A => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 8;
                ecx = ecx.wrapping_add(8);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = ebp;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x549326; continue; }
                pc = 0x549334;
                continue;
            }
            0x549334 => {
                eax = self.m.r32(esi.wrapping_add(8));
                self.m.w32(eax.wrapping_add(ebp.wrapping_mul(8)), (ebx));
                ecx = self.m.r32(esi);
                eax = self.m.r32(esi.wrapping_add(8));
                self.m.w32(eax.wrapping_add(ecx.wrapping_mul(8)).wrapping_add(4), (edx));
                let addo = 1;
                { let v = (self.m.r32(esi).wrapping_add(1)); self.m.w32(esi, v); }
                fl_a = self.m.r32(esi); fl_b = addo;
                pc = 0x54934F;
                continue;
            }
            0x549348 => {
                edi = self.m.r32(esp.wrapping_add(0x88));
                pc = 0x54934F;
                continue;
            }
            0x54934F => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                ecx = self.m.r32(esp.wrapping_add(0x90));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(4))); fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (eax));
                eax = ecx.wrapping_add(eax.wrapping_mul(4));
                if fl_a != fl_b { pc = 0x549240; continue; }
                pc = 0x54936E;
                continue;
            }
            0x54936E => {
                pc = 0x549372;
                continue;
            }
            0x549370 => {
                edi = ebp;
                pc = 0x549372;
                continue;
            }
            0x549372 => {
                eax = self.m.r32(edi.wrapping_add(0x2948));
                esi = self.m.r32(edi.wrapping_add(0x3480));
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                edx = esp.wrapping_add(0x90);
                self.m.w32(edi.wrapping_add(0x2948), (eax));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (eax >> (8 - 1)) & 1;
                eax = (eax >> (8 & 31));
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5493A1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5419c0(&mut r) { self.gen_bt.push(0x5493A1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549200, 0x5493A1);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x549459; continue; }
                pc = 0x5493A9;
                continue;
            }
            0x5493A9 => {
                edi = self.m.r32(esi);
                eax = self.m.r32(esp.wrapping_add(0x90));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5493F9; continue; }
                pc = 0x5493B8;
                continue;
            }
            0x5493B8 => {
                edx = self.m.r32(esi.wrapping_add(8));
                pc = 0x5493C0;
                continue;
            }
            0x5493C0 => {
                fl_a = self.m.r32(edx); fl_b = eax;
                if fl_a == fl_b { pc = 0x5493D0; continue; }
                pc = 0x5493C4;
                continue;
            }
            0x5493C4 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 8;
                edx = edx.wrapping_add(8);
                fl_a = edx; fl_b = addo;
                fl_a = ecx; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5493C0; continue; }
                pc = 0x5493CE;
                continue;
            }
            0x5493CE => {
                pc = 0x5493F9;
                continue;
            }
            0x5493D0 => {
                let addo = 0xFFFFFFFF;
                edi = edi.wrapping_add(0xFFFFFFFF);
                fl_a = edi; fl_b = addo;
                fl_a = ecx; fl_b = edi;
                self.m.w32(esi, (edi));
                edx = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5493F9; continue; }
                pc = 0x5493DB;
                continue;
            }
            0x5493DB => {
                pc = 0x5493E0;
                continue;
            }
            0x5493E0 => {
                ecx = self.m.r32(esi.wrapping_add(8));
                edi = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(8)).wrapping_add(8));
                ecx = ecx.wrapping_add(edx.wrapping_mul(8));
                self.m.w32(ecx, (edi));
                edi = self.m.r32(ecx.wrapping_add(0xC));
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                self.m.w32(ecx.wrapping_add(4), (edi));
                fl_a = edx; fl_b = self.m.r32(esi);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5493E0; continue; }
                pc = 0x5493F9;
                continue;
            }
            0x5493F9 => {
                ebp = self.m.r32(esp.wrapping_add(0x88));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esp.wrapping_add(0x24);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54940A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_549750(&mut r) { self.gen_bt.push(0x54940A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549200, 0x54940A);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x549423; continue; }
                pc = 0x54940E;
                continue;
            }
            0x54940E => {
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x1C)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x1C), v); }
                if fl_a != fl_b { pc = 0x549370; continue; }
                pc = 0x549419;
                continue;
            }
            0x549419 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x74;
                esp = esp.wrapping_add(0x74);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x549423 => {
                ebx = self.m.r32(esp.wrapping_add(0x8C));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x24);
                edi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x549436);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54a8f0(&mut r) { self.gen_bt.push(0x549436); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549200, 0x549436);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x549459; continue; }
                pc = 0x54943A;
                continue;
            }
            0x54943A => {
                edx = self.m.r32(esp.wrapping_add(0x94));
                ecx = 0x18;
                esi = esp.wrapping_add(0x20);
                edi = ebx;
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                self.m.w32(ebx.wrapping_add(0x14), (edx));
                eax = self.m.r32(ebp.wrapping_add(0x2D60));
                self.m.w32(ebx, (eax));
                pc = 0x549459;
                continue;
            }
            0x549459 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x74;
                esp = esp.wrapping_add(0x74);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x549470 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_549470(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x549470, 0);
        let mut pc = 0x549470u32;
        loop {
            match pc {
            0x549470 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = self.m.r32(edi.wrapping_add(0x29B8)); fl_b = 0;
                eax = self.m.r32(edi.wrapping_add(0x3474));
                ecx = self.m.r32(eax.wrapping_add(0x84));
                edx = self.m.r32(eax.wrapping_add(0x88));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0xC));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(edi.wrapping_add(0x2948));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0xC), (ecx));
                self.m.w32(esp.wrapping_add(0x14), (edx));
                if fl_a == fl_b { pc = 0x549641; continue; }
                pc = 0x5494A5;
                continue;
            }
            0x5494A5 => {
                fl_a = self.m.r32(edi.wrapping_add(0x29C0)); fl_b = 0;
                esi = edi;
                if fl_a == fl_b { pc = 0x5494DB; continue; }
                pc = 0x5494B0;
                continue;
            }
            0x5494B0 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5494B5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54b7f0(&mut r) { self.gen_bt.push(0x5494B5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549470, 0x5494B5);
                eax = self.m.r32(edi.wrapping_add(0x29BC));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5494C3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_549750(&mut r) { self.gen_bt.push(0x5494C3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549470, 0x5494C3);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x549624; continue; }
                pc = 0x5494CB;
                continue;
            }
            0x5494CB => {
                self.m.w32(ebx.wrapping_add(0x14), (ebp));
                eax = self.m.r32(edi.wrapping_add(0x2D60));
                self.m.w32(ebx, (eax));
                pc = 0x549624;
                continue;
            }
            0x5494DB => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5494E0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54b7f0(&mut r) { self.gen_bt.push(0x5494E0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549470, 0x5494E0);
                eax = self.m.r32(edi.wrapping_add(0x3110));
                fl_a = eax & eax; fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x5494FA; continue; }
                pc = 0x5494EB;
                continue;
            }
            0x5494EB => {
                self.m.w32(0x8ACE38, (eax));
                { let v = 0x8ACE38; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x54961D;
                continue;
            }
            0x5494FA => {
                eax = self.m.r32(edi.wrapping_add(0x2948));
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                fl_a = eax & 0x10000; fl_b = 0;
                self.m.w32(edi.wrapping_add(0x2948), (eax));
                if fl_a == 0 { pc = 0x54952C; continue; }
                pc = 0x549518;
                continue;
            }
            0x549518 => {
                { let v = 0x6A6FC8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x549524);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_549200(&mut r) { self.gen_bt.push(0x549524); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549470, 0x549524);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6A6FC0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x54953E;
                continue;
            }
            0x54952C => {
                { let v = 0x6A6FC0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x549538);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_549200(&mut r) { self.gen_bt.push(0x549538); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549470, 0x549538);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6A6FC8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x54953E;
                continue;
            }
            0x54953E => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x549545);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_549200(&mut r) { self.gen_bt.push(0x549545); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549470, 0x549545);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6A6FD8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x549552);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_549200(&mut r) { self.gen_bt.push(0x549552); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549470, 0x549552);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6A6FB8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54955F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_549200(&mut r) { self.gen_bt.push(0x54955F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549470, 0x54955F);
                eax = self.m.r32(esp.wrapping_add(0x14));
                ecx = esp.wrapping_add(0xC);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x549577);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54a0c0(&mut r) { self.gen_bt.push(0x549577); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549470, 0x549577);
                fl_a = self.m.r32(ebx.wrapping_add(0x18)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5495A4; continue; }
                pc = 0x54957D;
                continue;
            }
            0x54957D => {
                fl_a = self.m.r32(ebx.wrapping_add(0x10)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5495A4; continue; }
                pc = 0x549583;
                continue;
            }
            0x549583 => {
                fl_a = self.m.r32(ebx.wrapping_add(0xC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5495A4; continue; }
                pc = 0x549589;
                continue;
            }
            0x549589 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(esp.wrapping_add(0xC));
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5495A4; continue; }
                pc = 0x54959A;
                continue;
            }
            0x54959A => {
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5495A2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f320(&mut r) { self.gen_bt.push(0x5495A2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549470, 0x5495A2);
                pc = 0x5495B1;
                continue;
            }
            0x5495A4 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6A6FD0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5495B1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_549200(&mut r) { self.gen_bt.push(0x5495B1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549470, 0x5495B1);
                pc = 0x5495B1;
                continue;
            }
            0x5495B1 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x18)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5495E4; continue; }
                pc = 0x5495B7;
                continue;
            }
            0x5495B7 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x10)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5495E4; continue; }
                pc = 0x5495BD;
                continue;
            }
            0x5495BD => {
                fl_a = self.m.r32(ebx.wrapping_add(0xC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5495E4; continue; }
                pc = 0x5495C3;
                continue;
            }
            0x5495C3 => {
                edx = self.m.r32(edi.wrapping_add(0x2948));
                edx = edx.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                edx = edx.wrapping_add(0x3C6EF35F);
                fl_a = edx; fl_b = addo;
                fl_a = self.m.r32(edi.wrapping_add(0x2D4C)); fl_b = 0;
                self.m.w32(edi.wrapping_add(0x2948), (edx));
                if fl_a == fl_b { pc = 0x5495F1; continue; }
                pc = 0x5495E4;
                continue;
            }
            0x5495E4 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6A6FE4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5495F1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_549200(&mut r) { self.gen_bt.push(0x5495F1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549470, 0x5495F1);
                pc = 0x5495F1;
                continue;
            }
            0x5495F1 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x18)); fl_b = 0;
                if fl_a == fl_b { pc = 0x549617; continue; }
                pc = 0x5495F7;
                continue;
            }
            0x5495F7 => {
                fl_a = self.m.r32(ebx.wrapping_add(0xC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x549605; continue; }
                pc = 0x5495FD;
                continue;
            }
            0x5495FD => {
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x549605);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f320(&mut r) { self.gen_bt.push(0x549605); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549470, 0x549605);
                pc = 0x549605;
                continue;
            }
            0x549605 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x18)); fl_b = 0;
                if fl_a == fl_b { pc = 0x549617; continue; }
                pc = 0x54960B;
                continue;
            }
            0x54960B => {
                fl_a = self.m.r32(ebx.wrapping_add(0x10)); fl_b = 0;
                if fl_a != fl_b { pc = 0x549617; continue; }
                pc = 0x549611;
                continue;
            }
            0x549611 => {
                fl_a = self.m.r32(ebx.wrapping_add(0xC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x549624; continue; }
                pc = 0x549617;
                continue;
            }
            0x549617 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6A7018; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x54961D;
                continue;
            }
            0x54961D => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x549624);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_549200(&mut r) { self.gen_bt.push(0x549624); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549470, 0x549624);
                pc = 0x549624;
                continue;
            }
            0x549624 => {
                eax = self.m.r32(edi.wrapping_add(0x347C));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x549641; continue; }
                pc = 0x54962E;
                continue;
            }
            0x54962E => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x549634);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x549634); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549470, 0x549634);
                self.m.w32(edi.wrapping_add(0x347C), (0));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x549641;
                continue;
            }
            0x549641 => {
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

    /// WA 0x549650 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_549650(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x549650, 0);
        let mut pc = 0x549650u32;
        loop {
            match pc {
            0x549650 => {
                eax = self.m.r32(esi.wrapping_add(0x3474));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(eax.wrapping_add(0x34));
                ecx = edi;
                ecx = ecx & 0xFFFFE7FF;
                fl_a = ecx; fl_b = 0;
                self.m.w32(eax.wrapping_add(0x34), (ecx));
                edx = (self.m.r8(esi.wrapping_add(0x3116)) as u32);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x10));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi.wrapping_add(0x20E4);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(0x28E8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0));
                eax = self.m.r32(esp.wrapping_add(0x18));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0x2C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x28EC), (0));
                eax = self.m.r32(edx.wrapping_add(0x52C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x3474));
                ecx = esi.wrapping_add(0xE4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5496B1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5675a0(&mut r) { self.gen_bt.push(0x5496B1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549650, 0x5496B1);
                ecx = self.m.r32(esi.wrapping_add(0x3474));
                self.m.w32(esi.wrapping_add(0x24E4), (eax));
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ecx.wrapping_add(0x34), (edi));
                fl_a = self.m.r32(esi.wrapping_add(0x24E4)); fl_b = eax;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | ((((fl_a as i32) > (fl_b as i32)) as u32) & 0xFF);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5496d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5496d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5496D0, 0);
        let mut pc = 0x5496D0u32;
        loop {
            match pc {
            0x5496D0 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                eax = self.m.r32(esi.wrapping_add(0x3474));
                ecx = self.m.r32(esi.wrapping_add(0x28E8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(eax.wrapping_add(0x34));
                edx = edi;
                edx = edx & 0xFFFFE7FF;
                fl_a = edx; fl_b = 0;
                self.m.w32(eax.wrapping_add(0x34), (edx));
                eax = (self.m.r8(esi.wrapping_add(0x3116)) as u32);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x18));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                ecx = esi.wrapping_add(0x24E8);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x14);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x20));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x2C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax.wrapping_add(0x52C));
                eax = self.m.r32(esi.wrapping_add(0x3474));
                ecx = esi.wrapping_add(0xE4);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54972C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5675a0(&mut r) { self.gen_bt.push(0x54972C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5496D0, 0x54972C);
                self.m.w32(esi.wrapping_add(0x28EC), (eax));
                eax = self.m.r32(esi.wrapping_add(0x3474));
                self.m.w32(eax.wrapping_add(0x34), (edi));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x28EC)); fl_b = eax;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | ((((fl_a as i32) > (fl_b as i32)) as u32) & 0xFF);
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

    /// WA 0x549750 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_549750(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x549750, 0);
        let mut pc = 0x549750u32;
        loop {
            match pc {
            0x549750 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                ecx = eax.wrapping_sub(1);
                fl_a = ecx; fl_b = 0x35;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a > fl_b { pc = 0x549804; continue; }
                pc = 0x549762;
                continue;
            }
            0x549762 => {
                ecx = (self.m.r8(ecx.wrapping_add(0x54982C)) as u32);
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x549814));
                continue;
            }
            0x549770 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x549779);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54c950(&mut r) { self.gen_bt.push(0x549779); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549750, 0x549779);
                pc = 0x5497A1;
                continue;
            }
            0x54977B => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x549783);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54d150(&mut r) { self.gen_bt.push(0x549783); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549750, 0x549783);
                pc = 0x5497A1;
                continue;
            }
            0x549785 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54978C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54d870(&mut r) { self.gen_bt.push(0x54978C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549750, 0x54978C);
                pc = 0x5497A1;
                continue;
            }
            0x54978E => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x549796);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54e360(&mut r) { self.gen_bt.push(0x549796); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549750, 0x549796);
                pc = 0x5497A1;
                continue;
            }
            0x549798 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5497A1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54eb20(&mut r) { self.gen_bt.push(0x5497A1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549750, 0x5497A1);
                pc = 0x5497A1;
                continue;
            }
            0x5497A1 => {
                edi = eax;
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x54980B; continue; }
                pc = 0x5497A7;
                continue;
            }
            0x5497A7 => {
                ecx = self.m.r32(ebx.wrapping_add(0xD0));
                eax = 0x55555556;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                ecx = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x78);
                eax = ecx;
                fl_a = eax; fl_b = self.m.r32(ebx.wrapping_add(0xCC));
                eax = eax.wrapping_sub(self.m.r32(ebx.wrapping_add(0xCC)));
                eax = eax.wrapping_mul(self.m.r32(esi.wrapping_add(0x10)));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5497CA)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                ecx = eax;
                fl_a = ecx & ecx; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x10), (ecx));
                if fl_a == 0 { pc = 0x54980B; continue; }
                pc = 0x5497D5;
                continue;
            }
            0x5497D5 => {
                eax = 8;
                fl_a = eax; fl_b = self.m.r32(ebx.wrapping_add(0x3468));
                eax = eax.wrapping_sub(self.m.r32(ebx.wrapping_add(0x3468)));
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                ebx = eax;
                eax = self.m.r32(esi.wrapping_add(0xC));
                fl_c = (((ebx as i32) >> (3 - 1)) as u32) & 1;
                ebx = (((ebx as i32) >> (3 & 31)) as u32);
                fl_a = ebx; fl_b = 0;
                let addo = 2;
                ebx = ebx.wrapping_add(2);
                fl_a = ebx; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ebx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5497F7)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = ecx; fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x54980B; continue; }
                pc = 0x5497FD;
                continue;
            }
            0x5497FD => {
                self.m.w32(esi.wrapping_add(0x18), (0));
                pc = 0x549804;
                continue;
            }
            0x549804 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x54980B => {
                eax = edi;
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

    /// WA 0x549870 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_549870(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x549870, 0);
        let mut pc = 0x549870u32;
        loop {
            match pc {
            0x549870 => {
                fl_a = esp; fl_b = 0x14;
                esp = esp.wrapping_sub(0x14);
                eax = self.m.r32(esp.wrapping_add(0x18));
                eax = self.m.r32(eax.wrapping_add(0x3474));
                edx = self.m.r32(eax.wrapping_add(0x88));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(eax.wrapping_add(0x84));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x28));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0;
                fl_a = 0; fl_b = 0;
                ecx = ecx | 0xFFFFFFFF;
                fl_a = ecx; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x28)); fl_b = esi;
                self.m.w32(esp.wrapping_add(0x2C), (esi));
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                self.m.w32(esp.wrapping_add(0xC), (esi));
                self.m.w32(esp.wrapping_add(0x1C), (ebx));
                self.m.w32(esp.wrapping_add(0x18), (edx));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x549971; continue; }
                pc = 0x5498B3;
                continue;
            }
            0x5498B3 => {
                eax = self.m.r32(esp.wrapping_add(0x34));
                eax = eax & 1;
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                pc = 0x5498C4;
                continue;
            }
            0x5498C0 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x5498C4;
                continue;
            }
            0x5498C4 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5498EA; continue; }
                pc = 0x5498C8;
                continue;
            }
            0x5498C8 => {
                fl_a = ebx; fl_b = ebp;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5498DD; continue; }
                pc = 0x5498CC;
                continue;
            }
            0x5498CC => {
                eax = (((self.m.r16(edi.wrapping_add(esi.wrapping_mul(8))) as u32) as u16 as i16 as i32) as u32);
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = ebp;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x549957; continue; }
                pc = 0x5498DB;
                continue;
            }
            0x5498DB => {
                fl_a = ebx; fl_b = ebp;
                pc = 0x5498DD;
                continue;
            }
            0x5498DD => {
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5498EA; continue; }
                pc = 0x5498DF;
                continue;
            }
            0x5498DF => {
                ecx = (((self.m.r16(edi.wrapping_add(esi.wrapping_mul(8))) as u32) as u16 as i16 as i32) as u32);
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = ebp;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x549957; continue; }
                pc = 0x5498EA;
                continue;
            }
            0x5498EA => {
                edx = (((self.m.r16(edi.wrapping_add(esi.wrapping_mul(8)).wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                eax = (((self.m.r16(edi.wrapping_add(esi.wrapping_mul(8))) as u32) as u16 as i16 as i32) as u32);
                ecx = self.m.r32(esp.wrapping_add(0x18));
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x28));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54990A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_549980(&mut r) { self.gen_bt.push(0x54990A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549870, 0x54990A);
                fl_a = (((self.m.r8(esp.wrapping_add(0x34)) as u32) & 2) & 0xFF); fl_b = 0;
                ecx = eax;
                if fl_a == 0 { pc = 0x54993D; continue; }
                pc = 0x549913;
                continue;
            }
            0x549913 => {
                eax = (((self.m.r16(edi.wrapping_add(esi.wrapping_mul(8))) as u32) as u16 as i16 as i32) as u32);
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebx = eax;
                eax = (((self.m.r16(edi.wrapping_add(esi.wrapping_mul(8)).wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x30));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x30)));
                ebx = ebx ^ edx;
                fl_a = ebx; fl_b = 0;
                fl_a = ebx; fl_b = edx;
                ebx = ebx.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = eax;
                ebx = ebx.wrapping_add(eax);
                fl_a = ebx; fl_b = addo;
                ecx = ecx.wrapping_add(ebx.wrapping_mul(2));
                ebx = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x54993D;
                continue;
            }
            0x54993D => {
                fl_a = self.m.r32(esp.wrapping_add(0x2C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x54994A; continue; }
                pc = 0x549944;
                continue;
            }
            0x549944 => {
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0xC));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x549957; continue; }
                pc = 0x54994A;
                continue;
            }
            0x54994A => {
                let addo = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x2C)).wrapping_add(1)); self.m.w32(esp.wrapping_add(0x2C), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x2C)); fl_b = addo;
                self.m.w32(esp.wrapping_add(0xC), (ecx));
                self.m.w32(esp.wrapping_add(0x10), (esi));
                pc = 0x549957;
                continue;
            }
            0x549957 => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = self.m.r32(esp.wrapping_add(0x28));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5498C0; continue; }
                pc = 0x549964;
                continue;
            }
            0x549964 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x549971 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ecx;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x549980 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_549980(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x549980, 0);
        let mut pc = 0x549980u32;
        loop {
            match pc {
            0x549980 => {
                fl_a = esp; fl_b = 0x398;
                esp = esp.wrapping_sub(0x398);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x3A4));
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x528));
                ecx = self.m.r32(eax.wrapping_add(0x20));
                let addo = 0x18;
                eax = eax.wrapping_add(0x18);
                fl_a = eax; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0xC), (0));
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5499B0;
                continue;
            }
            0x5499B0 => {
                fl_a = ebx; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x549A13; continue; }
                pc = 0x5499B4;
                continue;
            }
            0x5499B4 => {
                edx = self.m.r32(eax.wrapping_add(0xC));
                esi = self.m.r32(edx.wrapping_add(ebx.wrapping_mul(4)));
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5499B0; continue; }
                pc = 0x5499C1;
                continue;
            }
            0x5499C1 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5499C2;
                continue;
            }
            0x5499C2 => {
                fl_a = esi; fl_b = self.m.r32(ebp.wrapping_add(0x3474));
                if fl_a == fl_b { pc = 0x549B73; continue; }
                pc = 0x5499CE;
                continue;
            }
            0x5499CE => {
                eax = self.m.r32(esp.wrapping_add(0x3B4));
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x84));
                eax = eax.wrapping_sub(self.m.r32(esi.wrapping_add(0x84)));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edi = eax;
                eax = self.m.r32(esp.wrapping_add(0x3B8));
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x88));
                eax = eax.wrapping_sub(self.m.r32(esi.wrapping_add(0x88)));
                edi = edi ^ edx;
                fl_a = edi; fl_b = 0;
                fl_a = edi; fl_b = edx;
                edi = edi.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x30));
                let addo = 0xFFFFFFFE;
                eax = eax.wrapping_add(0xFFFFFFFE);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0xF;
                if fl_a > fl_b { pc = 0x549B73; continue; }
                pc = 0x549A05;
                continue;
            }
            0x549A05 => {
                eax = (self.m.r8(eax.wrapping_add(0x549C24)) as u32);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x549C10));
                continue;
            }
            0x549A13 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5499C1; continue; }
                pc = 0x549A17;
                continue;
            }
            0x549A17 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x398;
                esp = esp.wrapping_add(0x398);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x549A25 => {
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(0xC));
                eax = esp.wrapping_add(0x14);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x549A3D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x549A3D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549980, 0x549A3D);
                eax = 0x1000000;
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                if (fl_a.wrapping_sub(fl_b) as i32) >= 0 { pc = 0x549A4A; continue; }
                pc = 0x549A46;
                continue;
            }
            0x549A46 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x549A56;
                continue;
            }
            0x549A4A => {
                fl_a = eax; fl_b = 0x1000000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x549A56; continue; }
                pc = 0x549A51;
                continue;
            }
            0x549A51 => {
                eax = 0x1000000;
                pc = 0x549A56;
                continue;
            }
            0x549A56 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                esi = self.m.r32(esp.wrapping_add(0x18));
                edx = ecx;
                esi = esi.wrapping_mul(0x9C);
                edx = edx.wrapping_mul(0x51C);
                let addo = esi;
                edx = edx.wrapping_add(esi);
                fl_a = edx; fl_b = addo;
                esi = self.m.r32(ebp.wrapping_add(0x2C));
                fl_a = self.m.r32(edx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x40EC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x549A8D; continue; }
                pc = 0x549A7B;
                continue;
            }
            0x549A7B => {
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = eax;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_sub(eax)); self.m.w32(esp.wrapping_add(0x10), v); }
                pc = 0x549B73;
                continue;
            }
            0x549A8D => {
                fl_a = ecx; fl_b = self.m.r32(ebp.wrapping_add(0xC8));
                if fl_a != fl_b { pc = 0x549A97; continue; }
                pc = 0x549A95;
                continue;
            }
            0x549A95 => {
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                pc = 0x549A97;
                continue;
            }
            0x549A97 => {
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = eax;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_sub(eax)); self.m.w32(esp.wrapping_add(0x10), v); }
                pc = 0x549B73;
                continue;
            }
            0x549AA3 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x549AB5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x549AB5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549980, 0x549AB5);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x549B73; continue; }
                pc = 0x549ABD;
                continue;
            }
            0x549ABD => {
                eax = 0x1000000;
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                if (fl_a.wrapping_sub(fl_b) as i32) >= 0 { pc = 0x549ACA; continue; }
                pc = 0x549AC6;
                continue;
            }
            0x549AC6 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x549AD8;
                continue;
            }
            0x549ACA => {
                fl_a = eax; fl_b = 0x1000000;
                edi = 0x1000000;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x549AD8; continue; }
                pc = 0x549AD6;
                continue;
            }
            0x549AD6 => {
                edi = eax;
                pc = 0x549AD8;
                continue;
            }
            0x549AD8 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x549AEA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x549AEA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549980, 0x549AEA);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x549AF3; continue; }
                pc = 0x549AEE;
                continue;
            }
            0x549AEE => {
                edi = edi.wrapping_add(edi.wrapping_mul(4));
                let addo = edi;
                edi = edi.wrapping_add(edi);
                fl_a = edi; fl_b = addo;
                pc = 0x549AF3;
                continue;
            }
            0x549AF3 => {
                fl_c = (((edi as i32) >> (16 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (0x10 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                eax = edi.wrapping_mul(4);
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                let addo = eax;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_add(eax)); self.m.w32(esp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = addo;
                pc = 0x549B73;
                continue;
            }
            0x549B07 => {
                eax = 0x1000000;
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                if (fl_a.wrapping_sub(fl_b) as i32) >= 0 { pc = 0x549B24; continue; }
                pc = 0x549B10;
                continue;
            }
            0x549B10 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                edx = ecx.wrapping_add(eax.wrapping_mul(4));
                self.m.w32(esp.wrapping_add(0x10), (edx));
                pc = 0x549B73;
                continue;
            }
            0x549B24 => {
                fl_a = eax; fl_b = 0x1000000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x549B30; continue; }
                pc = 0x549B2B;
                continue;
            }
            0x549B2B => {
                eax = 0x1000000;
                pc = 0x549B30;
                continue;
            }
            0x549B30 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                edx = ecx.wrapping_add(eax.wrapping_mul(4));
                self.m.w32(esp.wrapping_add(0x10), (edx));
                pc = 0x549B73;
                continue;
            }
            0x549B42 => {
                eax = 0x1000000;
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                if (fl_a.wrapping_sub(fl_b) as i32) >= 0 { pc = 0x549B4F; continue; }
                pc = 0x549B4B;
                continue;
            }
            0x549B4B => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x549B5B;
                continue;
            }
            0x549B4F => {
                fl_a = eax; fl_b = 0x1000000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x549B5B; continue; }
                pc = 0x549B56;
                continue;
            }
            0x549B56 => {
                eax = 0x1000000;
                pc = 0x549B5B;
                continue;
            }
            0x549B5B => {
                edx = self.m.r32(esp.wrapping_add(0x10));
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                ecx = eax;
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = edx.wrapping_add(ecx.wrapping_mul(2));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                pc = 0x549B73;
                continue;
            }
            0x549B73 => {
                ecx = self.m.r32(ebp.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x528));
                ecx = self.m.r32(eax.wrapping_add(0x20));
                let addo = 0x18;
                eax = eax.wrapping_add(0x18);
                fl_a = eax; fl_b = addo;
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x549B84;
                continue;
            }
            0x549B84 => {
                fl_a = ebx; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x549B9A; continue; }
                pc = 0x549B88;
                continue;
            }
            0x549B88 => {
                edx = self.m.r32(eax.wrapping_add(0xC));
                esi = self.m.r32(edx.wrapping_add(ebx.wrapping_mul(4)));
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x549B84; continue; }
                pc = 0x549B95;
                continue;
            }
            0x549B95 => {
                pc = 0x5499C2;
                continue;
            }
            0x549B9A => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5499C2; continue; }
                pc = 0x549BA2;
                continue;
            }
            0x549BA2 => {
                esi = self.m.r32(esp.wrapping_add(0x3B8));
                edi = self.m.r32(esp.wrapping_add(0x3B4));
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((esi as i32) >> (16 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (0x10 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((edi as i32) >> (16 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (0x10 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x549BC0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_549fd0(&mut r) { self.gen_bt.push(0x549BC0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549980, 0x549BC0);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x549BCC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_549fd0(&mut r) { self.gen_bt.push(0x549BCC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549980, 0x549BCC);
                ecx = eax;
                let addo = ebx;
                ecx = ecx.wrapping_add(ebx);
                fl_a = ecx; fl_b = addo;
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
                ecx = eax;
                eax = self.m.r32(esp.wrapping_add(0x3B0));
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x3B8));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x3B8)));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(eax.wrapping_mul(4));
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                let addo = self.m.r32(esp.wrapping_add(8));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(8)));
                fl_a = eax; fl_b = addo;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x398;
                esp = esp.wrapping_add(0x398);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x549c40 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_549c40(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x549C40, 0);
        let mut pc = 0x549C40u32;
        loop {
            match pc {
            0x549C40 => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x528));
                edx = self.m.r32(eax.wrapping_add(0x20));
                fl_a = esp; fl_b = 0x394;
                esp = esp.wrapping_sub(0x394);
                let addo = 0x18;
                eax = eax.wrapping_add(0x18);
                fl_a = eax; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0;
                fl_a = 0; fl_b = 0;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x549C60;
                continue;
            }
            0x549C60 => {
                fl_a = esi; fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x549C73; continue; }
                pc = 0x549C64;
                continue;
            }
            0x549C64 => {
                ecx = self.m.r32(eax.wrapping_add(0xC));
                ecx = self.m.r32(ecx.wrapping_add(esi.wrapping_mul(4)));
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x549C60; continue; }
                pc = 0x549C71;
                continue;
            }
            0x549C71 => {
                pc = 0x549C80;
                continue;
            }
            0x549C73 => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x549D23; continue; }
                pc = 0x549C7B;
                continue;
            }
            0x549C7B => {
                pc = 0x549C80;
                continue;
            }
            0x549C80 => {
                fl_a = ecx; fl_b = self.m.r32(edi.wrapping_add(0x3474));
                if fl_a == fl_b { pc = 0x549CF4; continue; }
                pc = 0x549C88;
                continue;
            }
            0x549C88 => {
                eax = self.m.r32(ecx.wrapping_add(0x30));
                fl_a = eax; fl_b = 2;
                eax = eax.wrapping_sub(2);
                if fl_a == fl_b { pc = 0x549CBB; continue; }
                pc = 0x549C90;
                continue;
            }
            0x549C90 => {
                fl_a = eax; fl_b = 8;
                eax = eax.wrapping_sub(8);
                if fl_a == fl_b { pc = 0x549C9A; continue; }
                pc = 0x549C95;
                continue;
            }
            0x549C95 => {
                fl_a = eax; fl_b = 5;
                eax = eax.wrapping_sub(5);
                pc = 0x549CF2;
                continue;
            }
            0x549C9A => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x549CAA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x549CAA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549C40, 0x549CAA);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x549CF4; continue; }
                pc = 0x549CAE;
                continue;
            }
            0x549CAE => {
                eax = 1;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x394;
                esp = esp.wrapping_add(0x394);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x549CBB => {
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0xC));
                eax = esp.wrapping_add(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x549CD1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x549CD1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549C40, 0x549CD1);
                eax = self.m.r32(esp.wrapping_add(4));
                ecx = self.m.r32(esp.wrapping_add(8));
                eax = eax.wrapping_mul(0x51C);
                edx = self.m.r32(edi.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x9C);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x40EC)); fl_b = 0;
                pc = 0x549CF2;
                continue;
            }
            0x549CF2 => {
                if fl_a == fl_b { pc = 0x549CAE; continue; }
                pc = 0x549CF4;
                continue;
            }
            0x549CF4 => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x528));
                edx = self.m.r32(eax.wrapping_add(0x20));
                let addo = 0x18;
                eax = eax.wrapping_add(0x18);
                fl_a = eax; fl_b = addo;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x549D05;
                continue;
            }
            0x549D05 => {
                fl_a = esi; fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x549D1B; continue; }
                pc = 0x549D09;
                continue;
            }
            0x549D09 => {
                ecx = self.m.r32(eax.wrapping_add(0xC));
                ecx = self.m.r32(ecx.wrapping_add(esi.wrapping_mul(4)));
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x549D05; continue; }
                pc = 0x549D16;
                continue;
            }
            0x549D16 => {
                pc = 0x549C80;
                continue;
            }
            0x549D1B => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x549C80; continue; }
                pc = 0x549D23;
                continue;
            }
            0x549D23 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x394;
                esp = esp.wrapping_add(0x394);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x549d30 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_549d30(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x549D30, 0);
        let mut pc = 0x549D30u32;
        loop {
            match pc {
            0x549D30 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0xC));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebp.wrapping_sub(2);
                eax = ebx.wrapping_sub(1);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x28));
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x549D4D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x549D4D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549D30, 0x549D4D);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x549E7F; continue; }
                pc = 0x549D55;
                continue;
            }
            0x549D55 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x28));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x549D60);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x549D60); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549D30, 0x549D60);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x549E7F; continue; }
                pc = 0x549D68;
                continue;
            }
            0x549D68 => {
                edx = self.m.r32(esi);
                eax = ebx.wrapping_add(1);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x10), (eax));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x28));
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x549D7A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x549D7A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549D30, 0x549D7A);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x549E7F; continue; }
                pc = 0x549D82;
                continue;
            }
            0x549D82 => {
                edx = self.m.r32(esi);
                eax = ebx.wrapping_add(2);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x28));
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x549D94);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x549D94); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549D30, 0x549D94);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x549E7F; continue; }
                pc = 0x549D9C;
                continue;
            }
            0x549D9C => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x28));
                edi = ebp.wrapping_sub(1);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0xFFFFFFFE;
                ebx = ebx.wrapping_add(0xFFFFFFFE);
                fl_a = ebx; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x549DAD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x549DAD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549D30, 0x549DAD);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x549E7F; continue; }
                pc = 0x549DB5;
                continue;
            }
            0x549DB5 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x28));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x549DC4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x549DC4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549D30, 0x549DC4);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x549E7F; continue; }
                pc = 0x549DCC;
                continue;
            }
            0x549DCC => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x28));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x549DD7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x549DD7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549D30, 0x549DD7);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x549E7F; continue; }
                pc = 0x549DDF;
                continue;
            }
            0x549DDF => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x28));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x549DEA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x549DEA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549D30, 0x549DEA);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x549E7F; continue; }
                pc = 0x549DF2;
                continue;
            }
            0x549DF2 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x28));
                edi = ebp.wrapping_add(1);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x549E00);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x549E00); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549D30, 0x549E00);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x549E7F; continue; }
                pc = 0x549E04;
                continue;
            }
            0x549E04 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(esp.wrapping_add(0x18));
                edx = self.m.r32(edx.wrapping_add(0x28));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x549E13);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x549E13); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549D30, 0x549E13);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x549E7F; continue; }
                pc = 0x549E17;
                continue;
            }
            0x549E17 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x28));
                edi = ebp.wrapping_add(2);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x549E25);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x549E25); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549D30, 0x549E25);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x549E7F; continue; }
                pc = 0x549E29;
                continue;
            }
            0x549E29 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(esi);
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x28));
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x549E3B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x549E3B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549D30, 0x549E3B);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x549E7F; continue; }
                pc = 0x549E3F;
                continue;
            }
            0x549E3F => {
                edx = self.m.r32(esi);
                eax = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(edx.wrapping_add(0x28));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x549E4E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x549E4E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549D30, 0x549E4E);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x549E7F; continue; }
                pc = 0x549E52;
                continue;
            }
            0x549E52 => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x28));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x549E61);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x549E61); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549D30, 0x549E61);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x549E7F; continue; }
                pc = 0x549E65;
                continue;
            }
            0x549E65 => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x28));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x549E74);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x549E74); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549D30, 0x549E74);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x549E7F; continue; }
                pc = 0x549E78;
                continue;
            }
            0x549E78 => {
                edi = self.m.r32(esp);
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
            0x549E7F => {
                edi = self.m.r32(esp);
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

    /// WA 0x549e90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_549e90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x549E90, 0);
        let mut pc = 0x549E90u32;
        loop {
            match pc {
            0x549E90 => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esp.wrapping_add(0x14));
                ebx = self.m.r32(eax);
                let addo = self.m.r32(esp.wrapping_add(0x1C));
                ebx = ebx.wrapping_add(self.m.r32(esp.wrapping_add(0x1C)));
                fl_a = ebx; fl_b = addo;
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(0x28));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ecx);
                eax = edi.wrapping_sub(2);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = ebx.wrapping_sub(2);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x549EB7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x549EB7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549E90, 0x549EB7);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x549EC6; continue; }
                pc = 0x549EBB;
                continue;
            }
            0x549EBB => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x549EC2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_549d30(&mut r) { self.gen_bt.push(0x549EC2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549E90, 0x549EC2);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x549F21; continue; }
                pc = 0x549EC6;
                continue;
            }
            0x549EC6 => {
                self.m.w32(esp.wrapping_add(0x20), (0));
                pc = 0x549ED0;
                continue;
            }
            0x549ED0 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x28));
                fl_a = edi; fl_b = 1;
                edi = edi.wrapping_sub(1);
                ecx = edi.wrapping_sub(2);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x549EE1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x549EE1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549E90, 0x549EE1);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x549EF0; continue; }
                pc = 0x549EE5;
                continue;
            }
            0x549EE5 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x549EEC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_549d30(&mut r) { self.gen_bt.push(0x549EEC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549E90, 0x549EEC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x549F09; continue; }
                pc = 0x549EF0;
                continue;
            }
            0x549EF0 => {
                eax = self.m.r32(esp.wrapping_add(0x20));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 5;
                self.m.w32(esp.wrapping_add(0x20), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x549ED0; continue; }
                pc = 0x549F00;
                continue;
            }
            0x549F00 => {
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
            0x549F09 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                self.m.w32(eax, (ebx));
                self.m.w32(ecx, (edi));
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
            0x549F21 => {
                self.m.w32(esp.wrapping_add(0x20), (0));
                pc = 0x549F30;
                continue;
            }
            0x549F30 => {
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(0x28));
                eax = edi.wrapping_sub(1);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx.wrapping_sub(2);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x549F41);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x549F41); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549E90, 0x549F41);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x549F09; continue; }
                pc = 0x549F45;
                continue;
            }
            0x549F45 => {
                ebp = edi.wrapping_add(1);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x549F4F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_549d30(&mut r) { self.gen_bt.push(0x549F4F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549E90, 0x549F4F);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x549F09; continue; }
                pc = 0x549F53;
                continue;
            }
            0x549F53 => {
                eax = self.m.r32(esp.wrapping_add(0x20));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 5;
                edi = ebp;
                self.m.w32(esp.wrapping_add(0x20), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x549F30; continue; }
                pc = 0x549F65;
                continue;
            }
            0x549F65 => {
                edx = self.m.r32(esp.wrapping_add(0x1C));
                eax = self.m.r32(esp.wrapping_add(0x14));
                edi = self.m.r32(edx);
                ecx = self.m.r32(eax.wrapping_add(0x2C));
                ebp = ebp | 0xFFFFFFFF;
                fl_a = ebp; fl_b = 0;
                fl_a = edi; fl_b = self.m.r32(ecx.wrapping_add(0x5E0));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x549FB5; continue; }
                pc = 0x549F7D;
                continue;
            }
            0x549F7D => {
                pc = 0x549F80;
                continue;
            }
            0x549F80 => {
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(0x28));
                eax = edi.wrapping_sub(1);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx.wrapping_sub(2);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x549F91);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x549F91); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549E90, 0x549F91);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x549FB5; continue; }
                pc = 0x549F95;
                continue;
            }
            0x549F95 => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x549F9F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_549d30(&mut r) { self.gen_bt.push(0x549F9F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549E90, 0x549F9F);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x549FB5; continue; }
                pc = 0x549FA3;
                continue;
            }
            0x549FA3 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(eax.wrapping_add(0x2C));
                fl_a = ebp; fl_b = 1;
                ebp = ebp.wrapping_sub(1);
                fl_a = edi; fl_b = self.m.r32(ecx.wrapping_add(0x5E0));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x549F80; continue; }
                pc = 0x549FB5;
                continue;
            }
            0x549FB5 => {
                edx = self.m.r32(esp.wrapping_add(0x18));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(edx, (ebx));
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

    /// WA 0x549fd0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_549fd0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x549FD0, 0);
        let mut pc = 0x549FD0u32;
        loop {
            match pc {
            0x549FD0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0xC));
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(eax.wrapping_add(0x20));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = edi; fl_b = self.m.r32(eax.wrapping_add(0x5E0));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54A02C; continue; }
                pc = 0x549FEA;
                continue;
            }
            0x549FEA => {
                pc = 0x549FF0;
                continue;
            }
            0x549FF0 => {
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(0x28));
                eax = edi.wrapping_sub(1);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x1C));
                let addo = 0xFFFFFFFE;
                eax = eax.wrapping_add(0xFFFFFFFE);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54A005);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54A005); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549FD0, 0x54A005);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x54A028; continue; }
                pc = 0x54A009;
                continue;
            }
            0x54A009 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                ebx = edi.wrapping_add(1);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54A017);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_549d30(&mut r) { self.gen_bt.push(0x54A017); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549FD0, 0x54A017);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x54A028; continue; }
                pc = 0x54A01B;
                continue;
            }
            0x54A01B => {
                ecx = self.m.r32(ebp.wrapping_add(0x2C));
                edi = ebx;
                fl_a = edi; fl_b = self.m.r32(ecx.wrapping_add(0x5E0));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x549FF0; continue; }
                pc = 0x54A028;
                continue;
            }
            0x54A028 => {
                self.m.w32(esp.wrapping_add(0x1C), (edi));
                pc = 0x54A02C;
                continue;
            }
            0x54A02C => {
                edx = self.m.r32(ebp.wrapping_add(0x2C));
                fl_a = edi; fl_b = self.m.r32(edx.wrapping_add(0x5E0));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x54A043; continue; }
                pc = 0x54A037;
                continue;
            }
            0x54A037 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0x13333;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x54A043 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x54A045;
                continue;
            }
            0x54A045 => {
                eax = self.m.r32(esp.wrapping_add(0x20));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x20);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x20);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54A05C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_549e90(&mut r) { self.gen_bt.push(0x54A05C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x549FD0, 0x54A05C);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54A093; continue; }
                pc = 0x54A060;
                continue;
            }
            0x54A060 => {
                if (fl_a as i32) >= 0 { pc = 0x54A07C; continue; }
                pc = 0x54A062;
                continue;
            }
            0x54A062 => {
                edx = self.m.r32(ebp.wrapping_add(0x2C));
                ecx = ecx | 0xFFFFFFFF;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = self.m.r32(esp.wrapping_add(0x1C));
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(edx.wrapping_add(0x5E0));
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54A09C; continue; }
                pc = 0x54A07C;
                continue;
            }
            0x54A07C => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = 0x100;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x54A045; continue; }
                pc = 0x54A087;
                continue;
            }
            0x54A087 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0x3333;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x54A093 => {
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
            0x54A09C => {
                eax = 0x100;
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edx = edx & 0xFF;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_c = (((eax as i32) >> (8 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (8 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x3333;
                eax = eax.wrapping_add(0x3333);
                fl_a = eax; fl_b = addo;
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

    /// WA 0x54a0c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54a0c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54A0C0, 0);
        let mut pc = 0x54A0C0u32;
        loop {
            match pc {
            0x54A0C0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                fl_c = (((esi as i32) >> (16 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (0x10 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((edi as i32) >> (16 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (0x10 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54A0DB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_549fd0(&mut r) { self.gen_bt.push(0x54A0DB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54A0C0, 0x54A0DB);
                ecx = self.m.r32(esp.wrapping_add(0x14));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ecx, (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54A0EB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_549fd0(&mut r) { self.gen_bt.push(0x54A0EB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54A0C0, 0x54A0EB);
                edx = self.m.r32(esp.wrapping_add(0x18));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(edx, (eax));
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

    /// WA 0x54a100 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54a100(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54A100, 0);
        let mut pc = 0x54A100u32;
        loop {
            match pc {
            0x54A100 => {
                edx = self.m.r32(esp.wrapping_add(4));
                ecx = ecx.wrapping_mul(0x51C);
                eax = eax.wrapping_mul(0x51C);
                edx = self.m.r32(edx.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x462C));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x462C));
                ebx = (ebx & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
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

    /// WA 0x54a130 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54a130(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54A130, 0);
        let mut pc = 0x54A130u32;
        loop {
            match pc {
            0x54A130 => {
                fl_a = esp; fl_b = 0x3B8;
                esp = esp.wrapping_sub(0x3B8);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x3C0));
                eax = self.m.r32(ebp.wrapping_add(0x3474));
                ecx = self.m.r32(eax.wrapping_add(0x84));
                edx = self.m.r32(eax.wrapping_add(0x88));
                eax = self.m.r32(ebp.wrapping_add(0x30D4));
                eax = eax.wrapping_mul(0x4B);
                let addo = self.m.r32(ebp.wrapping_add(0x30D8));
                eax = eax.wrapping_add(self.m.r32(ebp.wrapping_add(0x30D8)));
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                ecx = self.m.r32(ebp.wrapping_add(0x2C));
                self.m.w32(esp.wrapping_add(0x10), (edx));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                ecx = self.m.r32(esp.wrapping_add(0x3D8));
                eax = eax.wrapping_add(eax.wrapping_mul(4));
                eax = (self.m.r16(edx.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x2FC)) as u32);
                edx = self.m.r32(esp.wrapping_add(0x3DC));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x3D4));
                fl_a = edi & edi; fl_b = 0;
                self.m.w32(ecx, (0));
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                self.m.w32(edx, (0));
                if fl_a == 0 { pc = 0x54A455; continue; }
                pc = 0x54A1A6;
                continue;
            }
            0x54A1A6 => {
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x528));
                ecx = self.m.r32(eax.wrapping_add(0x20));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x18;
                eax = eax.wrapping_add(0x18);
                fl_a = eax; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x54A1C0;
                continue;
            }
            0x54A1C0 => {
                fl_a = ebx; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54A1D7; continue; }
                pc = 0x54A1C4;
                continue;
            }
            0x54A1C4 => {
                edx = self.m.r32(eax.wrapping_add(0xC));
                esi = self.m.r32(edx.wrapping_add(ebx.wrapping_mul(4)));
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x54A1C0; continue; }
                pc = 0x54A1D1;
                continue;
            }
            0x54A1D1 => {
                self.m.w32(esp.wrapping_add(0x10), (ebx));
                pc = 0x54A1E3;
                continue;
            }
            0x54A1D7 => {
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (ebx));
                if fl_a == 0 { pc = 0x54A453; continue; }
                pc = 0x54A1E3;
                continue;
            }
            0x54A1E3 => {
                fl_a = self.m.r32(esi.wrapping_add(0x30)); fl_b = 2;
                if fl_a != fl_b { pc = 0x54A3EF; continue; }
                pc = 0x54A1ED;
                continue;
            }
            0x54A1ED => {
                fl_a = self.m.r32(esp.wrapping_add(0x3D0)); fl_b = 0;
                if fl_a == fl_b { pc = 0x54A203; continue; }
                pc = 0x54A1F7;
                continue;
            }
            0x54A1F7 => {
                fl_a = esi; fl_b = self.m.r32(ebp.wrapping_add(0x3474));
                if fl_a == fl_b { pc = 0x54A3EF; continue; }
                pc = 0x54A203;
                continue;
            }
            0x54A203 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0xC));
                ecx = esp.wrapping_add(0x34);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54A21B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54A21B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54A130, 0x54A21B);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54A3EF; continue; }
                pc = 0x54A223;
                continue;
            }
            0x54A223 => {
                eax = self.m.r32(esi.wrapping_add(0x84));
                esi = self.m.r32(esi.wrapping_add(0x88));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x3D4));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x3D4)));
                self.m.w32(esp.wrapping_add(0x14), (esi));
                fl_a = esi; fl_b = self.m.r32(esp.wrapping_add(0x3D8));
                esi = esi.wrapping_sub(self.m.r32(esp.wrapping_add(0x3D8)));
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                ecx = esp.wrapping_add(0x2C);
                self.m.w32(esp.wrapping_add(0x30), (esi));
                edx = self.m.r32(eax.wrapping_add(0x5C4));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54A25D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54A25D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54A130, 0x54A25D);
                ecx = eax;
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = edi;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x54A3EF; continue; }
                pc = 0x54A26A;
                continue;
            }
            0x54A26A => {
                eax = edi;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                eax = eax.wrapping_mul(self.m.r32(esp.wrapping_add(0x3E0)));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = edi as i32 as i64; if d == 0 { return Err(Gap::Insn(0x54A277)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                esi = self.m.r32(ebp.wrapping_add(0x2C));
                ecx = eax;
                ecx = ecx.wrapping_mul(self.m.r32(esi.wrapping_add(0x5F0)));
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x54A3EF; continue; }
                pc = 0x54A28D;
                continue;
            }
            0x54A28D => {
                ebx = self.m.r32(esp.wrapping_add(0x34));
                eax = self.m.r32(esp.wrapping_add(0x38));
                ebx = ebx.wrapping_mul(0x51C);
                eax = eax.wrapping_mul(0x9C);
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = 0xA;
                edi = eax.wrapping_add(esi.wrapping_mul(1));
                eax = self.m.r32(edi.wrapping_add(0x40EC));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54A2CE; continue; }
                pc = 0x54A2B1;
                continue;
            }
            0x54A2B1 => {
                fl_a = ecx; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54A2B7; continue; }
                pc = 0x54A2B5;
                continue;
            }
            0x54A2B5 => {
                ecx = eax;
                pc = 0x54A2B7;
                continue;
            }
            0x54A2B7 => {
                fl_a = ecx; fl_b = 0xA;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54A2CE; continue; }
                pc = 0x54A2BC;
                continue;
            }
            0x54A2BC => {
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = ecx; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54A2CE; continue; }
                pc = 0x54A2C8;
                continue;
            }
            0x54A2C8 => {
                ecx = self.m.r32(edi.wrapping_add(0x40E8));
                pc = 0x54A2CE;
                continue;
            }
            0x54A2CE => {
                eax = self.m.r32(esi.wrapping_add(0x5E0));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x14));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x14)));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = 0x640000;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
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
                if (fl_a as i32) >= 0 { pc = 0x54A2FE; continue; }
                pc = 0x54A2FA;
                continue;
            }
            0x54A2FA => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x54A30A;
                continue;
            }
            0x54A2FE => {
                fl_a = eax; fl_b = 0x20000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54A30A; continue; }
                pc = 0x54A305;
                continue;
            }
            0x54A305 => {
                eax = 0x20000;
                pc = 0x54A30A;
                continue;
            }
            0x54A30A => {
                edi = eax.wrapping_add(0x10000);
                edi = edi.wrapping_mul(ecx);
                fl_c = (((edi as i32) >> (16 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (0x10 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                fl_a = self.m.r32(ebx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x4618)); fl_b = 0;
                if fl_a == fl_b { pc = 0x54A322; continue; }
                pc = 0x54A320;
                continue;
            }
            0x54A320 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x54A322;
                continue;
            }
            0x54A322 => {
                ecx = self.m.r32(ebp.wrapping_add(0xC8));
                ecx = ecx.wrapping_mul(0x51C);
                eax = esi;
                edx = self.m.r32(eax.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x462C));
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x462C));
                if fl_a != fl_b { pc = 0x54A34A; continue; }
                pc = 0x54A340;
                continue;
            }
            0x54A340 => {
                eax = 2;
                pc = 0x54A3D5;
                continue;
            }
            0x54A34A => {
                ecx = self.m.r32(esp.wrapping_add(0x34));
                edx = self.m.r32(esi.wrapping_add(0x24));
                eax = ecx;
                eax = eax.wrapping_mul(0xBB8);
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                fl_a = (((self.m.r8(edx.wrapping_sub(0x764)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                self.m.w32(esp.wrapping_add(0x20), (edx));
                if fl_a != fl_b { pc = 0x54A3D0; continue; }
                pc = 0x54A368;
                continue;
            }
            0x54A368 => {
                esi = self.m.r32(esp.wrapping_add(0x24));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x54A399; continue; }
                pc = 0x54A370;
                continue;
            }
            0x54A370 => {
                eax = self.m.r32(esp.wrapping_add(0x28));
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x18));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x18)));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebx = eax;
                eax = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x14));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x14)));
                ebx = ebx ^ edx;
                fl_a = ebx; fl_b = 0;
                fl_a = ebx; fl_b = edx;
                ebx = ebx.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = eax;
                ebx = ebx.wrapping_add(eax);
                fl_a = ebx; fl_b = addo;
                fl_c = (((ebx as i32) >> (16 - 1)) as u32) & 1;
                ebx = (((ebx as i32) >> (0x10 & 31)) as u32);
                fl_a = ebx; fl_b = 0;
                fl_a = ebx; fl_b = esi;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x54A3D0; continue; }
                pc = 0x54A395;
                continue;
            }
            0x54A395 => {
                edx = self.m.r32(esp.wrapping_add(0x20));
                pc = 0x54A399;
                continue;
            }
            0x54A399 => {
                eax = self.m.r32(ebp.wrapping_add(0x28F0));
                fl_a = ecx; fl_b = eax;
                if fl_a != fl_b { pc = 0x54A3BA; continue; }
                pc = 0x54A3A3;
                continue;
            }
            0x54A3A3 => {
                esi = self.m.r32(esp.wrapping_add(0x38));
                fl_a = esi; fl_b = self.m.r32(ebp.wrapping_add(0x28F4));
                if fl_a != fl_b { pc = 0x54A3B4; continue; }
                pc = 0x54A3AF;
                continue;
            }
            0x54A3AF => {
                edi = edi.wrapping_add(edi.wrapping_mul(2));
                pc = 0x54A3BA;
                continue;
            }
            0x54A3B4 => {
                fl_a = ecx; fl_b = eax;
                if fl_a != fl_b { pc = 0x54A3BA; continue; }
                pc = 0x54A3B8;
                continue;
            }
            0x54A3B8 => {
                let addo = edi;
                edi = edi.wrapping_add(edi);
                fl_a = edi; fl_b = addo;
                pc = 0x54A3BA;
                continue;
            }
            0x54A3BA => {
                fl_a = (((self.m.r8(edx.wrapping_add(0x450)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if (fl_a as u8 as i8) < (fl_b as u8 as i8) { pc = 0x54A3C5; continue; }
                pc = 0x54A3C3;
                continue;
            }
            0x54A3C3 => {
                let addo = edi;
                edi = edi.wrapping_add(edi);
                fl_a = edi; fl_b = addo;
                pc = 0x54A3C5;
                continue;
            }
            0x54A3C5 => {
                eax = self.m.r32(esp.wrapping_add(0x3E4));
                let addo = edi;
                { let v = (self.m.r32(eax).wrapping_add(edi)); self.m.w32(eax, v); }
                fl_a = self.m.r32(eax); fl_b = addo;
                pc = 0x54A3E4;
                continue;
            }
            0x54A3D0 => {
                eax = 4;
                pc = 0x54A3D5;
                continue;
            }
            0x54A3D5 => {
                ecx = eax.wrapping_add(1);
                eax = self.m.r32(esp.wrapping_add(0x3E8));
                ecx = ecx.wrapping_mul(edi);
                let addo = ecx;
                { let v = (self.m.r32(eax).wrapping_add(ecx)); self.m.w32(eax, v); }
                fl_a = self.m.r32(eax); fl_b = addo;
                pc = 0x54A3E4;
                continue;
            }
            0x54A3E4 => {
                ebx = self.m.r32(esp.wrapping_add(0x10));
                edi = self.m.r32(esp.wrapping_add(0x3DC));
                pc = 0x54A3EF;
                continue;
            }
            0x54A3EF => {
                edx = self.m.r32(ebp.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x528));
                ecx = self.m.r32(eax.wrapping_add(0x20));
                let addo = 0x18;
                eax = eax.wrapping_add(0x18);
                fl_a = eax; fl_b = addo;
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x54A400;
                continue;
            }
            0x54A400 => {
                fl_a = ebx; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54A41A; continue; }
                pc = 0x54A404;
                continue;
            }
            0x54A404 => {
                edx = self.m.r32(eax.wrapping_add(0xC));
                esi = self.m.r32(edx.wrapping_add(ebx.wrapping_mul(4)));
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x54A400; continue; }
                pc = 0x54A411;
                continue;
            }
            0x54A411 => {
                self.m.w32(esp.wrapping_add(0x10), (ebx));
                pc = 0x54A1E3;
                continue;
            }
            0x54A41A => {
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (ebx));
                if fl_a != 0 { pc = 0x54A1E3; continue; }
                pc = 0x54A426;
                continue;
            }
            0x54A426 => {
                ebp = self.m.r32(ebp.wrapping_add(0xD0));
                eax = self.m.r32(esp.wrapping_add(0x3E8));
                let addo = 0x1E;
                ebp = ebp.wrapping_add(0x1E);
                fl_a = ebp; fl_b = addo;
                ebp = ebp.wrapping_mul(self.m.r32(eax));
                eax = 0x7E07E07F;
                { let p = (eax as i32 as i64) * (ebp as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (6 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (6 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ecx = edx;
                fl_c = (ecx >> (31 - 1)) & 1;
                ecx = (ecx >> (0x1F & 31));
                fl_a = ecx; fl_b = 0;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = self.m.r32(esp.wrapping_add(0x3E8));
                self.m.w32(edx, (ecx));
                pc = 0x54A453;
                continue;
            }
            0x54A453 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x54A455;
                continue;
            }
            0x54A455 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x3B8;
                esp = esp.wrapping_add(0x3B8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x24);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54a460 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54a460(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54A460, 0);
        let mut pc = 0x54A460u32;
        loop {
            match pc {
            0x54A460 => {
                fl_a = esp; fl_b = 0x3C0;
                esp = esp.wrapping_sub(0x3C0);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                eax = self.m.r32(edi.wrapping_add(0x3474));
                ecx = self.m.r32(eax.wrapping_add(0x84));
                eax = self.m.r32(eax.wrapping_add(0x88));
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                eax = self.m.r32(edi.wrapping_add(0x30D4));
                eax = eax.wrapping_mul(0x4B);
                let addo = self.m.r32(edi.wrapping_add(0x30D8));
                eax = eax.wrapping_add(self.m.r32(edi.wrapping_add(0x30D8)));
                fl_a = eax; fl_b = addo;
                ebx = self.m.r32(esp.wrapping_add(0x3E0));
                self.m.w32(esp.wrapping_add(0x24), (ecx));
                ecx = eax.wrapping_add(eax.wrapping_mul(4));
                eax = self.m.r32(edi.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x24));
                ecx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(8)).wrapping_add(0x2FC)) as u32);
                eax = self.m.r32(esp.wrapping_add(0x3EC));
                self.m.w32(eax, (0));
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x3F0));
                self.m.w32(ecx, (0));
                eax = self.m.r32(edi.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x528));
                ecx = self.m.r32(eax.wrapping_add(0x20));
                let addo = 0x18;
                eax = eax.wrapping_add(0x18);
                fl_a = eax; fl_b = addo;
                ebp = 0;
                fl_a = 0; fl_b = 0;
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x54A4E0;
                continue;
            }
            0x54A4E0 => {
                fl_a = ebp; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54A4F7; continue; }
                pc = 0x54A4E4;
                continue;
            }
            0x54A4E4 => {
                esi = self.m.r32(eax.wrapping_add(0xC));
                esi = self.m.r32(esi.wrapping_add(ebp.wrapping_mul(4)));
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x54A4E0; continue; }
                pc = 0x54A4F1;
                continue;
            }
            0x54A4F1 => {
                self.m.w32(esp.wrapping_add(0x14), (ebp));
                pc = 0x54A503;
                continue;
            }
            0x54A4F7 => {
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (ebp));
                if fl_a == 0 { pc = 0x54A72C; continue; }
                pc = 0x54A503;
                continue;
            }
            0x54A503 => {
                eax = self.m.r32(esp.wrapping_add(0x3DC));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                fl_c = ((ebx as u64) >> (32 - 16)) as u32 & 1;
                ebx = ebx.wrapping_shl(0x10 & 31);
                fl_a = ebx; fl_b = 0;
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x28), (eax));
                self.m.w32(esp.wrapping_add(0x20), (ebx));
                self.m.w32(esp.wrapping_add(0x30), (edx));
                pc = 0x54A520;
                continue;
            }
            0x54A520 => {
                fl_a = self.m.r32(esi.wrapping_add(0x30)); fl_b = 2;
                if fl_a != fl_b { pc = 0x54A6CE; continue; }
                pc = 0x54A52A;
                continue;
            }
            0x54A52A => {
                fl_a = esi; fl_b = self.m.r32(edi.wrapping_add(0x3474));
                if fl_a == fl_b { pc = 0x54A6CE; continue; }
                pc = 0x54A536;
                continue;
            }
            0x54A536 => {
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(0xC));
                eax = esp.wrapping_add(0x3C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54A54E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54A54E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54A460, 0x54A54E);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54A6CE; continue; }
                pc = 0x54A556;
                continue;
            }
            0x54A556 => {
                eax = self.m.r32(esp.wrapping_add(0x3D4));
                ecx = self.m.r32(esp.wrapping_add(0x28));
                ebx = self.m.r32(esi.wrapping_add(0x84));
                esi = self.m.r32(esi.wrapping_add(0x88));
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                fl_a = ebx; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x54A6CE; continue; }
                pc = 0x54A577;
                continue;
            }
            0x54A577 => {
                ecx = self.m.r32(esp.wrapping_add(0x3D8));
                edx = self.m.r32(esp.wrapping_add(0x20));
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                fl_a = esi; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x54A6CE; continue; }
                pc = 0x54A58C;
                continue;
            }
            0x54A58C => {
                edx = self.m.r32(esp.wrapping_add(0x30));
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                fl_a = ebx; fl_b = edx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x54A6CE; continue; }
                pc = 0x54A59A;
                continue;
            }
            0x54A59A => {
                let addo = 0xF0000;
                ecx = ecx.wrapping_add(0xF0000);
                fl_a = ecx; fl_b = addo;
                fl_a = esi; fl_b = ecx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x54A6CE; continue; }
                pc = 0x54A5A8;
                continue;
            }
            0x54A5A8 => {
                ebp = self.m.r32(esp.wrapping_add(0x3E4));
                eax = esp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x3C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                ecx = ebx;
                self.m.w32(esp.wrapping_add(0x1C), (ebp));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54A5C7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54a0c0(&mut r) { self.gen_bt.push(0x54A5C7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54A460, 0x54A5C7);
                eax = self.m.r32(esp.wrapping_add(0x18));
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x38));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x38)));
                if (fl_a.wrapping_sub(fl_b) as i32) >= 0 { pc = 0x54A5D6; continue; }
                pc = 0x54A5D1;
                continue;
            }
            0x54A5D1 => {
                edx = edx | 0xFFFFFFFF;
                fl_a = edx; fl_b = 0;
                pc = 0x54A5DD;
                continue;
            }
            0x54A5D6 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                pc = 0x54A5DD;
                continue;
            }
            0x54A5DD => {
                eax = self.m.r32(esp.wrapping_add(0x3E8));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54A5E9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54b870(&mut r) { self.gen_bt.push(0x54A5E9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54A460, 0x54A5E9);
                fl_a = edx; fl_b = eax;
                if fl_a != fl_b { pc = 0x54A5F5; continue; }
                pc = 0x54A5ED;
                continue;
            }
            0x54A5ED => {
                edx = ebp.wrapping_add(ebp.wrapping_mul(1));
                self.m.w32(esp.wrapping_add(0x10), (edx));
                pc = 0x54A5F5;
                continue;
            }
            0x54A5F5 => {
                ebp = self.m.r32(esp.wrapping_add(0x3C));
                eax = self.m.r32(edi.wrapping_add(0xC8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54A607);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54a100(&mut r) { self.gen_bt.push(0x54A607); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54A460, 0x54A607);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54A615; continue; }
                pc = 0x54A60B;
                continue;
            }
            0x54A60B => {
                eax = 2;
                pc = 0x54A6B9;
                continue;
            }
            0x54A615 => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                edx = self.m.r32(eax.wrapping_add(0x24));
                ecx = ebp;
                ecx = ecx.wrapping_mul(0xBB8);
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                fl_a = (((self.m.r8(edx.wrapping_sub(0x764)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                self.m.w32(esp.wrapping_add(0x34), (edx));
                if fl_a != fl_b { pc = 0x54A6B4; continue; }
                pc = 0x54A636;
                continue;
            }
            0x54A636 => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x54A663; continue; }
                pc = 0x54A63E;
                continue;
            }
            0x54A63E => {
                eax = self.m.r32(esp.wrapping_add(0x24));
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebx = eax;
                eax = self.m.r32(esp.wrapping_add(0x2C));
                ebx = ebx ^ edx;
                fl_a = ebx; fl_b = 0;
                fl_a = ebx; fl_b = edx;
                ebx = ebx.wrapping_sub(edx);
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = eax;
                ebx = ebx.wrapping_add(eax);
                fl_a = ebx; fl_b = addo;
                fl_c = (((ebx as i32) >> (16 - 1)) as u32) & 1;
                ebx = (((ebx as i32) >> (0x10 & 31)) as u32);
                fl_a = ebx; fl_b = 0;
                fl_a = ebx; fl_b = ecx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x54A6B4; continue; }
                pc = 0x54A65F;
                continue;
            }
            0x54A65F => {
                edx = self.m.r32(esp.wrapping_add(0x34));
                pc = 0x54A663;
                continue;
            }
            0x54A663 => {
                eax = self.m.r32(edi.wrapping_add(0x28F0));
                fl_a = ebp; fl_b = eax;
                if fl_a != fl_b { pc = 0x54A691; continue; }
                pc = 0x54A66D;
                continue;
            }
            0x54A66D => {
                ecx = self.m.r32(esp.wrapping_add(0x40));
                fl_a = ecx; fl_b = self.m.r32(edi.wrapping_add(0x28F4));
                if fl_a != fl_b { pc = 0x54A682; continue; }
                pc = 0x54A679;
                continue;
            }
            0x54A679 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                pc = 0x54A68D;
                continue;
            }
            0x54A682 => {
                fl_a = ebp; fl_b = eax;
                if fl_a != fl_b { pc = 0x54A691; continue; }
                pc = 0x54A686;
                continue;
            }
            0x54A686 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                eax = ecx.wrapping_add(ecx.wrapping_mul(1));
                pc = 0x54A68D;
                continue;
            }
            0x54A68D => {
                self.m.w32(esp.wrapping_add(0x10), (eax));
                pc = 0x54A691;
                continue;
            }
            0x54A691 => {
                fl_a = (((self.m.r8(edx.wrapping_add(0x450)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if (fl_a as u8 as i8) < (fl_b as u8 as i8) { pc = 0x54A6A5; continue; }
                pc = 0x54A69A;
                continue;
            }
            0x54A69A => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edx = ecx.wrapping_add(ecx.wrapping_mul(1));
                self.m.w32(esp.wrapping_add(0x10), (edx));
                pc = 0x54A6A5;
                continue;
            }
            0x54A6A5 => {
                eax = self.m.r32(esp.wrapping_add(0x3EC));
                ecx = self.m.r32(esp.wrapping_add(0x10));
                let addo = ecx;
                { let v = (self.m.r32(eax).wrapping_add(ecx)); self.m.w32(eax, v); }
                fl_a = self.m.r32(eax); fl_b = addo;
                pc = 0x54A6CA;
                continue;
            }
            0x54A6B4 => {
                eax = 4;
                pc = 0x54A6B9;
                continue;
            }
            0x54A6B9 => {
                edx = eax.wrapping_add(1);
                edx = edx.wrapping_mul(self.m.r32(esp.wrapping_add(0x10)));
                eax = self.m.r32(esp.wrapping_add(0x3F0));
                let addo = edx;
                { let v = (self.m.r32(eax).wrapping_add(edx)); self.m.w32(eax, v); }
                fl_a = self.m.r32(eax); fl_b = addo;
                pc = 0x54A6CA;
                continue;
            }
            0x54A6CA => {
                ebp = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x54A6CE;
                continue;
            }
            0x54A6CE => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x528));
                ecx = self.m.r32(eax.wrapping_add(0x20));
                let addo = 0x18;
                eax = eax.wrapping_add(0x18);
                fl_a = eax; fl_b = addo;
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x54A6E0;
                continue;
            }
            0x54A6E0 => {
                fl_a = ebp; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54A6FA; continue; }
                pc = 0x54A6E4;
                continue;
            }
            0x54A6E4 => {
                edx = self.m.r32(eax.wrapping_add(0xC));
                esi = self.m.r32(edx.wrapping_add(ebp.wrapping_mul(4)));
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x54A6E0; continue; }
                pc = 0x54A6F1;
                continue;
            }
            0x54A6F1 => {
                self.m.w32(esp.wrapping_add(0x14), (ebp));
                pc = 0x54A520;
                continue;
            }
            0x54A6FA => {
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (ebp));
                if fl_a != 0 { pc = 0x54A520; continue; }
                pc = 0x54A706;
                continue;
            }
            0x54A706 => {
                edi = self.m.r32(edi.wrapping_add(0xD0));
                ecx = self.m.r32(esp.wrapping_add(0x3F0));
                let addo = 0x1E;
                edi = edi.wrapping_add(0x1E);
                fl_a = edi; fl_b = addo;
                edi = edi.wrapping_mul(self.m.r32(ecx));
                eax = 0x7E07E07F;
                { let p = (eax as i32 as i64) * (edi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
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
                self.m.w32(ecx, (eax));
                pc = 0x54A72C;
                continue;
            }
            0x54A72C => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x3C0;
                esp = esp.wrapping_add(0x3C0);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x24);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54a740 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54a740(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54A740, 0);
        let mut pc = 0x54A740u32;
        loop {
            match pc {
            0x54A740 => {
                eax = self.m.r32(ecx.wrapping_add(0x18));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ecx.wrapping_add(0xB4));
                fl_a = esi; fl_b = 1;
                esi = esi.wrapping_sub(1);
                edx = eax.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x10);
                self.m.w32(ebx, (edx));
                self.m.w32(edi, (eax));
                if fl_a == fl_b { pc = 0x54A761; continue; }
                pc = 0x54A75C;
                continue;
            }
            0x54A75C => {
                fl_a = esi; fl_b = 2;
                esi = esi.wrapping_sub(2);
                if fl_a != fl_b { pc = 0x54A777; continue; }
                pc = 0x54A761;
                continue;
            }
            0x54A761 => {
                esi = self.m.r32(ecx.wrapping_add(0xDC));
                esi = esi.wrapping_mul(self.m.r32(ecx.wrapping_add(0xBC)));
                let addo = eax;
                esi = esi.wrapping_add(eax);
                fl_a = esi; fl_b = addo;
                eax = edx.wrapping_add(edx.wrapping_mul(1));
                self.m.w32(edi, (esi));
                self.m.w32(ebx, (eax));
                pc = 0x54A777;
                continue;
            }
            0x54A777 => {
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

    /// WA 0x54a780 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54a780(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54A780, 0);
        let mut pc = 0x54A780u32;
        loop {
            match pc {
            0x54A780 => {
                eax = self.m.r32(ecx.wrapping_add(0x10));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0xC));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edx, (eax));
                eax = self.m.r32(ecx.wrapping_add(0x18));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ecx.wrapping_add(0xC));
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 4;
                self.m.w32(ebx, (edi));
                if fl_a > fl_b { pc = 0x54A88D; continue; }
                pc = 0x54A7A5;
                continue;
            }
            0x54A7A5 => {
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x54A8DC));
                continue;
            }
            0x54A7AC => {
                eax = self.m.r32(ecx.wrapping_add(0x30));
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0x40));
                eax = eax.wrapping_sub(self.m.r32(ecx.wrapping_add(0x40)));
                esi = self.m.r32(esi.wrapping_add(0x2C));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebp = eax;
                eax = self.m.r32(ecx.wrapping_add(0x2C));
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0x3C));
                eax = eax.wrapping_sub(self.m.r32(ecx.wrapping_add(0x3C)));
                ebp = ebp ^ edx;
                fl_a = ebp; fl_b = 0;
                fl_a = ebp; fl_b = edx;
                ebp = ebp.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = eax;
                ebp = ebp.wrapping_add(eax);
                fl_a = ebp; fl_b = addo;
                eax = ebp;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = self.m.r32(esi.wrapping_add(0x77C0)) as i32 as i64; if d == 0 { return Err(Gap::Insn(0x54A7CC)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                edx = self.m.r32(ecx.wrapping_add(0x28));
                edx = edx.wrapping_mul(0xFFFF0000);
                ebp = eax;
                eax = 0x10624DD3;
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
                esi = eax;
                eax = self.m.r32(ecx.wrapping_add(0x54));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                let addo = 0x10000;
                esi = esi.wrapping_add(0x10000);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = 0x1999;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54A823; continue; }
                pc = 0x54A80A;
                continue;
            }
            0x54A80A => {
                esi = 0x1999;
                eax = edi;
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                self.m.w32(ebx, (eax));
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
            0x54A823 => {
                fl_a = esi; fl_b = 0x10000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54A830; continue; }
                pc = 0x54A82B;
                continue;
            }
            0x54A82B => {
                esi = 0x10000;
                pc = 0x54A830;
                continue;
            }
            0x54A830 => {
                eax = edi;
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                self.m.w32(ebx, (eax));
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
            0x54A844 => {
                eax = self.m.r32(ecx.wrapping_add(0x2C));
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0x3C));
                eax = eax.wrapping_sub(self.m.r32(ecx.wrapping_add(0x3C)));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebp = eax;
                eax = self.m.r32(ecx.wrapping_add(0x28));
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0x38));
                eax = eax.wrapping_sub(self.m.r32(ecx.wrapping_add(0x38)));
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                ebp = ebp ^ edx;
                fl_a = ebp; fl_b = 0;
                fl_a = ebp; fl_b = edx;
                ebp = ebp.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = eax;
                ebp = ebp.wrapping_add(eax);
                fl_a = ebp; fl_b = addo;
                eax = ebp;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = self.m.r32(ecx.wrapping_add(0x77C0)) as i32 as i64; if d == 0 { return Err(Gap::Insn(0x54A864)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                ecx = 0x10000;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                if (fl_a.wrapping_sub(fl_b) as i32) < 0 { pc = 0x54A8C3; continue; }
                pc = 0x54A873;
                continue;
            }
            0x54A873 => {
                fl_a = ecx; fl_b = 0x10000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54A880; continue; }
                pc = 0x54A87B;
                continue;
            }
            0x54A87B => {
                ecx = 0x10000;
                pc = 0x54A880;
                continue;
            }
            0x54A880 => {
                eax = edi;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                self.m.w32(ebx, (eax));
                pc = 0x54A88D;
                continue;
            }
            0x54A88D => {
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
            0x54A894 => {
                eax = self.m.r32(ecx.wrapping_add(0x28));
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0x38));
                eax = eax.wrapping_sub(self.m.r32(ecx.wrapping_add(0x38)));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebp = eax;
                eax = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0x34));
                eax = eax.wrapping_sub(self.m.r32(ecx.wrapping_add(0x34)));
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                ebp = ebp ^ edx;
                fl_a = ebp; fl_b = 0;
                fl_a = ebp; fl_b = edx;
                ebp = ebp.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = eax;
                ebp = ebp.wrapping_add(eax);
                fl_a = ebp; fl_b = addo;
                eax = ebp;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = self.m.r32(ecx.wrapping_add(0x77C0)) as i32 as i64; if d == 0 { return Err(Gap::Insn(0x54A8B4)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                ecx = 0x10000;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                if (fl_a.wrapping_sub(fl_b) as i32) >= 0 { pc = 0x54A873; continue; }
                pc = 0x54A8C3;
                continue;
            }
            0x54A8C3 => {
                eax = edi;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebx, (eax));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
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

    /// WA 0x54a8f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54a8f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54A8F0, 0);
        let mut pc = 0x54A8F0u32;
        loop {
            match pc {
            0x54A8F0 => {
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x18));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(ebp.wrapping_add(0x18));
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x54A90F; continue; }
                pc = 0x54A903;
                continue;
            }
            0x54A903 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                esi = self.m.r32(esp);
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
            0x54A90F => {
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                fl_a = ecx & ecx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                if fl_a != 0 { pc = 0x54A931; continue; }
                pc = 0x54A91A;
                continue;
            }
            0x54A91A => {
                fl_a = self.m.r32(esi.wrapping_add(0x10)); fl_b = ecx;
                if fl_a == fl_b { pc = 0x54A92D; continue; }
                pc = 0x54A91F;
                continue;
            }
            0x54A91F => {
                eax = 1;
                esi = self.m.r32(esp);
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
            0x54A92D => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x54A937; continue; }
                pc = 0x54A931;
                continue;
            }
            0x54A931 => {
                fl_a = self.m.r32(esi.wrapping_add(0x10)); fl_b = 0;
                if fl_a == fl_b { pc = 0x54A903; continue; }
                pc = 0x54A937;
                continue;
            }
            0x54A937 => {
                ebx = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x54A948; continue; }
                pc = 0x54A93E;
                continue;
            }
            0x54A93E => {
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x54A91F; continue; }
                pc = 0x54A944;
                continue;
            }
            0x54A944 => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a != 0 { pc = 0x54A94E; continue; }
                pc = 0x54A948;
                continue;
            }
            0x54A948 => {
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x54A903; continue; }
                pc = 0x54A94E;
                continue;
            }
            0x54A94E => {
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x18));
                if fl_a != fl_b { pc = 0x54AA6C; continue; }
                pc = 0x54A957;
                continue;
            }
            0x54A957 => {
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 4;
                if fl_a > fl_b { pc = 0x54AA6C; continue; }
                pc = 0x54A963;
                continue;
            }
            0x54A963 => {
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x54AAE0));
                continue;
            }
            0x54A96A => {
                eax = self.m.r32(esi.wrapping_add(0x10));
                ecx = self.m.r32(esi.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(0x1C);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54A97B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54c280(&mut r) { self.gen_bt.push(0x54A97B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54A8F0, 0x54A97B);
                edx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = ebp.wrapping_add(0x1C);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54A98C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54c280(&mut r) { self.gen_bt.push(0x54A98C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54A8F0, 0x54A98C);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = esi;
                ecx = (ecx & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                ecx = ecx.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(1);
                eax = ecx;
                esi = self.m.r32(esp);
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
            0x54A9A2 => {
                edx = self.m.r32(esi.wrapping_add(0x10));
                ecx = self.m.r32(esi.wrapping_add(0xC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54A9B4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54d0b0(&mut r) { self.gen_bt.push(0x54A9B4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54A8F0, 0x54A9B4);
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                let addo = 0x1C;
                ebp = ebp.wrapping_add(0x1C);
                fl_a = ebp; fl_b = addo;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54A9C8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54d0b0(&mut r) { self.gen_bt.push(0x54A9C8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54A8F0, 0x54A9C8);
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = esi;
                edx = (edx & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                eax = edx;
                esi = self.m.r32(esp);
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
            0x54A9DE => {
                eax = self.m.r32(esi.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0xC));
                ecx = esi.wrapping_add(0x1C);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54A9EE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54df80(&mut r) { self.gen_bt.push(0x54A9EE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54A8F0, 0x54A9EE);
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                ecx = ebp.wrapping_add(0x1C);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54AA00);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54df80(&mut r) { self.gen_bt.push(0x54AA00); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54A8F0, 0x54AA00);
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = esi;
                edx = (edx & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                eax = edx;
                esi = self.m.r32(esp);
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
            0x54AA16 => {
                eax = self.m.r32(esi.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0xC));
                ecx = esi.wrapping_add(0x1C);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54AA26);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54df80(&mut r) { self.gen_bt.push(0x54AA26); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54A8F0, 0x54AA26);
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                ecx = ebp.wrapping_add(0x1C);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54AA38);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54df80(&mut r) { self.gen_bt.push(0x54AA38); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54A8F0, 0x54AA38);
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = esi;
                edx = (edx & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                eax = edx;
                esi = self.m.r32(esp);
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
            0x54AA4E => {
                eax = self.m.r32(esi.wrapping_add(0xC));
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x10));
                eax = eax.wrapping_sub(self.m.r32(esi.wrapping_add(0x10)));
                fl_a = ebx; fl_b = ecx;
                ebx = ebx.wrapping_sub(ecx);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebx; fl_b = eax;
                ecx = (ecx & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                ecx = ecx.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(1);
                eax = ecx;
                esi = self.m.r32(esp);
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
            0x54AA6C => {
                edx = esp.wrapping_add(0x10);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x1C);
                ecx = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54AA7D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54a780(&mut r) { self.gen_bt.push(0x54AA7D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54A8F0, 0x54AA7D);
                eax = esp.wrapping_add(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x14);
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54AA8E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54a780(&mut r) { self.gen_bt.push(0x54AA8E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54A8F0, 0x54AA8E);
                eax = self.m.r32(esp.wrapping_add(0x1C));
                ecx = self.m.r32(esp.wrapping_add(0xC));
                let addo = 0x19;
                eax = eax.wrapping_add(0x19);
                fl_a = eax; fl_b = addo;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                let addo = 0x19;
                ecx = ecx.wrapping_add(0x19);
                fl_a = ecx; fl_b = addo;
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x54AAA0)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                ecx = eax.wrapping_add(eax.wrapping_mul(4));
                eax = 0x2AAAAAAB;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = self.m.r32(esp.wrapping_add(0x10));
                ecx = edx;
                let addo = 0x19;
                eax = eax.wrapping_add(0x19);
                fl_a = eax; fl_b = addo;
                fl_c = (ecx >> (31 - 1)) & 1;
                ecx = (ecx >> (0x1F & 31));
                fl_a = ecx; fl_b = 0;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = self.m.r32(esp.wrapping_add(0x14));
                esi = edx.wrapping_add(0x19);
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = esi as i32 as i64; if d == 0 { return Err(Gap::Insn(0x54AAC5)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                edx = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = eax; fl_b = ecx;
                edx = (edx & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                eax = edx;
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

    /// WA 0x54ab00 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54ab00(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54AB00, 0);
        let mut pc = 0x54AB00u32;
        loop {
            match pc {
            0x54AB00 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebx.wrapping_add(0x2908)); fl_b = ebp;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x54AC7B; continue; }
                pc = 0x54AB16;
                continue;
            }
            0x54AB16 => {
                eax = self.m.r32(ebx.wrapping_add(0x2904));
                self.m.w32(ebx.wrapping_add(0x291C), (ebp));
                ecx = (((self.m.r8(eax.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0xE8)) as u32) as u8 as i8 as i32) as u32);
                fl_a = ecx; fl_b = ebp;
                self.m.w32(ebx.wrapping_add(0x2908), (ecx));
                if fl_a != fl_b { pc = 0x54AB90; continue; }
                pc = 0x54AB34;
                continue;
            }
            0x54AB34 => {
                eax = self.m.r32(ebx.wrapping_add(0x2914));
                edi = self.m.r32(ebx.wrapping_add(0x2918));
                esi = self.m.r32(ebx.wrapping_add(0x3474));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                fl_c = ((edi as u64) >> (32 - 16)) as u32 & 1;
                edi = edi.wrapping_shl(0x10 & 31);
                fl_a = edi; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54AB52);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x54AB52); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54AB00, 0x54AB52);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x293C), (ebp));
                self.m.w32(ebx.wrapping_add(0x2928), (0xA));
                if fl_a == 0 { pc = 0x54AC5B; continue; }
                pc = 0x54AB6A;
                continue;
            }
            0x54AB6A => {
                eax = self.m.r32(ebx.wrapping_add(0xD8));
                fl_a = eax; fl_b = 0x69;
                if fl_a != fl_b { pc = 0x54AB7B; continue; }
                pc = 0x54AB75;
                continue;
            }
            0x54AB75 => {
                self.m.w32(ebx.wrapping_add(0x2924), (ebp));
                pc = 0x54AB7B;
                continue;
            }
            0x54AB7B => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebx.wrapping_add(0x2920), (ebp));
                self.m.w32(ebx.wrapping_add(0xD4), (eax));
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
            0x54AB90 => {
                ecx = (self.m.r8(eax.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0xE5)) as u32);
                edx = (self.m.r8(eax.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0xE4)) as u32);
                fl_c = (((((ecx & 0xFFFF)) & 0xFFFF) as u64) >> (16 - 8)) as u32 & 1;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF).wrapping_shl(8 & 31)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = (((edx & 0xFFFF)) & 0xFFFF);
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF).wrapping_add((edx & 0xFFFF))) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = addo;
                ecx = (((ecx & 0xFFFF) as u16 as i16 as i32) as u32);
                self.m.w32(ebx.wrapping_add(0x290C), (ecx));
                edx = (self.m.r8(eax.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0xE7)) as u32);
                ecx = (self.m.r8(eax.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0xE6)) as u32);
                fl_c = (((((edx & 0xFFFF)) & 0xFFFF) as u64) >> (16 - 8)) as u32 & 1;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF).wrapping_shl(8 & 31)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = (((ecx & 0xFFFF)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF).wrapping_add((ecx & 0xFFFF))) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = addo;
                edx = (((edx & 0xFFFF) as u16 as i16 as i32) as u32);
                let addo = 5;
                eax = eax.wrapping_add(5);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebx.wrapping_add(0x2910), (edx));
                self.m.w32(ebx.wrapping_add(0x2904), (eax));
                ecx = (self.m.r8(eax.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0xE5)) as u32);
                edx = (self.m.r8(eax.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0xE4)) as u32);
                fl_c = (((((ecx & 0xFFFF)) & 0xFFFF) as u64) >> (16 - 8)) as u32 & 1;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF).wrapping_shl(8 & 31)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = (((edx & 0xFFFF)) & 0xFFFF);
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF).wrapping_add((edx & 0xFFFF))) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = addo;
                ecx = (((ecx & 0xFFFF) as u16 as i16 as i32) as u32);
                self.m.w32(ebx.wrapping_add(0x2914), (ecx));
                edx = (self.m.r8(eax.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0xE7)) as u32);
                eax = (eax & !0xFFFF) | (((self.m.r8(eax.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0xE6)) as u32)) & 0xFFFF);
                fl_c = (((((edx & 0xFFFF)) & 0xFFFF) as u64) >> (16 - 8)) as u32 & 1;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF).wrapping_shl(8 & 31)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = (((eax & 0xFFFF)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF).wrapping_add((eax & 0xFFFF))) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = addo;
                fl_a = self.m.r32(ebx.wrapping_add(0x2908)); fl_b = 4;
                ecx = (((edx & 0xFFFF) as u16 as i16 as i32) as u32);
                self.m.w32(ebx.wrapping_add(0x2918), (ecx));
                if fl_a != fl_b { pc = 0x54AC75; continue; }
                pc = 0x54AC23;
                continue;
            }
            0x54AC23 => {
                edx = self.m.r32(ebx.wrapping_add(0x290C));
                edi = self.m.r32(ebx.wrapping_add(0x2910));
                esi = self.m.r32(ebx.wrapping_add(0x3474));
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                fl_c = ((edi as u64) >> (32 - 16)) as u32 & 1;
                edi = edi.wrapping_shl(0x10 & 31);
                fl_a = edi; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54AC41);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x54AC41); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54AB00, 0x54AC41);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x54AC75; continue; }
                pc = 0x54AC45;
                continue;
            }
            0x54AC45 => {
                self.m.w32(ebx.wrapping_add(0x2908), (ebp));
                self.m.w32(ebx.wrapping_add(0x293C), (ebp));
                self.m.w32(ebx.wrapping_add(0x2928), (0xA));
                pc = 0x54AC5B;
                continue;
            }
            0x54AC5B => {
                let addo = 1;
                { let v = (self.m.r32(ebx.wrapping_add(0x2920)).wrapping_add(1)); self.m.w32(ebx.wrapping_add(0x2920), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x2920)); fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebx.wrapping_add(0xD4), (0x64));
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x54AC75 => {
                self.m.w32(ebx.wrapping_add(0x2900), (ebp));
                pc = 0x54AC7B;
                continue;
            }
            0x54AC7B => {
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
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54ac90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54ac90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54AC90, 0);
        let mut pc = 0x54AC90u32;
        loop {
            match pc {
            0x54AC90 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ecx.wrapping_add(0x3474));
                edx = self.m.r32(eax.wrapping_add(0x44));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ecx.wrapping_add(0x2914));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(eax.wrapping_add(0x84));
                eax = (((self.m.r16(eax.wrapping_add(0x8A)) as u32) as u16 as i16 as i32) as u32);
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0x2918));
                eax = eax.wrapping_sub(self.m.r32(ecx.wrapping_add(0x2918)));
                self.m.w32(esp.wrapping_add(0x10), (edx));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                esi = eax;
                esi = esi ^ edx;
                fl_a = esi; fl_b = 0;
                eax = edi;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = eax;
                esi = esi.wrapping_add(eax);
                fl_a = esi; fl_b = addo;
                eax = self.m.r32(ecx.wrapping_add(0x2908));
                edx = eax.wrapping_add(3);
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx; fl_b = 7;
                if fl_a > fl_b { pc = 0x54AE1C; continue; }
                pc = 0x54ACE4;
                continue;
            }
            0x54ACE4 => {
                pc = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x54AE30));
                continue;
            }
            0x54ACEB => {
                fl_a = esi; fl_b = 0x20;
                edx = 1;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54AD17; continue; }
                pc = 0x54ACF5;
                continue;
            }
            0x54ACF5 => {
                let addo = edx;
                { let v = (self.m.r32(ecx.wrapping_add(0x2920)).wrapping_add(edx)); self.m.w32(ecx.wrapping_add(0x2920), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x2920)); fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x293C), (ebp));
                self.m.w32(ecx.wrapping_add(0x2928), (0xA));
                self.m.w32(ecx.wrapping_add(0xD4), (0x64));
                pc = 0x54AD46;
                continue;
            }
            0x54AD17 => {
                fl_a = esi; fl_b = 5;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x54AD40; continue; }
                pc = 0x54AD1C;
                continue;
            }
            0x54AD1C => {
                fl_a = eax; fl_b = ebp;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54AD2C; continue; }
                pc = 0x54AD20;
                continue;
            }
            0x54AD20 => {
                esi = ebx.wrapping_add(3);
                fl_c = ((esi as u64) >> (32 - 16)) as u32 & 1;
                esi = esi.wrapping_shl(0x10 & 31);
                fl_a = esi; fl_b = 0;
                fl_a = edi; fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54AD38; continue; }
                pc = 0x54AD2A;
                continue;
            }
            0x54AD2A => {
                fl_a = eax; fl_b = ebp;
                pc = 0x54AD2C;
                continue;
            }
            0x54AD2C => {
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54AD40; continue; }
                pc = 0x54AD2E;
                continue;
            }
            0x54AD2E => {
                let addo = 0xFFFFFFFD;
                ebx = ebx.wrapping_add(0xFFFFFFFD);
                fl_a = ebx; fl_b = addo;
                fl_c = ((ebx as u64) >> (32 - 16)) as u32 & 1;
                ebx = ebx.wrapping_shl(0x10 & 31);
                fl_a = ebx; fl_b = 0;
                fl_a = edi; fl_b = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x54AD40; continue; }
                pc = 0x54AD38;
                continue;
            }
            0x54AD38 => {
                self.m.w32(ecx.wrapping_add(0x2908), (ebp));
                pc = 0x54AD46;
                continue;
            }
            0x54AD40 => {
                self.m.w32(ecx.wrapping_add(0xE0), (eax));
                pc = 0x54AD46;
                continue;
            }
            0x54AD46 => {
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 0x66;
                if fl_a == fl_b { pc = 0x54AE1C; continue; }
                pc = 0x54AD51;
                continue;
            }
            0x54AD51 => {
                let addo = edx;
                { let v = (self.m.r32(ecx.wrapping_add(0x291C)).wrapping_add(edx)); self.m.w32(ecx.wrapping_add(0x291C), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x291C)); fl_b = addo;
                fl_a = self.m.r32(ecx.wrapping_add(0x291C)); fl_b = 0x32;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54AE1C; continue; }
                pc = 0x54AD64;
                continue;
            }
            0x54AD64 => {
                let addo = edx;
                { let v = (self.m.r32(ecx.wrapping_add(0x2920)).wrapping_add(edx)); self.m.w32(ecx.wrapping_add(0x2920), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x2920)); fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0x2908)); fl_b = ebp;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ecx.wrapping_add(0x293C), (ebp));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ecx.wrapping_add(0x2928), (0xA));
                self.m.w32(ecx.wrapping_add(0xD4), (0x64));
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x54AD95 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x2900)); fl_b = ebp;
                if fl_a != fl_b { pc = 0x54ADBE; continue; }
                pc = 0x54AD9D;
                continue;
            }
            0x54AD9D => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ecx.wrapping_add(0xE0), (eax));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0x2908)); fl_b = ebp;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ecx.wrapping_add(0x2900), (1));
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x54ADBE => {
                fl_a = esi; fl_b = 5;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54AE16; continue; }
                pc = 0x54ADC3;
                continue;
            }
            0x54ADC3 => {
                let addo = 1;
                { let v = (self.m.r32(ecx.wrapping_add(0x2920)).wrapping_add(1)); self.m.w32(ecx.wrapping_add(0x2920), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x2920)); fl_b = addo;
                pc = 0x54ADEB;
                continue;
            }
            0x54ADCC => {
                fl_a = esi; fl_b = 5;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54AE16; continue; }
                pc = 0x54ADD1;
                continue;
            }
            0x54ADD1 => {
                edx = 1;
                let addo = edx;
                { let v = (self.m.r32(ecx.wrapping_add(0x291C)).wrapping_add(edx)); self.m.w32(ecx.wrapping_add(0x291C), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x291C)); fl_b = addo;
                fl_a = self.m.r32(ecx.wrapping_add(0x291C)); fl_b = 0x32;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54AE16; continue; }
                pc = 0x54ADE5;
                continue;
            }
            0x54ADE5 => {
                let addo = edx;
                { let v = (self.m.r32(ecx.wrapping_add(0x2920)).wrapping_add(edx)); self.m.w32(ecx.wrapping_add(0x2920), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x2920)); fl_b = addo;
                pc = 0x54ADEB;
                continue;
            }
            0x54ADEB => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0x2908)); fl_b = ebp;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ecx.wrapping_add(0x293C), (ebp));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ecx.wrapping_add(0xD4), (0x64));
                self.m.w32(ecx.wrapping_add(0x2928), (0xA));
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x54AE16 => {
                self.m.w32(ecx.wrapping_add(0x2908), (ebp));
                pc = 0x54AE1C;
                continue;
            }
            0x54AE1C => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0x2908)); fl_b = ebp;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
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

    /// WA 0x54ae50 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54ae50(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54AE50, 0);
        let mut pc = 0x54AE50u32;
        loop {
            match pc {
            0x54AC90 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ecx.wrapping_add(0x3474));
                edx = self.m.r32(eax.wrapping_add(0x44));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ecx.wrapping_add(0x2914));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(eax.wrapping_add(0x84));
                eax = (((self.m.r16(eax.wrapping_add(0x8A)) as u32) as u16 as i16 as i32) as u32);
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0x2918));
                eax = eax.wrapping_sub(self.m.r32(ecx.wrapping_add(0x2918)));
                self.m.w32(esp.wrapping_add(0x10), (edx));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                esi = eax;
                esi = esi ^ edx;
                fl_a = esi; fl_b = 0;
                eax = edi;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = eax;
                esi = esi.wrapping_add(eax);
                fl_a = esi; fl_b = addo;
                eax = self.m.r32(ecx.wrapping_add(0x2908));
                edx = eax.wrapping_add(3);
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx; fl_b = 7;
                if fl_a > fl_b { pc = 0x54AE1C; continue; }
                pc = 0x54ACE4;
                continue;
            }
            0x54ACE4 => {
                pc = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x54AE30));
                continue;
            }
            0x54ACEB => {
                fl_a = esi; fl_b = 0x20;
                edx = 1;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54AD17; continue; }
                pc = 0x54ACF5;
                continue;
            }
            0x54ACF5 => {
                let addo = edx;
                { let v = (self.m.r32(ecx.wrapping_add(0x2920)).wrapping_add(edx)); self.m.w32(ecx.wrapping_add(0x2920), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x2920)); fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x293C), (ebp));
                self.m.w32(ecx.wrapping_add(0x2928), (0xA));
                self.m.w32(ecx.wrapping_add(0xD4), (0x64));
                pc = 0x54AD46;
                continue;
            }
            0x54AD17 => {
                fl_a = esi; fl_b = 5;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x54AD40; continue; }
                pc = 0x54AD1C;
                continue;
            }
            0x54AD1C => {
                fl_a = eax; fl_b = ebp;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54AD2C; continue; }
                pc = 0x54AD20;
                continue;
            }
            0x54AD20 => {
                esi = ebx.wrapping_add(3);
                fl_c = ((esi as u64) >> (32 - 16)) as u32 & 1;
                esi = esi.wrapping_shl(0x10 & 31);
                fl_a = esi; fl_b = 0;
                fl_a = edi; fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54AD38; continue; }
                pc = 0x54AD2A;
                continue;
            }
            0x54AD2A => {
                fl_a = eax; fl_b = ebp;
                pc = 0x54AD2C;
                continue;
            }
            0x54AD2C => {
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54AD40; continue; }
                pc = 0x54AD2E;
                continue;
            }
            0x54AD2E => {
                let addo = 0xFFFFFFFD;
                ebx = ebx.wrapping_add(0xFFFFFFFD);
                fl_a = ebx; fl_b = addo;
                fl_c = ((ebx as u64) >> (32 - 16)) as u32 & 1;
                ebx = ebx.wrapping_shl(0x10 & 31);
                fl_a = ebx; fl_b = 0;
                fl_a = edi; fl_b = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x54AD40; continue; }
                pc = 0x54AD38;
                continue;
            }
            0x54AD38 => {
                self.m.w32(ecx.wrapping_add(0x2908), (ebp));
                pc = 0x54AD46;
                continue;
            }
            0x54AD40 => {
                self.m.w32(ecx.wrapping_add(0xE0), (eax));
                pc = 0x54AD46;
                continue;
            }
            0x54AD46 => {
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 0x66;
                if fl_a == fl_b { pc = 0x54AE1C; continue; }
                pc = 0x54AD51;
                continue;
            }
            0x54AD51 => {
                let addo = edx;
                { let v = (self.m.r32(ecx.wrapping_add(0x291C)).wrapping_add(edx)); self.m.w32(ecx.wrapping_add(0x291C), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x291C)); fl_b = addo;
                fl_a = self.m.r32(ecx.wrapping_add(0x291C)); fl_b = 0x32;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54AE1C; continue; }
                pc = 0x54AD64;
                continue;
            }
            0x54AD64 => {
                let addo = edx;
                { let v = (self.m.r32(ecx.wrapping_add(0x2920)).wrapping_add(edx)); self.m.w32(ecx.wrapping_add(0x2920), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x2920)); fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0x2908)); fl_b = ebp;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ecx.wrapping_add(0x293C), (ebp));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ecx.wrapping_add(0x2928), (0xA));
                self.m.w32(ecx.wrapping_add(0xD4), (0x64));
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x54AD95 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x2900)); fl_b = ebp;
                if fl_a != fl_b { pc = 0x54ADBE; continue; }
                pc = 0x54AD9D;
                continue;
            }
            0x54AD9D => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ecx.wrapping_add(0xE0), (eax));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0x2908)); fl_b = ebp;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ecx.wrapping_add(0x2900), (1));
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x54ADBE => {
                fl_a = esi; fl_b = 5;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54AE16; continue; }
                pc = 0x54ADC3;
                continue;
            }
            0x54ADC3 => {
                let addo = 1;
                { let v = (self.m.r32(ecx.wrapping_add(0x2920)).wrapping_add(1)); self.m.w32(ecx.wrapping_add(0x2920), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x2920)); fl_b = addo;
                pc = 0x54ADEB;
                continue;
            }
            0x54ADCC => {
                fl_a = esi; fl_b = 5;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54AE16; continue; }
                pc = 0x54ADD1;
                continue;
            }
            0x54ADD1 => {
                edx = 1;
                let addo = edx;
                { let v = (self.m.r32(ecx.wrapping_add(0x291C)).wrapping_add(edx)); self.m.w32(ecx.wrapping_add(0x291C), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x291C)); fl_b = addo;
                fl_a = self.m.r32(ecx.wrapping_add(0x291C)); fl_b = 0x32;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54AE16; continue; }
                pc = 0x54ADE5;
                continue;
            }
            0x54ADE5 => {
                let addo = edx;
                { let v = (self.m.r32(ecx.wrapping_add(0x2920)).wrapping_add(edx)); self.m.w32(ecx.wrapping_add(0x2920), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x2920)); fl_b = addo;
                pc = 0x54ADEB;
                continue;
            }
            0x54ADEB => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0x2908)); fl_b = ebp;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ecx.wrapping_add(0x293C), (ebp));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ecx.wrapping_add(0xD4), (0x64));
                self.m.w32(ecx.wrapping_add(0x2928), (0xA));
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x54AE16 => {
                self.m.w32(ecx.wrapping_add(0x2908), (ebp));
                pc = 0x54AE1C;
                continue;
            }
            0x54AE1C => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0x2908)); fl_b = ebp;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x54AE50 => {
                eax = self.m.r32(esi.wrapping_add(0x3474));
                eax = self.m.r32(eax.wrapping_add(0x44));
                let addo = 0xFFFFFF9B;
                eax = eax.wrapping_add(0xFFFFFF9B);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x26;
                if fl_a > fl_b { pc = 0x54AE8B; continue; }
                pc = 0x54AE61;
                continue;
            }
            0x54AE61 => {
                ecx = (self.m.r8(eax.wrapping_add(0x54AE94)) as u32);
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x54AE8C));
                continue;
            }
            0x54AE6F => {
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54AE76);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54ac90(&mut r) { self.gen_bt.push(0x54AE76); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54AE50, 0x54AE76);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x54AE8B; continue; }
                pc = 0x54AE7A;
                continue;
            }
            0x54AE7A => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54AE80);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54ab00(&mut r) { self.gen_bt.push(0x54AE80); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54AE50, 0x54AE80);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54AE8B; continue; }
                pc = 0x54AE84;
                continue;
            }
            0x54AE84 => {
                ecx = esi;
                pc = 0x54AC90;
                continue;
            }
            0x54AE8B => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54aec0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54aec0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54AEC0, 0);
        let mut pc = 0x54AEC0u32;
        loop {
            match pc {
            0x54AEC0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ecx.wrapping_add(4));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(eax.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0xE8)) as u32)) & 0xFF); fl_b = (((edx & 0xFF)) & 0xFF);
                self.m.w32(eax.wrapping_add(0x293C), (edx));
                self.m.w32(eax.wrapping_add(0x2928), (0xA));
                if fl_a != fl_b { pc = 0x54AEFC; continue; }
                pc = 0x54AEE4;
                continue;
            }
            0x54AEE4 => {
                fl_a = esi; fl_b = 0x69;
                if fl_a != fl_b { pc = 0x54AEEF; continue; }
                pc = 0x54AEE9;
                continue;
            }
            0x54AEE9 => {
                self.m.w32(eax.wrapping_add(0x2924), (edx));
                pc = 0x54AEEF;
                continue;
            }
            0x54AEEF => {
                self.m.w32(eax.wrapping_add(0xD4), (esi));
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
            0x54AEFC => {
                self.m.w32(eax.wrapping_add(0xD8), (esi));
                self.m.w32(eax.wrapping_add(0xD4), (0x66));
                esi = self.m.r32(ecx);
                self.m.w32(eax.wrapping_add(0x28F8), (esi));
                esi = self.m.r32(ecx.wrapping_add(4));
                self.m.w32(eax.wrapping_add(0x28FC), (esi));
                esi = self.m.r32(ecx.wrapping_add(4));
                self.m.w32(eax.wrapping_add(0x2904), (esi));
                self.m.w32(eax.wrapping_add(0x2908), (edx));
                self.m.w32(eax.wrapping_add(0x291C), (edx));
                edx = (((self.m.r16(ecx) as u32) as u16 as i16 as i32) as u32);
                self.m.w32(eax.wrapping_add(0x2914), (edx));
                ecx = (((self.m.r16(ecx.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax.wrapping_add(0x2918), (ecx));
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

    /// WA 0x54af50 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54af50(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54AF50, 0);
        let mut pc = 0x54AF50u32;
        loop {
            match pc {
            0x54AF50 => {
                ecx = self.m.r32(eax.wrapping_add(0xD8));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = 0x69;
                self.m.w32(eax.wrapping_add(0xE0), (0x6F));
                self.m.w32(eax.wrapping_add(0x293C), (edx));
                self.m.w32(eax.wrapping_add(0x2928), (0xA));
                self.m.w32(eax.wrapping_add(0xD4), (ecx));
                if fl_a != fl_b { pc = 0x54AF83; continue; }
                pc = 0x54AF7D;
                continue;
            }
            0x54AF7D => {
                self.m.w32(eax.wrapping_add(0x2924), (edx));
                pc = 0x54AF83;
                continue;
            }
            0x54AF83 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54af90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54af90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54AF90, 0);
        let mut pc = 0x54AF90u32;
        loop {
            match pc {
            0x54AF90 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                ecx = self.m.r32(esi.wrapping_add(0xC8));
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = ecx;
                eax = eax.wrapping_mul(0x51C);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0xE0), (0));
                edi = self.m.r32(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x4620));
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x54AFC2; continue; }
                pc = 0x54AFBB;
                continue;
            }
            0x54AFBB => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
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
            0x54AFC2 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 0x15;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54AFCD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x54AFCD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54AF90, 0x54AFCD);
                ebx = esi.wrapping_add(0x29AC);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x3470), (eax));
                edx = self.m.r32(eax);
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 0x7D5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54AFED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54AFED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54AF90, 0x54AFED);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54AFBB; continue; }
                pc = 0x54AFF1;
                continue;
            }
            0x54AFF1 => {
                fl_a = self.m.r32(ebx); fl_b = 0;
                if fl_a != fl_b { pc = 0x54B0A6; continue; }
                pc = 0x54AFFA;
                continue;
            }
            0x54AFFA => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x14);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54B005);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x54B005); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54AF90, 0x54B005);
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(0xC));
                ecx = esi.wrapping_add(0x2D40);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54B01F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54B01F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54AF90, 0x54B01F);
                ecx = self.m.r32(esi.wrapping_add(0xC8));
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 2;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54B035);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x54B035); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54AF90, 0x54B035);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x3474), (eax));
                if fl_a == 0 { pc = 0x54AFBB; continue; }
                pc = 0x54B043;
                continue;
            }
            0x54B043 => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(0xC));
                ecx = esi.wrapping_add(0x30D4);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54B05D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54B05D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54AF90, 0x54B05D);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = esi.wrapping_add(0x28F4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0xC8));
                ecx = esi.wrapping_add(0x28F0);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x4628;
                edx = edx.wrapping_add(0x4628);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54B082);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_522700(&mut r) { self.gen_bt.push(0x54B082); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54AF90, 0x54B082);
                ecx = 0x64;
                fl_a = self.m.r32(esi.wrapping_add(0x30DC)); fl_b = ecx;
                if fl_a == fl_b { pc = 0x54AFBB; continue; }
                pc = 0x54B093;
                continue;
            }
            0x54B093 => {
                eax = self.m.r32(esi.wrapping_add(0x2928));
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x54B0AC; continue; }
                pc = 0x54B09D;
                continue;
            }
            0x54B09D => {
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x2928), (eax));
                pc = 0x54B0A6;
                continue;
            }
            0x54B0A6 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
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
            0x54B0AC => {
                eax = self.m.r32(esi.wrapping_add(0xD4));
                let addo = 0xFFFFFF9C;
                eax = eax.wrapping_add(0xFFFFFF9C);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x1A;
                if fl_a > fl_b { pc = 0x54B268; continue; }
                pc = 0x54B0BE;
                continue;
            }
            0x54B0BE => {
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x54B274));
                continue;
            }
            0x54B0C5 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54B0CC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_549050(&mut r) { self.gen_bt.push(0x54B0CC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54AF90, 0x54B0CC);
                eax = 1;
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
            0x54B0D5 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54B0DA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54ae50(&mut r) { self.gen_bt.push(0x54B0DA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54AF90, 0x54B0DA);
                eax = 1;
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
            0x54B0E3 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54B0EA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_549110(&mut r) { self.gen_bt.push(0x54B0EA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54AF90, 0x54B0EA);
                eax = 1;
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
            0x54B0F3 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54B0F8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54b890(&mut r) { self.gen_bt.push(0x54B0F8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54AF90, 0x54B0F8);
                eax = 1;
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
            0x54B101 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54B106);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54baa0(&mut r) { self.gen_bt.push(0x54B106); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54AF90, 0x54B106);
                eax = 1;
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
            0x54B10F => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54B114);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54bb90(&mut r) { self.gen_bt.push(0x54B114); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54AF90, 0x54B114);
                eax = 1;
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
            0x54B11D => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54B124);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54c880(&mut r) { self.gen_bt.push(0x54B124); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54AF90, 0x54B124);
                eax = 1;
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
            0x54B12D => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54B132);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54ca20(&mut r) { self.gen_bt.push(0x54B132); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54AF90, 0x54B132);
                eax = 1;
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
            0x54B13B => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54B140);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54cb00(&mut r) { self.gen_bt.push(0x54B140); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54AF90, 0x54B140);
                eax = 1;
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
            0x54B149 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54B150);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54cbf0(&mut r) { self.gen_bt.push(0x54B150); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54AF90, 0x54B150);
                eax = 1;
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
            0x54B159 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54B15E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54e880(&mut r) { self.gen_bt.push(0x54B15E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54AF90, 0x54B15E);
                eax = 1;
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
            0x54B167 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54B16C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54e8e0(&mut r) { self.gen_bt.push(0x54B16C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54AF90, 0x54B16C);
                eax = 1;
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
            0x54B175 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54B17C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54e9b0(&mut r) { self.gen_bt.push(0x54B17C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54AF90, 0x54B17C);
                eax = 1;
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
            0x54B185 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54B18A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54d3b0(&mut r) { self.gen_bt.push(0x54B18A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54AF90, 0x54B18A);
                eax = 1;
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
            0x54B193 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54B198);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54d410(&mut r) { self.gen_bt.push(0x54B198); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54AF90, 0x54B198);
                eax = 1;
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
            0x54B1A1 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54B1A8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54d4e0(&mut r) { self.gen_bt.push(0x54B1A8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54AF90, 0x54B1A8);
                eax = 1;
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
            0x54B1B1 => {
                self.m.w32(esi.wrapping_add(0xE0), (0x6E));
                self.m.w32(esi.wrapping_add(0xD4), (0x76));
                pc = 0x54B254;
                continue;
            }
            0x54B1CA => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54B1CF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54e440(&mut r) { self.gen_bt.push(0x54B1CF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54AF90, 0x54B1CF);
                eax = 1;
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
            0x54B1D8 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54B1DD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54e4e0(&mut r) { self.gen_bt.push(0x54B1DD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54AF90, 0x54B1DD);
                eax = 1;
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
            0x54B1E6 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54B1ED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54da40(&mut r) { self.gen_bt.push(0x54B1ED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54AF90, 0x54B1ED);
                eax = 1;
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
            0x54B1F6 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54B1FB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54dad0(&mut r) { self.gen_bt.push(0x54B1FB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54AF90, 0x54B1FB);
                eax = 1;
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
            0x54B204 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54B20B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54db70(&mut r) { self.gen_bt.push(0x54B20B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54AF90, 0x54B20B);
                eax = 1;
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
            0x54B214 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54B21B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_548e70(&mut r) { self.gen_bt.push(0x54B21B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54AF90, 0x54B21B);
                eax = 1;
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
            0x54B224 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54B22B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_548ab0(&mut r) { self.gen_bt.push(0x54B22B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54AF90, 0x54B22B);
                eax = 1;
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
            0x54B234 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54B23B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54af50(&mut r) { self.gen_bt.push(0x54B23B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54AF90, 0x54B23B);
                eax = 1;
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
            0x54B244 => {
                self.m.w32(esi.wrapping_add(0xE0), (ecx));
                self.m.w32(esi.wrapping_add(0xD4), (0x65));
                pc = 0x54B254;
                continue;
            }
            0x54B254 => {
                self.m.w32(esi.wrapping_add(0x2928), (0xA));
                self.m.w32(esi.wrapping_add(0x293C), (0));
                pc = 0x54B268;
                continue;
            }
            0x54B268 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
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

    /// WA 0x54b2e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54b2e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54B2E0, 0);
        let mut pc = 0x54B2E0u32;
        loop {
            match pc {
            0x54B2E0 => {
                fl_a = esp; fl_b = 0x410;
                esp = esp.wrapping_sub(0x410);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(edi.wrapping_add(0x3478));
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54B2F6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54af90(&mut r) { self.gen_bt.push(0x54B2F6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54B2E0, 0x54B2F6);
                fl_a = eax; fl_b = 0xFFFFFFFF;
                if fl_a == fl_b { pc = 0x54B687; continue; }
                pc = 0x54B2FF;
                continue;
            }
            0x54B2FF => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54B678; continue; }
                pc = 0x54B307;
                continue;
            }
            0x54B307 => {
                eax = self.m.r32(edi.wrapping_add(0xC8));
                edx = self.m.r32(edi.wrapping_add(0x2C));
                ecx = eax;
                ecx = ecx.wrapping_mul(0x51C);
                fl_a = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x4620)); fl_b = 0;
                ecx = ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x4620);
                if fl_a == fl_b { pc = 0x54B678; continue; }
                pc = 0x54B32D;
                continue;
            }
            0x54B32D => {
                edx = self.m.r32(edi.wrapping_add(0xE0));
                let addo = 3;
                edx = edx.wrapping_add(3);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = 0x74;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                if fl_a > fl_b { pc = 0x54B5B7; continue; }
                pc = 0x54B343;
                continue;
            }
            0x54B343 => {
                edx = (self.m.r8(edx.wrapping_add(0x54B6EC)) as u32);
                pc = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x54B694));
                continue;
            }
            0x54B351 => {
                eax = esp.wrapping_add(0x10);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x54B5AB;
                continue;
            }
            0x54B35D => {
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x54B5AB;
                continue;
            }
            0x54B369 => {
                edx = esp.wrapping_add(0x10);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x22; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x54B370;
                continue;
            }
            0x54B370 => {
                ecx = 4;
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54B37C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x54B37C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54B2E0, 0x54B37C);
                eax = esp.wrapping_add(0x10);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x24; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x54B5AB;
                continue;
            }
            0x54B388 => {
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x23; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x54B38F;
                continue;
            }
            0x54B38F => {
                ecx = 4;
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54B39B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x54B39B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54B2E0, 0x54B39B);
                edx = esp.wrapping_add(0x10);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x24; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x54B370;
                continue;
            }
            0x54B3A4 => {
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x25; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x54B5AB;
                continue;
            }
            0x54B3B0 => {
                edx = esp.wrapping_add(0x10);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x23; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x54B370;
                continue;
            }
            0x54B3B9 => {
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x22; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x54B38F;
                continue;
            }
            0x54B3C2 => {
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x28; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x54B5AB;
                continue;
            }
            0x54B3CE => {
                edx = esp.wrapping_add(0x10);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x22; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x54B5AB;
                continue;
            }
            0x54B3DA => {
                eax = esp.wrapping_add(0x10);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x23; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x54B5AB;
                continue;
            }
            0x54B3E6 => {
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x54B5AB;
                continue;
            }
            0x54B3F2 => {
                edx = esp.wrapping_add(0x10);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x21; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x54B5AB;
                continue;
            }
            0x54B3FE => {
                eax = esp.wrapping_add(0x10);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x26; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x54B5AB;
                continue;
            }
            0x54B40A => {
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x27; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x54B5AB;
                continue;
            }
            0x54B416 => {
                edx = esp.wrapping_add(0x10);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x26; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 4;
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54B429);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x54B429); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54B2E0, 0x54B429);
                eax = esp.wrapping_add(0x10);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x27; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x54B5AB;
                continue;
            }
            0x54B435 => {
                edx = self.m.r32(edi.wrapping_add(0x292C));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                ecx = self.m.r32(ecx);
                eax = esp.wrapping_add(0x10);
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                { let v = 0x2F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0xC;
                pc = 0x54B5B0;
                continue;
            }
            0x54B45D => {
                edx = self.m.r32(edi.wrapping_add(0x2950));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                ecx = self.m.r32(ecx);
                eax = esp.wrapping_add(0x10);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                self.m.w32(esp.wrapping_add(0x20), (1));
                { let v = 0x33; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x10;
                pc = 0x54B5B0;
                continue;
            }
            0x54B48A => {
                edx = self.m.r32(edi.wrapping_add(0x2950));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                ecx = self.m.r32(ecx);
                eax = esp.wrapping_add(0x10);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                { let v = 0x33; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x10;
                eax = esi;
                self.m.w32(esp.wrapping_add(0x20), (edx));
                self.m.w32(esp.wrapping_add(0x24), (1));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54B4B9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x54B4B9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54B2E0, 0x54B4B9);
                eax = self.m.r32(edi.wrapping_add(0xC8));
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                eax = eax.wrapping_mul(0x51C);
                edx = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4620));
                eax = self.m.r32(edi.wrapping_add(0x292C));
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                self.m.w32(esp.wrapping_add(0x18), (edx));
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                { let v = 0x2F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0xC;
                pc = 0x54B5B0;
                continue;
            }
            0x54B4F5 => {
                self.m.w32(esp.wrapping_add(0x10), (eax));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edi.wrapping_add(0x2950));
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 1;
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                { let v = 0x33; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx.wrapping_add(0xF);
                eax = esi;
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                self.m.w32(esp.wrapping_add(0x24), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54B523);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x54B523); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54B2E0, 0x54B523);
                eax = self.m.r32(edi.wrapping_add(0xC8));
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                eax = eax.wrapping_mul(0x51C);
                edx = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4620));
                eax = (eax & !0xFFFF) | (((self.m.r16(edi.wrapping_add(0x2930)) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0x14), (edx));
                edx = (edx & !0xFFFF) | (((self.m.r16(edi.wrapping_add(0x2934)) as u32)) & 0xFFFF);
                self.m.w16(esp.wrapping_add(0x18), ((eax & 0xFFFF)) as u16);
                self.m.w16(esp.wrapping_add(0x1A), ((edx & 0xFFFF)) as u16);
                fl_a = (((self.m.r8(ecx.wrapping_add(0x7E29)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x54B576; continue; }
                pc = 0x54B562;
                continue;
            }
            0x54B562 => {
                eax = esp.wrapping_add(0x10);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x20), (ebx));
                self.m.w32(esp.wrapping_add(0x24), (ebx));
                { let v = 0x32; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx.wrapping_add(0x13);
                pc = 0x54B5B0;
                continue;
            }
            0x54B576 => {
                eax = self.m.r32(edi.wrapping_add(0x2938));
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                ecx = self.m.r32(ecx.wrapping_add(0x24));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x103;
                eax = esp.wrapping_add(0x10);
                edx = (edx & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x32; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x14;
                self.m.w32(esp.wrapping_add(0x28), (edx));
                pc = 0x54B5B0;
                continue;
            }
            0x54B5A4 => {
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x43; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x54B5AB;
                continue;
            }
            0x54B5AB => {
                ecx = 4;
                pc = 0x54B5B0;
                continue;
            }
            0x54B5B0 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54B5B7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x54B5B7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54B2E0, 0x54B5B7);
                pc = 0x54B5B7;
                continue;
            }
            0x54B5B7 => {
                self.m.w32(edi.wrapping_add(0xE0), (0));
                fl_a = self.m.r32(esi.wrapping_add(0x18)); fl_b = 0;
                if fl_a == fl_b { pc = 0x54B678; continue; }
                pc = 0x54B5CB;
                continue;
            }
            0x54B5CB => {
                ebx = self.m.r32(esp.wrapping_add(0xC));
                pc = 0x54B5D0;
                continue;
            }
            0x54B5D0 => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54B62D; continue; }
                pc = 0x54B5D7;
                continue;
            }
            0x54B5D7 => {
                ebx = self.m.r32(eax);
                ebp = eax.wrapping_add(8);
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x54B62D; continue; }
                pc = 0x54B5E0;
                continue;
            }
            0x54B5E0 => {
                fl_a = ebx; fl_b = 0x40C;
                if fl_a > fl_b { pc = 0x54B62D; continue; }
                pc = 0x54B5E8;
                continue;
            }
            0x54B5E8 => {
                fl_a = ebx; fl_b = 4;
                ebx = ebx.wrapping_sub(4);
                if fl_a == fl_b { pc = 0x54B5FF; continue; }
                pc = 0x54B5ED;
                continue;
            }
            0x54B5ED => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp.wrapping_add(4);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54B5FC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x54B5FC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54B2E0, 0x54B5FC);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x54B5FF;
                continue;
            }
            0x54B5FF => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(ebp);
                self.m.w32(esp.wrapping_add(0xC), (ecx));
                if fl_a == 0 { pc = 0x54B62D; continue; }
                pc = 0x54B60D;
                continue;
            }
            0x54B60D => {
                eax = self.m.r32(eax.wrapping_add(4));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = ecx;
                self.m.w32(esi.wrapping_add(0x14), (eax));
                if fl_a != fl_b { pc = 0x54B624; continue; }
                pc = 0x54B619;
                continue;
            }
            0x54B619 => {
                self.m.w32(esi.wrapping_add(0x10), (ecx));
                self.m.w32(esi.wrapping_add(0xC), (ecx));
                self.m.w32(esi.wrapping_add(8), (ecx));
                pc = 0x54B629;
                continue;
            }
            0x54B624 => {
                fl_a = eax; fl_b = self.m.r32(esi);
                eax = eax.wrapping_sub(self.m.r32(esi));
                self.m.w32(esi.wrapping_add(0xC), (eax));
                pc = 0x54B629;
                continue;
            }
            0x54B629 => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(esi.wrapping_add(0x18)).wrapping_add(0xFFFFFFFF)); self.m.w32(esi.wrapping_add(0x18), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x18)); fl_b = addo;
                pc = 0x54B62D;
                continue;
            }
            0x54B62D => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x14);
                self.m.w32(edi.wrapping_add(0x3488), (0xFFFFFFFF));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54B642);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x54B642); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54B2E0, 0x54B642);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54B664; continue; }
                pc = 0x54B646;
                continue;
            }
            0x54B646 => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x10));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54B65B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54B65B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54B2E0, 0x54B65B);
                fl_a = self.m.r32(edi.wrapping_add(0x3488)); fl_b = 0;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54B66E; continue; }
                pc = 0x54B664;
                continue;
            }
            0x54B664 => {
                self.m.w32(edi.wrapping_add(0x3488), (0));
                pc = 0x54B66E;
                continue;
            }
            0x54B66E => {
                fl_a = self.m.r32(esi.wrapping_add(0x18)); fl_b = 0;
                if fl_a != fl_b { pc = 0x54B5D0; continue; }
                pc = 0x54B678;
                continue;
            }
            0x54B678 => {
                eax = 1;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x410;
                esp = esp.wrapping_add(0x410);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x54B687 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x410;
                esp = esp.wrapping_add(0x410);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54b770 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54b770(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54B770, 0);
        let mut pc = 0x54B770u32;
        loop {
            match pc {
            0x54B770 => {
                fl_a = self.m.r32(esp.wrapping_add(8)); fl_b = 2;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                if fl_a != fl_b { pc = 0x54B79C; continue; }
                pc = 0x54B77A;
                continue;
            }
            0x54B77A => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54B780);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_564760(&mut r) { self.gen_bt.push(0x54B780); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54B770, 0x54B780);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54B78D; continue; }
                pc = 0x54B784;
                continue;
            }
            0x54B784 => {
                fl_a = self.m.r32(esi.wrapping_add(0x3488)); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54B79C; continue; }
                pc = 0x54B78D;
                continue;
            }
            0x54B78D => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x54B79C; continue; }
                pc = 0x54B791;
                continue;
            }
            0x54B791 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(4));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54B79C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54B79C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54B770, 0x54B79C);
                pc = 0x54B79C;
                continue;
            }
            0x54B79C => {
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

    /// WA 0x54b7a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54b7a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54B7A0, 0);
        let mut pc = 0x54B7A0u32;
        loop {
            match pc {
            0x54B7A0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                ebx = 1;
                pc = 0x54B7B1;
                continue;
            }
            0x54B7B1 => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                self.m.w32(edi.wrapping_add(0x3484), (ebx));
                let addo = ebx;
                { let v = (self.m.r32(eax.wrapping_add(0x9890)).wrapping_add(ebx)); self.m.w32(eax.wrapping_add(0x9890), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x9890)); fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54B7C5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54b2e0(&mut r) { self.gen_bt.push(0x54B7C5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54B7A0, 0x54B7C5);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54B7CD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_564730(&mut r) { self.gen_bt.push(0x54B7CD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54B7A0, 0x54B7CD);
                eax = self.m.r32(edi.wrapping_add(0x2C));
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(eax.wrapping_add(0x9890)).wrapping_add(0xFFFFFFFF)); self.m.w32(eax.wrapping_add(0x9890), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x9890)); fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(edi.wrapping_add(0x3484), (0));
                if fl_a != 0 { pc = 0x54B7B1; continue; }
                pc = 0x54B7E5;
                continue;
            }
            0x54B7E5 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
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

    /// WA 0x54b7f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54b7f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54B7F0, 0);
        let mut pc = 0x54B7F0u32;
        loop {
            match pc {
            0x54B7F0 => {
                eax = self.m.r32(esi.wrapping_add(0x3474));
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ecx.wrapping_add(0x380));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(eax.wrapping_add(0x34));
                { let v = 0x24; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54B80B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x54B80B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54B7F0, 0x54B80B);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(eax, (0));
                if fl_a == 0 { pc = 0x54B81C; continue; }
                pc = 0x54B818;
                continue;
            }
            0x54B818 => {
                self.m.w32(eax, (ebx));
                pc = 0x54B81E;
                continue;
            }
            0x54B81C => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x54B81E;
                continue;
            }
            0x54B81E => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                edx = edx & 2;
                fl_a = edx; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x347C), (eax));
                eax = self.m.r32(esi.wrapping_add(0x3474));
                edx = self.m.r32(ecx.wrapping_add(0x528));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54B843);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb7b0(&mut r) { self.gen_bt.push(0x54B843); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54B7F0, 0x54B843);
                eax = self.m.r32(esi.wrapping_add(0x3474));
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x528));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = edi & 0xFFFFFFFD;
                fl_a = edi; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54B860);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb7b0(&mut r) { self.gen_bt.push(0x54B860); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54B7F0, 0x54B860);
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

    /// WA 0x54b870 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54b870(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54B870, 0);
        let mut pc = 0x54B870u32;
        loop {
            match pc {
            0x54B870 => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x54B878; continue; }
                pc = 0x54B874;
                continue;
            }
            0x54B874 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x54B878 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                ecx = (ecx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                eax = ecx;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54b890 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54b890(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54B890, 0);
        let mut pc = 0x54B890u32;
        loop {
            match pc {
            0x54B890 => {
                fl_a = esp; fl_b = 0x3B8;
                esp = esp.wrapping_sub(0x3B8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esi.wrapping_add(0x2950));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ebp = ebp.wrapping_mul(0x1D0);
                let addo = self.m.r32(eax.wrapping_add(0x510));
                ebp = ebp.wrapping_add(self.m.r32(eax.wrapping_add(0x510)));
                fl_a = ebp; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esi.wrapping_add(0x2948));
                edi = edi.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                edi = edi.wrapping_add(0x3C6EF35F);
                fl_a = edi; fl_b = addo;
                ecx = edi;
                fl_c = (ecx >> (8 - 1)) & 1;
                ecx = (ecx >> (8 & 31));
                fl_a = ecx; fl_b = 0;
                ecx = ecx & 0xFFFF;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = 0x8000;
                ecx = ecx.wrapping_sub(0x8000);
                ebx = 0x64;
                fl_a = ebx; fl_b = self.m.r32(esi.wrapping_add(0xD0));
                ebx = ebx.wrapping_sub(self.m.r32(esi.wrapping_add(0xD0)));
                eax = 0x51EB851F;
                ecx = ecx.wrapping_mul(ebx);
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (8 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (8 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ecx = edx;
                fl_c = (ecx >> (31 - 1)) & 1;
                ecx = (ecx >> (0x1F & 31));
                fl_a = ecx; fl_b = 0;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                let addo = ecx;
                { let v = (self.m.r32(esi.wrapping_add(0x2998)).wrapping_add(ecx)); self.m.w32(esi.wrapping_add(0x2998), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x2998)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x2998));
                fl_c = ((eax as u64) >> (32 - 7)) as u32 & 1;
                eax = eax.wrapping_shl(7 & 31);
                fl_a = eax; fl_b = 0;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 0x7F;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (7 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (7 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x2948), (edi));
                if (fl_a as i32) >= 0 { pc = 0x54B91A; continue; }
                pc = 0x54B916;
                continue;
            }
            0x54B916 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x54B926;
                continue;
            }
            0x54B91A => {
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54B926; continue; }
                pc = 0x54B921;
                continue;
            }
            0x54B921 => {
                eax = 0x10000;
                pc = 0x54B926;
                continue;
            }
            0x54B926 => {
                edi = edi.wrapping_mul(0x19660D);
                self.m.w32(esi.wrapping_add(0x2998), (eax));
                eax = edi.wrapping_add(0x3C6EF35F);
                self.m.w32(esi.wrapping_add(0x2948), (eax));
                fl_c = (eax >> (8 - 1)) & 1;
                eax = (eax >> (8 & 31));
                fl_a = eax; fl_b = 0;
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x8000;
                eax = eax.wrapping_sub(0x8000);
                eax = eax.wrapping_mul(ebx);
                ecx = eax;
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (8 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (8 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x299C)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x299C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x299C)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x299C));
                fl_a = eax; fl_b = 0x1999;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54B97B; continue; }
                pc = 0x54B974;
                continue;
            }
            0x54B974 => {
                eax = 0x1999;
                pc = 0x54B987;
                continue;
            }
            0x54B97B => {
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54B987; continue; }
                pc = 0x54B982;
                continue;
            }
            0x54B982 => {
                eax = 0x10000;
                pc = 0x54B987;
                continue;
            }
            0x54B987 => {
                { let v = 0x369; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x299C), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54B998);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x54B998); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54B890, 0x54B998);
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                ecx = 0x369;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ecx = self.m.r32(esi.wrapping_add(0x3470));
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x299C), (eax));
                eax = esp.wrapping_add(0x2C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0xC));
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54B9CE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54B9CE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54B890, 0x54B9CE);
                eax = esp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x1C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x30);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x24);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x20);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x38);
                edx = esp.wrapping_add(0x40);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54B9FA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565c10(&mut r) { self.gen_bt.push(0x54B9FA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54B890, 0x54B9FA);
                edi = self.m.r32(esp.wrapping_add(0xC));
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x54BA3E; continue; }
                pc = 0x54BA02;
                continue;
            }
            0x54BA02 => {
                ecx = self.m.r32(esi.wrapping_add(0x2974));
                let addo = 0x19;
                ecx = ecx.wrapping_add(0x19);
                fl_a = ecx; fl_b = addo;
                eax = 0x51EB851F;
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
                fl_a = eax; fl_b = 1;
                self.m.w32(esi.wrapping_add(0x292C), (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54BA2E; continue; }
                pc = 0x54BA27;
                continue;
            }
            0x54BA27 => {
                eax = 1;
                pc = 0x54BA38;
                continue;
            }
            0x54BA2E => {
                fl_a = eax; fl_b = 5;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54BA38; continue; }
                pc = 0x54BA33;
                continue;
            }
            0x54BA33 => {
                eax = 5;
                pc = 0x54BA38;
                continue;
            }
            0x54BA38 => {
                self.m.w32(esi.wrapping_add(0x292C), (eax));
                pc = 0x54BA3E;
                continue;
            }
            0x54BA3E => {
                eax = self.m.r32(esp.wrapping_add(0x3C));
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x2950));
                if fl_a != fl_b { pc = 0x54BA5A; continue; }
                pc = 0x54BA4A;
                continue;
            }
            0x54BA4A => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x54BA6A; continue; }
                pc = 0x54BA4E;
                continue;
            }
            0x54BA4E => {
                self.m.w32(esi.wrapping_add(0xE0), (0x6B));
                pc = 0x54BA6A;
                continue;
            }
            0x54BA5A => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi & edi; fl_b = 0;
                ecx = (ecx & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                let addo = 0x6C;
                ecx = ecx.wrapping_add(0x6C);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esi.wrapping_add(0xE0), (ecx));
                pc = 0x54BA6A;
                continue;
            }
            0x54BA6A => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0x293C), (0));
                self.m.w32(esi.wrapping_add(0x2928), (0xA));
                self.m.w32(esi.wrapping_add(0xD4), (0x68));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x3B8;
                esp = esp.wrapping_add(0x3B8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54baa0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54baa0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54BAA0, 0);
        let mut pc = 0x54BAA0u32;
        loop {
            match pc {
            0x54BAA0 => {
                ecx = self.m.r32(esi.wrapping_add(0x3474));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0xC));
                fl_a = esp; fl_b = 0x394;
                esp = esp.wrapping_sub(0x394);
                edx = esp;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54BAC1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54BAC1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54BAA0, 0x54BAC1);
                ecx = self.m.r32(esi.wrapping_add(0x3474));
                eax = self.m.r32(ecx.wrapping_add(0x44));
                let addo = 0xFFFFFF9B;
                eax = eax.wrapping_add(0xFFFFFF9B);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x26;
                if fl_a > fl_b { pc = 0x54BB4E; continue; }
                pc = 0x54BAD2;
                continue;
            }
            0x54BAD2 => {
                edx = (self.m.r8(eax.wrapping_add(0x54BB60)) as u32);
                pc = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x54BB58));
                continue;
            }
            0x54BAE0 => {
                eax = self.m.r32(esi.wrapping_add(0x29A4));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = edx;
                if fl_a == fl_b { pc = 0x54BB09; continue; }
                pc = 0x54BAEC;
                continue;
            }
            0x54BAEC => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = edx;
                ecx = (ecx & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                self.m.w32(esi.wrapping_add(0x29A4), (edx));
                let addo = 0x66;
                ecx = ecx.wrapping_add(0x66);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esi.wrapping_add(0xE0), (ecx));
                let addo = 0x394;
                esp = esp.wrapping_add(0x394);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x54BB09 => {
                eax = self.m.r32(esi.wrapping_add(0x2998));
                ecx = self.m.r32(esp.wrapping_add(0xC));
                fl_a = eax; fl_b = ecx;
                if fl_a == fl_b { pc = 0x54BB2E; continue; }
                pc = 0x54BB17;
                continue;
            }
            0x54BB17 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = ecx;
                edx = (edx & !0xFF) | ((((fl_a as i32) < (fl_b as i32)) as u32) & 0xFF);
                let addo = 0x70;
                edx = edx.wrapping_add(0x70);
                fl_a = edx; fl_b = addo;
                self.m.w32(esi.wrapping_add(0xE0), (edx));
                let addo = 0x394;
                esp = esp.wrapping_add(0x394);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x54BB2E => {
                self.m.w32(esi.wrapping_add(0x293C), (edx));
                self.m.w32(esi.wrapping_add(0x2928), (0xA));
                self.m.w32(esi.wrapping_add(0x2924), (edx));
                self.m.w32(esi.wrapping_add(0xD4), (0x69));
                pc = 0x54BB4E;
                continue;
            }
            0x54BB4E => {
                let addo = 0x394;
                esp = esp.wrapping_add(0x394);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54bb90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54bb90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54BB90, 0);
        let mut pc = 0x54BB90u32;
        loop {
            match pc {
            0x54BB90 => {
                ecx = self.m.r32(esi.wrapping_add(0x3474));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0xC));
                fl_a = esp; fl_b = 0x394;
                esp = esp.wrapping_sub(0x394);
                edx = esp;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54BBB1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54BBB1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54BB90, 0x54BBB1);
                eax = self.m.r32(esp.wrapping_add(8));
                fl_a = eax; fl_b = 0x67;
                eax = eax.wrapping_sub(0x67);
                if fl_a == fl_b { pc = 0x54BC10; continue; }
                pc = 0x54BBBA;
                continue;
            }
            0x54BBBA => {
                ecx = 0;
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                eax = ecx.wrapping_add(0xA);
                if fl_a == fl_b { pc = 0x54BBDD; continue; }
                pc = 0x54BBC7;
                continue;
            }
            0x54BBC7 => {
                self.m.w32(esi.wrapping_add(0x293C), (ecx));
                self.m.w32(esi.wrapping_add(0x2928), (eax));
                self.m.w32(esi.wrapping_add(0xD4), (0x64));
                pc = 0x54BBDD;
                continue;
            }
            0x54BBDD => {
                edx = self.m.r32(esp.wrapping_add(0x10));
                fl_a = edx; fl_b = self.m.r32(esi.wrapping_add(0x299C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x54BC1A; continue; }
                pc = 0x54BBE9;
                continue;
            }
            0x54BBE9 => {
                self.m.w32(esi.wrapping_add(0xE0), (0x69));
                self.m.w32(esi.wrapping_add(0x293C), (ecx));
                self.m.w32(esi.wrapping_add(0x2928), (eax));
                self.m.w32(esi.wrapping_add(0xD4), (0x6A));
                let addo = 0x394;
                esp = esp.wrapping_add(0x394);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x54BC10 => {
                self.m.w32(esi.wrapping_add(0xE0), (0x68));
                pc = 0x54BC1A;
                continue;
            }
            0x54BC1A => {
                let addo = 0x394;
                esp = esp.wrapping_add(0x394);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54bc30 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54bc30(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54BC30, 0);
        let mut pc = 0x54BC30u32;
        loop {
            match pc {
            0x54BC30 => {
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x24));
                ecx = self.m.r32(ebx);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x24));
                eax = self.m.r32(ebp);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0xC), (eax));
                eax = self.m.r32(edx.wrapping_add(0x2C));
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                edx = self.m.r32(eax.wrapping_add(0x5C4));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54BC5C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54BC5C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54BC30, 0x54BC5C);
                esi = self.m.r32(esp.wrapping_add(0x34));
                ecx = eax;
                eax = 0x2AAAAAAB;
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
                { let v = 0x369; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi, (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54BC80);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x54BC80); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54BC30, 0x54BC80);
                edi = self.m.r32(esp.wrapping_add(0x14));
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                ecx = 0x369;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                self.m.w32(esi, (eax));
                esi = self.m.r32(esp.wrapping_add(0x10));
                fl_a = 0; fl_b = edi;
                edi = 0u32.wrapping_sub(edi);
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54BCA5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_575730(&mut r) { self.gen_bt.push(0x54BCA5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54BC30, 0x54BCA5);
                fl_a = eax; fl_b = 0x8000;
                ecx = self.m.r32(esp.wrapping_add(0x38));
                edx = self.m.r32(esp.wrapping_add(0x3C));
                self.m.w32(ecx, (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x54BCC7; continue; }
                pc = 0x54BCB6;
                continue;
            }
            0x54BCB6 => {
                eax = eax.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x10000);
                self.m.w32(edx, (0xFFFFFFFF));
                self.m.w32(ecx, (eax));
                pc = 0x54BCD8;
                continue;
            }
            0x54BCC7 => {
                self.m.w32(edx, (1));
                edx = 0x8000;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                self.m.w32(ecx, (edx));
                pc = 0x54BCD8;
                continue;
            }
            0x54BCD8 => {
                eax = self.m.r32(ecx);
                fl_c = ((eax as u64) >> (32 - 7)) as u32 & 1;
                eax = eax.wrapping_shl(7 & 31);
                fl_a = eax; fl_b = 0;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 0x7F;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (7 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (7 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x54BCF2; continue; }
                pc = 0x54BCEE;
                continue;
            }
            0x54BCEE => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x54BCFE;
                continue;
            }
            0x54BCF2 => {
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54BCFE; continue; }
                pc = 0x54BCF9;
                continue;
            }
            0x54BCF9 => {
                eax = 0x10000;
                pc = 0x54BCFE;
                continue;
            }
            0x54BCFE => {
                edx = self.m.r32(esp.wrapping_add(0x3C));
                fl_a = self.m.r32(edx); fl_b = 0;
                self.m.w32(ecx, (eax));
                ecx = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54BD12; continue; }
                pc = 0x54BD0B;
                continue;
            }
            0x54BD0B => {
                ecx = 0x20000;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                pc = 0x54BD12;
                continue;
            }
            0x54BD12 => {
                eax = ecx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                ecx = eax;
                fl_c = (((ecx as i32) >> (1 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (1 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                eax = ecx;
                fl_c = (((eax as i32) >> (6 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (6 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                eax = eax & 0x3FF;
                fl_a = eax; fl_b = 0;
                esi = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x6A1860));
                eax = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x6A1864));
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                edx = ecx;
                edx = edx & 0x3F;
                fl_a = edx; fl_b = 0;
                fl_c = ((edx as u64) >> (32 - 10)) as u32 & 1;
                edx = edx.wrapping_shl(0xA & 31);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edi = eax.wrapping_add(esi.wrapping_mul(1));
                edx = ecx;
                fl_c = (((ecx as i32) >> (6 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (6 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                ecx = ecx & 0x3FF;
                fl_a = ecx; fl_b = 0;
                esi = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1C60));
                eax = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1C64));
                edx = edx & 0x3F;
                fl_a = edx; fl_b = 0;
                let addo = 0x100;
                ecx = ecx.wrapping_add(0x100);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                fl_c = ((edx as u64) >> (32 - 10)) as u32 & 1;
                edx = edx.wrapping_shl(0xA & 31);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebx, (eax));
                eax = self.m.r32(esp.wrapping_add(0x20));
                eax = self.m.r32(eax.wrapping_add(0x34));
                let addo = 0xFFFFFFFD;
                eax = eax.wrapping_add(0xFFFFFFFD);
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = eax; fl_b = 9;
                self.m.w32(ebp, (edi));
                if fl_a > fl_b { pc = 0x54BDC1; continue; }
                pc = 0x54BD8F;
                continue;
            }
            0x54BD8F => {
                ecx = (self.m.r8(eax.wrapping_add(0x54BE08)) as u32);
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x54BE00));
                continue;
            }
            0x54BD9D => {
                eax = self.m.r32(esp.wrapping_add(0x24));
                edx = edi.wrapping_mul(8);
                fl_a = edx; fl_b = edi;
                edx = edx.wrapping_sub(edi);
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                { let v = (self.m.r32(eax).wrapping_add(edx)); self.m.w32(eax, v); }
                fl_a = self.m.r32(eax); fl_b = addo;
                eax = self.m.r32(ebx);
                ecx = eax.wrapping_mul(8);
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = self.m.r32(esp.wrapping_add(0x28));
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                let addo = ecx;
                { let v = (self.m.r32(eax).wrapping_add(ecx)); self.m.w32(eax, v); }
                fl_a = self.m.r32(eax); fl_b = addo;
                pc = 0x54BDC1;
                continue;
            }
            0x54BDC1 => {
                edx = self.m.r32(esp.wrapping_add(0x34));
                ecx = self.m.r32(edx);
                eax = edi;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebp, (eax));
                eax = self.m.r32(ebx);
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                ecx = eax.wrapping_add(eax.wrapping_mul(2));
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebx, (ecx));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x24);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54be20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54be20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54BE20, 0);
        let mut pc = 0x54BE20u32;
        loop {
            match pc {
            0x54BE20 => {
                fl_a = esp; fl_b = 0x1C;
                esp = esp.wrapping_sub(0x1C);
                ecx = self.m.r32(esp.wrapping_add(0x20));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ecx);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(eax.wrapping_add(0x347C));
                eax = self.m.r32(esp.wrapping_add(0x34));
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = eax;
                eax = self.m.r32(esp.wrapping_add(0x38));
                ecx = ecx ^ edx;
                fl_a = ecx; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x34));
                ebp = self.m.r32(edi);
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                eax = 0x2AAAAAAB;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ecx = edx;
                fl_c = (ecx >> (31 - 1)) & 1;
                ecx = (ecx >> (0x1F & 31));
                fl_a = ecx; fl_b = 0;
                edi = edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(1);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi; fl_b = eax;
                self.m.w32(esp.wrapping_add(0x20), (ebx));
                self.m.w32(esp.wrapping_add(0x24), (ebp));
                self.m.w32(esp.wrapping_add(0x1C), (edi));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x54BFA8; continue; }
                pc = 0x54BE80;
                continue;
            }
            0x54BE80 => {
                self.m.w32(esp.wrapping_add(0x14), (eax));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                eax = self.m.r32(esp.wrapping_add(0x3C));
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                self.m.w32(esp.wrapping_add(0x28), (eax));
                eax = self.m.r32(esp.wrapping_add(0x38));
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                self.m.w32(esp.wrapping_add(0x38), (eax));
                pc = 0x54BEAC;
                continue;
            }
            0x54BEA0 => {
                ebx = self.m.r32(esp.wrapping_add(0x20));
                ebp = self.m.r32(esp.wrapping_add(0x24));
                edi = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x54BEAC;
                continue;
            }
            0x54BEAC => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = edi as i32 as i64; if d == 0 { return Err(Gap::Insn(0x54BEB1)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                edx = self.m.r32(esp.wrapping_add(0x30));
                ecx = eax.wrapping_add(ebx.wrapping_mul(1));
                eax = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(edx, (ecx));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = edi as i32 as i64; if d == 0 { return Err(Gap::Insn(0x54BEC1)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                edx = self.m.r32(esp.wrapping_add(0x34));
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                ebx = ecx;
                ecx = self.m.r32(esi);
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
                self.m.w32(edx, (eax));
                edx = self.m.r32(ecx);
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                edi = eax;
                ebp = edi.wrapping_sub(4);
                eax = ebx.wrapping_sub(4);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x10));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54BEE6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54BEE6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54BE20, 0x54BEE6);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x54BFB4; continue; }
                pc = 0x54BEEE;
                continue;
            }
            0x54BEEE => {
                ecx = self.m.r32(esi);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x10));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54BEF9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54BEF9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54BE20, 0x54BEF9);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x54BFB4; continue; }
                pc = 0x54BF01;
                continue;
            }
            0x54BF01 => {
                ecx = self.m.r32(esi);
                edx = self.m.r32(ecx);
                eax = ebx.wrapping_add(4);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x40), (eax));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x10));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54BF13);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54BF13); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54BE20, 0x54BF13);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x54BFB4; continue; }
                pc = 0x54BF1B;
                continue;
            }
            0x54BF1B => {
                ecx = self.m.r32(esi);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = ebx.wrapping_sub(4);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54BF29);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54BF29); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54BE20, 0x54BF29);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x54BFB4; continue; }
                pc = 0x54BF31;
                continue;
            }
            0x54BF31 => {
                ecx = self.m.r32(esi);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54BF3C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54BF3C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54BE20, 0x54BF3C);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x54BFB4; continue; }
                pc = 0x54BF40;
                continue;
            }
            0x54BF40 => {
                ecx = self.m.r32(esi);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54BF4B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54BF4B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54BE20, 0x54BF4B);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x54BFB4; continue; }
                pc = 0x54BF4F;
                continue;
            }
            0x54BF4F => {
                ecx = self.m.r32(esi);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x10));
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54BF5D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54BF5D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54BE20, 0x54BF5D);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x54BFB4; continue; }
                pc = 0x54BF61;
                continue;
            }
            0x54BF61 => {
                ecx = self.m.r32(esi);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54BF6C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54BF6C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54BE20, 0x54BF6C);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x54BFB4; continue; }
                pc = 0x54BF70;
                continue;
            }
            0x54BF70 => {
                ecx = self.m.r32(esi);
                edx = self.m.r32(ecx);
                eax = self.m.r32(esp.wrapping_add(0x3C));
                edx = self.m.r32(edx.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54BF7F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54BF7F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54BE20, 0x54BF7F);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x54BFB4; continue; }
                pc = 0x54BF83;
                continue;
            }
            0x54BF83 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                ecx = self.m.r32(esp.wrapping_add(0x38));
                edx = self.m.r32(esp.wrapping_add(0x28));
                let addo = ecx;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_add(ecx)); self.m.w32(esp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = addo;
                let addo = edx;
                { let v = (self.m.r32(esp.wrapping_add(0x14)).wrapping_add(edx)); self.m.w32(esp.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = addo;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54BEA0; continue; }
                pc = 0x54BFA8;
                continue;
            }
            0x54BFA8 => {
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
                let addo = 0x1C;
                esp = esp.wrapping_add(0x1C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x54BFB4 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x1C;
                esp = esp.wrapping_add(0x1C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54bfd0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54bfd0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54BFD0, 0);
        let mut pc = 0x54BFD0u32;
        loop {
            match pc {
            0x54BFD0 => {
                fl_a = esp; fl_b = 0x30;
                esp = esp.wrapping_sub(0x30);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x38));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x5C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x44));
                edi = edi.wrapping_mul(0x1D0);
                let addo = self.m.r32(eax.wrapping_add(0x510));
                edi = edi.wrapping_add(self.m.r32(eax.wrapping_add(0x510)));
                fl_a = edi; fl_b = addo;
                eax = ebp.wrapping_add(1);
                eax = eax.wrapping_mul(ebp);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                ecx = eax;
                eax = self.m.r32(esp.wrapping_add(0x50));
                fl_c = (((ecx as i32) >> (1 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (1 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                edx = ecx;
                ecx = ecx.wrapping_mul(self.m.r32(esp.wrapping_add(0x5C)));
                edx = edx.wrapping_mul(self.m.r32(esp.wrapping_add(0x58)));
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x48));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x48)));
                self.m.w32(esp.wrapping_add(0x20), (0));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ebp as i32 as i64; if d == 0 { return Err(Gap::Insn(0x54C01D)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                self.m.w32(esp.wrapping_add(0x30), (edi));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                eax = self.m.r32(esp.wrapping_add(0x54));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x4C));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x4C)));
                ecx = esp.wrapping_add(0x38);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ebp as i32 as i64; if d == 0 { return Err(Gap::Insn(0x54C036)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                edx = esp.wrapping_add(0x24);
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = esp.wrapping_add(0x34);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x20);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x60);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x60);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54C063);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54bc30(&mut r) { self.gen_bt.push(0x54C063); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54BFD0, 0x54C063);
                ecx = self.m.r32(esp.wrapping_add(0x24));
                let addo = 0xFFFFE667;
                ecx = ecx.wrapping_add(0xFFFFE667);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 0xE667;
                if fl_a > fl_b { pc = 0x54C099; continue; }
                pc = 0x54C075;
                continue;
            }
            0x54C075 => {
                edx = self.m.r32(esp.wrapping_add(0x48));
                eax = self.m.r32(esp.wrapping_add(0x4C));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                edi = 0;
                fl_a = 0; fl_b = 0;
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x60)); fl_b = ecx;
                self.m.w32(esp.wrapping_add(0x18), (edx));
                edx = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                eax = self.m.r32(esp.wrapping_add(0x10));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54C0B8; continue; }
                pc = 0x54C099;
                continue;
            }
            0x54C099 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x30;
                esp = esp.wrapping_add(0x30);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x34);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x54C0B0 => {
                edx = self.m.r32(esp.wrapping_add(0x2C));
                eax = self.m.r32(esp.wrapping_add(0x28));
                pc = 0x54C0B8;
                continue;
            }
            0x54C0B8 => {
                fl_a = self.m.r32(esp.wrapping_add(0x20)); fl_b = 0;
                if fl_a != fl_b { pc = 0x54C159; continue; }
                pc = 0x54C0C3;
                continue;
            }
            0x54C0C3 => {
                let addo = self.m.r32(esp.wrapping_add(0x5C));
                edx = edx.wrapping_add(self.m.r32(esp.wrapping_add(0x5C)));
                fl_a = edx; fl_b = addo;
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                let addo = self.m.r32(esp.wrapping_add(0x58));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x58)));
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x2C), (edx));
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x1C));
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x24);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x24);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54C0F2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54be20(&mut r) { self.gen_bt.push(0x54C0F2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54BFD0, 0x54C0F2);
                ecx = self.m.r32(esp.wrapping_add(0x18));
                edi = self.m.r32(esp.wrapping_add(0x1C));
                self.m.w32(esp.wrapping_add(0x20), (eax));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                fl_c = (((edi as i32) >> (16 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (0x10 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0x777C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x54C115; continue; }
                pc = 0x54C110;
                continue;
            }
            0x54C110 => {
                fl_a = edi; fl_b = 8;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54C099; continue; }
                pc = 0x54C115;
                continue;
            }
            0x54C115 => {
                edx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(0xD94B)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x54C14C; continue; }
                pc = 0x54C121;
                continue;
            }
            0x54C121 => {
                fl_a = ecx; fl_b = 8;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54C099; continue; }
                pc = 0x54C12A;
                continue;
            }
            0x54C12A => {
                edx = self.m.r32(eax.wrapping_add(0x77C0));
                fl_a = edx; fl_b = 8;
                edx = edx.wrapping_sub(8);
                fl_a = ecx; fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54C099; continue; }
                pc = 0x54C13B;
                continue;
            }
            0x54C13B => {
                eax = self.m.r32(eax.wrapping_add(0x77C4));
                fl_a = eax; fl_b = 8;
                eax = eax.wrapping_sub(8);
                fl_a = edi; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54C099; continue; }
                pc = 0x54C14C;
                continue;
            }
            0x54C14C => {
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = ebp; fl_b = self.m.r32(esp.wrapping_add(0x60));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54C0B0; continue; }
                pc = 0x54C159;
                continue;
            }
            0x54C159 => {
                fl_a = ebp & ebp; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x54C099; continue; }
                pc = 0x54C161;
                continue;
            }
            0x54C161 => {
                fl_a = self.m.r32(esp.wrapping_add(0x20)); fl_b = 0;
                if fl_a != fl_b { pc = 0x54C173; continue; }
                pc = 0x54C168;
                continue;
            }
            0x54C168 => {
                fl_a = self.m.r32(esp.wrapping_add(0x6C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x54C099; continue; }
                pc = 0x54C173;
                continue;
            }
            0x54C173 => {
                edx = self.m.r32(esp.wrapping_add(0x10));
                edx = edx.wrapping_mul(ebp);
                let addo = self.m.r32(esp.wrapping_add(0x48));
                edx = edx.wrapping_add(self.m.r32(esp.wrapping_add(0x48)));
                fl_a = edx; fl_b = addo;
                eax = ecx;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebx = eax;
                ebx = ebx ^ edx;
                fl_a = ebx; fl_b = 0;
                fl_a = ebx; fl_b = edx;
                ebx = ebx.wrapping_sub(edx);
                edx = self.m.r32(esp.wrapping_add(0x14));
                edx = edx.wrapping_mul(ebp);
                let addo = self.m.r32(esp.wrapping_add(0x4C));
                edx = edx.wrapping_add(self.m.r32(esp.wrapping_add(0x4C)));
                fl_a = edx; fl_b = addo;
                eax = edi;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ebp as i32 as i64; if d == 0 { return Err(Gap::Insn(0x54C1A6)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                self.m.w32(esi.wrapping_add(0x28), (ebp));
                ebp = self.m.r32(esp.wrapping_add(0x64));
                fl_c = ((edi as u64) >> (32 - 16)) as u32 & 1;
                edi = edi.wrapping_shl(0x10 & 31);
                fl_a = edi; fl_b = 0;
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x3C), (ecx));
                self.m.w32(esi.wrapping_add(0xC), (0));
                self.m.w32(esi.wrapping_add(0x10), (0));
                self.m.w32(esi.wrapping_add(0x18), (3));
                self.m.w32(esi.wrapping_add(0x40), (edi));
                self.m.w32(esi.wrapping_add(0x5C), (0xFFFFFFFF));
                self.m.w32(esi.wrapping_add(0x1C), (ebp));
                ebx = eax;
                fl_c = ((ebx as u64) >> (32 - 16)) as u32 & 1;
                ebx = ebx.wrapping_shl(0x10 & 31);
                fl_a = ebx; fl_b = 0;
                eax = 0x88888889;
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                let addo = ebx;
                edx = edx.wrapping_add(ebx);
                fl_a = edx; fl_b = addo;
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
                self.m.w32(esi.wrapping_add(0x54), (eax));
                eax = self.m.r32(esp.wrapping_add(0x60));
                edx = self.m.r32(esp.wrapping_add(0x30));
                self.m.w32(esi.wrapping_add(0x24), (eax));
                eax = self.m.r32(esp.wrapping_add(0x48));
                self.m.w32(esi.wrapping_add(0x2C), (eax));
                eax = self.m.r32(esp.wrapping_add(0x4C));
                self.m.w32(esi.wrapping_add(0x30), (eax));
                eax = self.m.r32(esp.wrapping_add(0x50));
                self.m.w32(esi.wrapping_add(0x34), (eax));
                eax = self.m.r32(esp.wrapping_add(0x54));
                self.m.w32(esi.wrapping_add(0x38), (eax));
                eax = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(esi.wrapping_add(0x44), (eax));
                eax = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(esi.wrapping_add(0x48), (eax));
                eax = self.m.r32(esp.wrapping_add(0x24));
                self.m.w32(esi.wrapping_add(0x50), (eax));
                eax = self.m.r32(esp.wrapping_add(0x34));
                self.m.w32(esi.wrapping_add(8), (edx));
                edx = self.m.r32(esp.wrapping_add(0x44));
                self.m.w32(esi.wrapping_add(0x58), (eax));
                eax = self.m.r32(esp.wrapping_add(0x38));
                ebx = esi.wrapping_add(0x10);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(4), (edx));
                edx = esi.wrapping_add(0xC);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x4C), (eax));
                eax = self.m.r32(esp.wrapping_add(0x70));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x58));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x20), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54C268);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54a130(&mut r) { self.gen_bt.push(0x54C268); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54BFD0, 0x54C268);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x30;
                esp = esp.wrapping_add(0x30);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x34);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

}
