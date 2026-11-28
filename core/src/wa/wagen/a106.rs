//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x41ae40 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_41ae40(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x41AE40, 0);
        let mut pc = 0x41AE40u32;
        loop {
            match pc {
            0x41AE40 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ecx;
                eax = self.m.r32(ebx);
                ebp = self.m.r32(eax.wrapping_sub(0xC));
                ecx = self.m.r32(esp.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x14));
                fl_a = edi; fl_b = eax;
                edi = edi.wrapping_sub(eax);
                edx = 1;
                fl_a = edx; fl_b = self.m.r32(eax.wrapping_sub(4));
                edx = edx.wrapping_sub(self.m.r32(eax.wrapping_sub(4)));
                eax = self.m.r32(eax.wrapping_sub(8));
                esi = ecx.wrapping_add(ebp.wrapping_mul(1));
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                edx = edx | eax;
                fl_a = edx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x41AE75; continue; }
                pc = 0x41AE69;
                continue;
            }
            0x41AE69 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x41AE71);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401f40(&mut r) { self.gen_bt.push(0x41AE71); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x41AE40, 0x41AE71);
                ecx = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x41AE75;
                continue;
            }
            0x41AE75 => {
                fl_a = edi; fl_b = ebp;
                eax = self.m.r32(ebx);
                if fl_a > fl_b { pc = 0x41AE82; continue; }
                pc = 0x41AE7B;
                continue;
            }
            0x41AE7B => {
                edx = eax.wrapping_add(edi.wrapping_mul(1));
                self.m.w32(esp.wrapping_add(0x14), (edx));
                pc = 0x41AE82;
                continue;
            }
            0x41AE82 => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x41AE91);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1184(&mut r) { self.gen_bt.push(0x41AE91); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x41AE40, 0x41AE91);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x41AEAF; continue; }
                pc = 0x41AE98;
                continue;
            }
            0x41AE98 => {
                eax = self.m.r32(ebx);
                fl_a = esi; fl_b = self.m.r32(eax.wrapping_sub(8));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x41AEAF; continue; }
                pc = 0x41AE9F;
                continue;
            }
            0x41AE9F => {
                self.m.w32(eax.wrapping_sub(0xC), (esi));
                eax = self.m.r32(ebx);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(esi.wrapping_add(eax.wrapping_mul(1)), (0) as u8);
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
            0x41AEAF => {
                { let v = 0x80070057; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x41AEB9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401090(&mut r) { self.gen_bt.push(0x41AEB9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x41AE40, 0x41AEB9);
                return Err(Gap::Insn(0x41AEB9));
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x41b530 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_41b530(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x41B530, 0);
        let mut pc = 0x41B530u32;
        loop {
            match pc {
            0x41B530 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi; fl_b = ebp;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x41B53D; continue; }
                pc = 0x41B538;
                continue;
            }
            0x41B538 => {
                pc = 0x5C0BE1;
                continue;
            }
            0x41B53D => {
                if fl_a != fl_b { pc = 0x41B55B; continue; }
                pc = 0x41B53F;
                continue;
            }
            0x41B53F => {
                eax = self.m.r32(esi.wrapping_add(4));
                fl_a = eax; fl_b = ebp;
                if fl_a == fl_b { pc = 0x41B552; continue; }
                pc = 0x41B546;
                continue;
            }
            0x41B546 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x41B54C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x41B54C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x41B530, 0x41B54C);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(esi.wrapping_add(4), (ebp));
                pc = 0x41B552;
                continue;
            }
            0x41B552 => {
                self.m.w32(esi.wrapping_add(0xC), (ebp));
                self.m.w32(esi.wrapping_add(8), (ebp));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x41B55B => {
                ecx = self.m.r32(esi.wrapping_add(4));
                fl_a = ecx; fl_b = ebp;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x41B592; continue; }
                pc = 0x41B563;
                continue;
            }
            0x41B563 => {
                ebp = self.m.r32(esi.wrapping_add(0x10));
                fl_a = edi; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x41B56C; continue; }
                pc = 0x41B56A;
                continue;
            }
            0x41B56A => {
                ebp = edi;
                pc = 0x41B56C;
                continue;
            }
            0x41B56C => {
                ebx = ebp.wrapping_mul(4);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x41B579);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x41B579); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x41B530, 0x41B579);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(4), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x41B585);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x41B585); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x41B530, 0x41B585);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0xC), (ebp));
                self.m.w32(esi.wrapping_add(8), (edi));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x41B592 => {
                ebx = self.m.r32(esi.wrapping_add(0xC));
                fl_a = edi; fl_b = ebx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x41B5C1; continue; }
                pc = 0x41B599;
                continue;
            }
            0x41B599 => {
                eax = self.m.r32(esi.wrapping_add(8));
                fl_a = edi; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x41B656; continue; }
                pc = 0x41B5A4;
                continue;
            }
            0x41B5A4 => {
                edx = edi;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ecx.wrapping_add(eax.wrapping_mul(4));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x41B5B7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x41B5B7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x41B530, 0x41B5B7);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(8), (edi));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x41B5C1 => {
                eax = self.m.r32(esi.wrapping_add(0x10));
                fl_a = eax; fl_b = ebp;
                if fl_a != fl_b { pc = 0x41B5EC; continue; }
                pc = 0x41B5C8;
                continue;
            }
            0x41B5C8 => {
                eax = self.m.r32(esi.wrapping_add(8));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 4;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x41B5E0; continue; }
                pc = 0x41B5D9;
                continue;
            }
            0x41B5D9 => {
                eax = 4;
                pc = 0x41B5EC;
                continue;
            }
            0x41B5E0 => {
                fl_a = eax; fl_b = 0x400;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x41B5EC; continue; }
                pc = 0x41B5E7;
                continue;
            }
            0x41B5E7 => {
                eax = 0x400;
                pc = 0x41B5EC;
                continue;
            }
            0x41B5EC => {
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                fl_a = edi; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x41B5F8; continue; }
                pc = 0x41B5F2;
                continue;
            }
            0x41B5F2 => {
                self.m.w32(esp.wrapping_add(8), (eax));
                pc = 0x41B5FE;
                continue;
            }
            0x41B5F8 => {
                self.m.w32(esp.wrapping_add(8), (edi));
                eax = edi;
                pc = 0x41B5FE;
                continue;
            }
            0x41B5FE => {
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x41B607; continue; }
                pc = 0x41B602;
                continue;
            }
            0x41B602 => {
                pc = 0x5C0BE1;
                continue;
            }
            0x41B607 => {
                ebp = eax.wrapping_mul(4);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x41B614);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x41B614); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x41B530, 0x41B614);
                ecx = self.m.r32(esi.wrapping_add(8));
                edx = self.m.r32(esi.wrapping_add(4));
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = eax;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x41B629);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4012d0(&mut r) { self.gen_bt.push(0x41B629); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x41B530, 0x41B629);
                eax = self.m.r32(esi.wrapping_add(8));
                ecx = edi;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebx.wrapping_add(eax.wrapping_mul(4));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x41B640);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x41B640); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x41B530, 0x41B640);
                eax = self.m.r32(esi.wrapping_add(4));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x41B649);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x41B649); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x41B530, 0x41B649);
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                let addo = 0x24;
                esp = esp.wrapping_add(0x24);
                fl_a = esp; fl_b = addo;
                self.m.w32(esi.wrapping_add(4), (ebx));
                self.m.w32(esi.wrapping_add(0xC), (ecx));
                pc = 0x41B656;
                continue;
            }
            0x41B656 => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(8), (edi));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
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
                self.m.ctx = (0x41B530, 0x5C0BFA);
                return Err(Gap::Insn(0x5C0BFA));
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x41bcd0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_41bcd0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x41BCD0, 0);
        let mut pc = 0x41BCD0u32;
        loop {
            match pc {
            0x41BCD0 => {
                eax = self.m.r32(ecx.wrapping_add(0x110));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = edx;
                if fl_a != fl_b { pc = 0x41BCEA; continue; }
                pc = 0x41BCDC;
                continue;
            }
            0x41BCDC => {
                eax = self.m.r32(0x7A03EC);
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                eax = eax & 3;
                fl_a = eax; fl_b = 0;
                pc = 0x41BCEA;
                continue;
            }
            0x41BCEA => {
                self.m.w32(ecx.wrapping_add(0x104), (eax));
                self.m.w32(ecx.wrapping_add(0xDC), (edx));
                self.m.w32(ecx.wrapping_add(0xE0), (edx));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

}
