//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x5542d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5542d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5542D0, 0);
        let mut pc = 0x5542D0u32;
        loop {
            match pc {
            0x5542D0 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x14));
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x10));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(4));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x14);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5542F7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5542F7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5542D0, 0x5542F7);
                fl_a = (((self.m.r8(esp.wrapping_add(0x14)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x554320; continue; }
                pc = 0x5542FE;
                continue;
            }
            0x5542FE => {
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                ecx = self.m.r32(eax);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 0x6E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55430C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55430C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5542D0, 0x55430C);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55431C; continue; }
                pc = 0x554310;
                continue;
            }
            0x554310 => {
                ecx = self.m.r32(ebp.wrapping_add(0x2C));
                fl_a = self.m.r32(ecx.wrapping_add(0x7E9C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x554320; continue; }
                pc = 0x55431C;
                continue;
            }
            0x55431C => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x554325;
                continue;
            }
            0x554320 => {
                eax = 1;
                pc = 0x554325;
                continue;
            }
            0x554325 => {
                edx = self.m.r32(ebp.wrapping_add(0x2C));
                self.m.w32(edx.wrapping_add(0x7E98), (eax));
                fl_a = (((self.m.r8(esp.wrapping_add(0x14)) as u32) & 4) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x554353; continue; }
                pc = 0x554335;
                continue;
            }
            0x554335 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(esp.wrapping_add(0x1C));
                ecx = eax.wrapping_mul(4);
                eax = edx.wrapping_mul(4);
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                pc = 0x554353;
                continue;
            }
            0x554353 => {
                ecx = self.m.r32(ebp.wrapping_add(0x2C));
                ecx = self.m.r32(ecx);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 0x6F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x554361);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x554361); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5542D0, 0x554361);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x554383; continue; }
                pc = 0x554365;
                continue;
            }
            0x554365 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                eax = self.m.r32(esp.wrapping_add(0x1C));
                edx = ecx.wrapping_mul(4);
                ecx = eax.wrapping_mul(4);
                self.m.w32(esp.wrapping_add(0x10), (edx));
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                pc = 0x554383;
                continue;
            }
            0x554383 => {
                esi = self.m.r32(ebp.wrapping_add(0x2C));
                edx = (((self.m.r16(esi.wrapping_add(0x76B2)) as u32) as u16 as i16 as i32) as u32);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5543B7; continue; }
                pc = 0x554393;
                continue;
            }
            0x554393 => {
                edi = self.m.r32(ebp.wrapping_add(0xD0));
                ecx = esi.wrapping_add(0x7692);
                pc = 0x5543A0;
                continue;
            }
            0x5543A0 => {
                ebx = (((self.m.r16(ecx) as u32) as u16 as i16 as i32) as u32);
                fl_a = ebx; fl_b = edi;
                if fl_a == fl_b { pc = 0x5543B3; continue; }
                pc = 0x5543A7;
                continue;
            }
            0x5543A7 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 2;
                ecx = ecx.wrapping_add(2);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5543A0; continue; }
                pc = 0x5543B1;
                continue;
            }
            0x5543B1 => {
                pc = 0x5543B7;
                continue;
            }
            0x5543B3 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55440B; continue; }
                pc = 0x5543B7;
                continue;
            }
            0x5543B7 => {
                edx = self.m.r32(0x7A0884);
                eax = self.m.r32(edx.wrapping_add(0xA0));
                edi = self.m.r32(eax.wrapping_add(0x3F8));
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x554509; continue; }
                pc = 0x5543D1;
                continue;
            }
            0x5543D1 => {
                edx = (((self.m.r16(esi.wrapping_add(0x76B2)) as u32) as u16 as i16 as i32) as u32);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x554509; continue; }
                pc = 0x5543E2;
                continue;
            }
            0x5543E2 => {
                ecx = esi.wrapping_add(0x7692);
                pc = 0x5543E8;
                continue;
            }
            0x5543E8 => {
                ebx = (((self.m.r16(ecx) as u32) as u16 as i16 as i32) as u32);
                fl_a = ebx; fl_b = edi;
                if fl_a == fl_b { pc = 0x554403; continue; }
                pc = 0x5543EF;
                continue;
            }
            0x5543EF => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 2;
                ecx = ecx.wrapping_add(2);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5543E8; continue; }
                pc = 0x5543F9;
                continue;
            }
            0x5543F9 => {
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
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x554403 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x554509; continue; }
                pc = 0x55440B;
                continue;
            }
            0x55440B => {
                ecx = self.m.r32(esi.wrapping_add(0x10));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x554415);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x554415); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5542D0, 0x554415);
                fl_a = (((self.m.r8(esp.wrapping_add(0x14)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x554448; continue; }
                pc = 0x55441C;
                continue;
            }
            0x55441C => {
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                ecx = self.m.r32(eax);
                fl_a = self.m.r32(ecx.wrapping_add(0xC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x554438; continue; }
                pc = 0x554427;
                continue;
            }
            0x554427 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 0x6E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x554430);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x554430); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5542D0, 0x554430);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x554509; continue; }
                pc = 0x554438;
                continue;
            }
            0x554438 => {
                ecx = self.m.r32(ebp.wrapping_add(0x2C));
                fl_a = self.m.r32(ecx.wrapping_add(0x7E9C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x554509; continue; }
                pc = 0x554448;
                continue;
            }
            0x554448 => {
                esi = self.m.r32(ebp.wrapping_add(0x2C));
                fl_a = self.m.r32(esi.wrapping_add(0x7E98)); fl_b = 0;
                ebx = self.m.r32(esp.wrapping_add(0x1C));
                eax = self.m.r32(esp.wrapping_add(0x10));
                if fl_a != fl_b { pc = 0x554487; continue; }
                pc = 0x55445C;
                continue;
            }
            0x55445C => {
                ecx = self.m.r32(ebp.wrapping_add(0x98));
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x554509; continue; }
                pc = 0x55446A;
                continue;
            }
            0x55446A => {
                if fl_a != 0 { pc = 0x554487; continue; }
                pc = 0x55446C;
                continue;
            }
            0x55446C => {
                edx = eax;
                ecx = ebx;
                edx = edx.wrapping_mul(eax);
                ecx = ecx.wrapping_mul(ebx);
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                ecx = self.m.r32(0x7A0884);
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0x50));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x554509; continue; }
                pc = 0x554487;
                continue;
            }
            0x554487 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x55448F; continue; }
                pc = 0x55448B;
                continue;
            }
            0x55448B => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x554509; continue; }
                pc = 0x55448F;
                continue;
            }
            0x55448F => {
                ecx = self.m.r32(esi.wrapping_add(0x8CBC));
                edi = self.m.r32(esi.wrapping_add(0x8CC0));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                edx = eax.wrapping_add(ecx.wrapping_mul(1));
                if (fl_a as i32) >= 0 { pc = 0x5544B6; continue; }
                pc = 0x5544A5;
                continue;
            }
            0x5544A5 => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x5544B4; continue; }
                pc = 0x5544A9;
                continue;
            }
            0x5544A9 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5544B4; continue; }
                pc = 0x5544AD;
                continue;
            }
            0x5544AD => {
                edx = 0x80000000;
                pc = 0x5544C5;
                continue;
            }
            0x5544B4 => {
                fl_a = ecx & ecx; fl_b = 0;
                pc = 0x5544B6;
                continue;
            }
            0x5544B6 => {
                if (fl_a as i32) <= 0 { pc = 0x5544C5; continue; }
                pc = 0x5544B8;
                continue;
            }
            0x5544B8 => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5544C5; continue; }
                pc = 0x5544BC;
                continue;
            }
            0x5544BC => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x5544C5; continue; }
                pc = 0x5544C0;
                continue;
            }
            0x5544C0 => {
                edx = 0x7FFFFFFF;
                pc = 0x5544C5;
                continue;
            }
            0x5544C5 => {
                fl_c = ((ebx as u64) >> (32 - 16)) as u32 & 1;
                ebx = ebx.wrapping_shl(0x10 & 31);
                fl_a = ebx; fl_b = 0;
                fl_a = edi & edi; fl_b = 0;
                eax = ebx;
                ecx = eax.wrapping_add(edi.wrapping_mul(1));
                if (fl_a as i32) >= 0 { pc = 0x5544E2; continue; }
                pc = 0x5544D1;
                continue;
            }
            0x5544D1 => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x5544E0; continue; }
                pc = 0x5544D5;
                continue;
            }
            0x5544D5 => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5544E0; continue; }
                pc = 0x5544D9;
                continue;
            }
            0x5544D9 => {
                eax = 0x80000000;
                pc = 0x5544F3;
                continue;
            }
            0x5544E0 => {
                fl_a = edi & edi; fl_b = 0;
                pc = 0x5544E2;
                continue;
            }
            0x5544E2 => {
                if (fl_a as i32) <= 0 { pc = 0x5544F1; continue; }
                pc = 0x5544E4;
                continue;
            }
            0x5544E4 => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5544F1; continue; }
                pc = 0x5544E8;
                continue;
            }
            0x5544E8 => {
                fl_a = ecx & ecx; fl_b = 0;
                eax = 0x7FFFFFFF;
                if (fl_a as i32) < 0 { pc = 0x5544F3; continue; }
                pc = 0x5544F1;
                continue;
            }
            0x5544F1 => {
                eax = ecx;
                pc = 0x5544F3;
                continue;
            }
            0x5544F3 => {
                self.m.w32(esi.wrapping_add(0x8CBC), (edx));
                self.m.w32(esi.wrapping_add(0x8CC0), (eax));
                self.m.w32(ebp.wrapping_add(0x98), (0x64));
                pc = 0x554509;
                continue;
            }
            0x554509 => {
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
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x554520 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_554520(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x554520, 0);
        let mut pc = 0x554520u32;
        loop {
            match pc {
            0x554520 => {
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x18));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebx.wrapping_add(0x2C));
                fl_a = self.m.r32(esi.wrapping_add(0x7EF8)); fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x5546A9; continue; }
                pc = 0x55453B;
                continue;
            }
            0x55453B => {
                fl_a = self.m.r32(esi.wrapping_add(0x7E98)); fl_b = 0;
                eax = self.m.r32(ebx.wrapping_add(0x98));
                if fl_a != fl_b { pc = 0x55464A; continue; }
                pc = 0x55454E;
                continue;
            }
            0x55454E => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x55464E; continue; }
                pc = 0x554556;
                continue;
            }
            0x554556 => {
                fl_a = self.m.r32(esi.wrapping_add(0x739C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5545E3; continue; }
                pc = 0x554563;
                continue;
            }
            0x554563 => {
                eax = self.m.r32(esi.wrapping_add(0x73A4));
                edi = self.m.r32(esi.wrapping_add(0x73A0));
                edx = self.m.r32(esi.wrapping_add(0x73AC));
                ecx = self.m.r32(esi.wrapping_add(0x73A8));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                self.m.w32(esp.wrapping_add(0x24), (edx));
                eax = edi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebp = eax;
                eax = edx;
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                eax = ecx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                let addo = eax;
                ebp = ebp.wrapping_add(eax);
                fl_a = ebp; fl_b = addo;
                eax = self.m.r32(esp.wrapping_add(0x1C));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = eax.wrapping_add(edx).wrapping_add((fl_a < fl_b) as u32);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x28), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5545A8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db650(&mut r) { self.gen_bt.push(0x5545A8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x554520, 0x5545A8);
                self.m.w32(esi.wrapping_add(0x8CBC), (eax));
                eax = self.m.r32(esp.wrapping_add(0x14));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = eax;
                eax = self.m.r32(esp.wrapping_add(0x24));
                ebp = edx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = ebp.wrapping_add(edx).wrapping_add((fl_a < fl_b) as u32);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5545CB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db650(&mut r) { self.gen_bt.push(0x5545CB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x554520, 0x5545CB);
                edx = self.m.r32(esp.wrapping_add(0x24));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x18));
                self.m.w32(esi.wrapping_add(0x8CC0), (eax));
                eax = self.m.r32(esp.wrapping_add(0x1C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x554616;
                continue;
            }
            0x5545E3 => {
                eax = esp.wrapping_add(0x24);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x1C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x1C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x28);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5545FE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547db0(&mut r) { self.gen_bt.push(0x5545FE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x554520, 0x5545FE);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55463B; continue; }
                pc = 0x554602;
                continue;
            }
            0x554602 => {
                edx = self.m.r32(esp.wrapping_add(0x24));
                eax = self.m.r32(esp.wrapping_add(0x18));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x24));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x554616;
                continue;
            }
            0x554616 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x77B0));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ecx.wrapping_add(0x77AC));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                edi = ecx.wrapping_add(0x8CBC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55463B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542f70(&mut r) { self.gen_bt.push(0x55463B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x554520, 0x55463B);
                pc = 0x55463B;
                continue;
            }
            0x55463B => {
                eax = self.m.r32(ebx.wrapping_add(0x98));
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x554657; continue; }
                pc = 0x554645;
                continue;
            }
            0x554645 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                pc = 0x554651;
                continue;
            }
            0x55464A => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x554657; continue; }
                pc = 0x55464E;
                continue;
            }
            0x55464E => {
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                pc = 0x554651;
                continue;
            }
            0x554651 => {
                self.m.w32(ebx.wrapping_add(0x98), (eax));
                pc = 0x554657;
                continue;
            }
            0x554657 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x98)); fl_b = 0;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x554682; continue; }
                pc = 0x554660;
                continue;
            }
            0x554660 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x9C)); fl_b = 0;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x554682; continue; }
                pc = 0x554669;
                continue;
            }
            0x554669 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                { let v = 0xCCCC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ecx.wrapping_add(0x8CDC);
                esi = ecx.wrapping_add(0x8CCC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x554682);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542e60(&mut r) { self.gen_bt.push(0x554682); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x554520, 0x554682);
                pc = 0x554682;
                continue;
            }
            0x554682 => {
                ecx = self.m.r32(ebx.wrapping_add(0x98));
                self.m.w32(ebx.wrapping_add(0x9C), (ecx));
                ebx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(ebx.wrapping_add(0x8CC0));
                edx = self.m.r32(ebx.wrapping_add(0x8CBC));
                self.m.w32(ebx.wrapping_add(0x8CDC), (edx));
                self.m.w32(ebx.wrapping_add(0x8CE0), (eax));
                pc = 0x5546A9;
                continue;
            }
            0x5546A9 => {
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

    /// WA 0x5546c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5546c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5546C0, 0);
        let mut pc = 0x5546C0u32;
        loop {
            match pc {
            0x5546C0 => {
                eax = self.m.r32(ecx.wrapping_sub(4));
                let addo = 0x7650;
                eax = eax.wrapping_add(0x7650);
                fl_a = eax; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = (((self.m.r16(eax.wrapping_add(0x62)) as u32) as u16 as i16 as i32) as u32);
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) <= 0 { pc = 0x5546F1; continue; }
                pc = 0x5546D4;
                continue;
            }
            0x5546D4 => {
                ecx = self.m.r32(ecx.wrapping_add(0xA0));
                let addo = 0x42;
                eax = eax.wrapping_add(0x42);
                fl_a = eax; fl_b = addo;
                pc = 0x5546E0;
                continue;
            }
            0x5546E0 => {
                edi = (((self.m.r16(eax) as u32) as u16 as i16 as i32) as u32);
                fl_a = edi; fl_b = ecx;
                if fl_a == fl_b { pc = 0x5546F4; continue; }
                pc = 0x5546E7;
                continue;
            }
            0x5546E7 => {
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                let addo = 2;
                eax = eax.wrapping_add(2);
                fl_a = eax; fl_b = addo;
                fl_a = edx; fl_b = esi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5546E0; continue; }
                pc = 0x5546F1;
                continue;
            }
            0x5546F1 => {
                edx = edx | 0xFFFFFFFF;
                fl_a = edx; fl_b = 0;
                pc = 0x5546F4;
                continue;
            }
            0x5546F4 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx & edx; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | (((fl_a == 0) as u32) & 0xFF);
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

    /// WA 0x554700 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_554700(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x554700, 0);
        let mut pc = 0x554700u32;
        loop {
            match pc {
            0x554700 => {
                eax = self.m.r32(ecx.wrapping_sub(4));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = (self.m.r8(ecx.wrapping_add(0xD0BC)) as u32);
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x554744; continue; }
                pc = 0x554715;
                continue;
            }
            0x554715 => {
                esi = eax.wrapping_add(0x64E0);
                pc = 0x554720;
                continue;
            }
            0x554720 => {
                eax = 1;
                ecx = esi;
                pc = 0x554727;
                continue;
            }
            0x554727 => {
                fl_a = self.m.r32(ecx); fl_b = 0;
                if fl_a != fl_b { pc = 0x554749; continue; }
                pc = 0x55472C;
                continue;
            }
            0x55472C => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = 0x47;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x554727; continue; }
                pc = 0x554737;
                continue;
            }
            0x554737 => {
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                let addo = 0x238;
                esi = esi.wrapping_add(0x238);
                fl_a = esi; fl_b = addo;
                fl_a = edx; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x554720; continue; }
                pc = 0x554744;
                continue;
            }
            0x554744 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | ((1) & 0xFF);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x554749 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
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

    /// WA 0x554750 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_554750(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x554750, 0);
        let mut pc = 0x554750u32;
        loop {
            match pc {
            0x554750 => {
                ecx = self.m.r32(eax.wrapping_add(0x2C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55475B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5625a0(&mut r) { self.gen_bt.push(0x55475B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x554750, 0x55475B);
                eax = self.m.r32(esp.wrapping_add(8));
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(esp.wrapping_add(4));
                self.m.w32(esi.wrapping_add(0x38), (eax));
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x3C), (eax));
                self.m.w32(esi.wrapping_add(0x40), (eax));
                self.m.w32(esi.wrapping_add(0x44), (eax));
                self.m.w32(esi.wrapping_add(0x34), (edx));
                self.m.w32(esi, (0x669E50));
                self.m.w32(esi.wrapping_add(0x20), (0x19));
                self.m.w32(esi.wrapping_add(0x4C), (0x200260));
                eax = self.m.r32(ecx.wrapping_add(0x5CC));
                let addo = self.m.r32(ecx.wrapping_add(0x45EC));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(0x45EC)));
                fl_a = eax; fl_b = addo;
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x45EC), (eax));
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                ecx = eax;
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = self.m.r32(esp.wrapping_add(0xC));
                fl_c = (((edx as i32) >> (6 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (6 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ecx = edx;
                fl_c = (ecx >> (31 - 1)) & 1;
                ecx = (ecx >> (0x1F & 31));
                fl_a = ecx; fl_b = 0;
                edx = edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x3D7);
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(esi.wrapping_add(0x48), (edx));
                self.m.w32(esi.wrapping_add(0x30), (eax));
                eax = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(esi.wrapping_add(0x50), (1));
                self.m.w32(esi.wrapping_add(0x54), (0x17));
                edx = self.m.r32(ecx.wrapping_add(0x5CC));
                edx = edx & 0x3FF;
                fl_a = edx; fl_b = 0;
                let addo = 0x70000;
                edx = edx.wrapping_add(0x70000);
                fl_a = edx; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x64), (eax));
                self.m.w32(esi.wrapping_add(0x58), (edx));
                self.m.w32(esi.wrapping_add(0x5C), (0xF333));
                self.m.w32(esi.wrapping_add(0x60), (0xFFFFD99A));
                eax = esi;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x554810 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_554810(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x554810, 0);
        let mut pc = 0x554810u32;
        loop {
            match pc {
            0x554810 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x554819);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5469c0(&mut r) { self.gen_bt.push(0x554819); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x554810, 0x554819);
                self.m.w32(edi, (0x669E50));
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                eax = self.m.r32(esi.wrapping_add(0xC));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                ecx = self.m.r32(edx.wrapping_add(0xD778));
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                fl_a = ecx; fl_b = 0xFFFFFFFF;
                edx = edi.wrapping_add(0x30);
                self.m.w32(esi.wrapping_add(0xC), (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5548A6; continue; }
                pc = 0x554843;
                continue;
            }
            0x554843 => {
                ecx = self.m.r32(esi);
                { let v = 0x1C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x554850);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x554850); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x554810, 0x554850);
                ecx = self.m.r32(esi.wrapping_add(0xC));
                eax = self.m.r32(esi);
                let addo = 0x1F;
                ecx = ecx.wrapping_add(0x1F);
                fl_a = ecx; fl_b = addo;
                ecx = ecx & 0xFFFFFFFC;
                fl_a = ecx; fl_b = 0;
                self.m.w32(esi.wrapping_add(0xC), (ecx));
                eax = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)));
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esi.wrapping_add(0xC), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55486F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5238e0(&mut r) { self.gen_bt.push(0x55486F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x554810, 0x55486F);
                self.m.w32(edi.wrapping_add(0x4C), (eax));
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
                self.m.w32(edi.wrapping_add(0x50), (ecx));
                edx = self.m.r32(eax.wrapping_add(4));
                self.m.w32(edi.wrapping_add(0x54), (edx));
                ecx = self.m.r32(eax.wrapping_add(8));
                self.m.w32(edi.wrapping_add(0x58), (ecx));
                edx = self.m.r32(eax.wrapping_add(0xC));
                self.m.w32(edi.wrapping_add(0x5C), (edx));
                eax = self.m.r32(eax.wrapping_add(0x10));
                self.m.w32(edi.wrapping_add(0x60), (eax));
                let addo = 0x14;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(0x14)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = edi;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5548A6 => {
                fl_a = ecx; fl_b = 0x34;
                ecx = self.m.r32(esi);
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5548C2; continue; }
                pc = 0x5548AD;
                continue;
            }
            0x5548AD => {
                { let v = 0x34; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5548B8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5548B8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x554810, 0x5548B8);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                let addo = 0x34;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(0x34)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = edi;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5548C2 => {
                { let v = 0x38; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5548CD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5548CD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x554810, 0x5548CD);
                let addo = 0x38;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(0x38)); self.m.w32(esi.wrapping_add(0xC), v); }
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

    /// WA 0x5548e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5548e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5548E0, 0);
        let mut pc = 0x5548E0u32;
        loop {
            match pc {
            0x5548E0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0xC));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5548EF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562710(&mut r) { self.gen_bt.push(0x5548EF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5548E0, 0x5548EF);
                ecx = self.m.r32(esi.wrapping_add(0xC));
                eax = self.m.r32(esi);
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)), (2) as u8);
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0xC));
                edx = self.m.r32(esi);
                self.m.w8(eax.wrapping_add(edx.wrapping_mul(1)), (0x19) as u8);
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0xC));
                self.m.w32(esi.wrapping_add(8), (eax));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                eax = self.m.r32(ecx.wrapping_add(0xD778));
                fl_a = eax; fl_b = 0xFFFFFFFF;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x554955; continue; }
                pc = 0x554920;
                continue;
            }
            0x554920 => {
                edx = ebx.wrapping_add(0x30);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x1C;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55492E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x55492E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5548E0, 0x55492E);
                eax = self.m.r32(ebx.wrapping_add(0x4C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x554936);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523850(&mut r) { self.gen_bt.push(0x554936); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5548E0, 0x554936);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55493E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460b0(&mut r) { self.gen_bt.push(0x55493E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5548E0, 0x55493E);
                let addo = 0x50;
                ebx = ebx.wrapping_add(0x50);
                fl_a = ebx; fl_b = addo;
                edi = 0x14;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55494C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x55494C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5548E0, 0x55494C);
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
            0x554955 => {
                let addo = 0x30;
                ebx = ebx.wrapping_add(0x30);
                fl_a = ebx; fl_b = addo;
                fl_a = eax; fl_b = 0x34;
                edi = 0x34;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x554967; continue; }
                pc = 0x554962;
                continue;
            }
            0x554962 => {
                edi = 0x38;
                pc = 0x554967;
                continue;
            }
            0x554967 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55496D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x55496D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5548E0, 0x55496D);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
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

    /// WA 0x554980 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_554980(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x554980, 0);
        let mut pc = 0x554980u32;
        loop {
            match pc {
            0x554980 => {
                fl_a = esp; fl_b = 0x40C;
                esp = esp.wrapping_sub(0x40C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x414));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x528));
                ecx = self.m.r32(eax.wrapping_add(0x20));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x41C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x18;
                eax = eax.wrapping_add(0x18);
                fl_a = eax; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5549B0;
                continue;
            }
            0x5549B0 => {
                fl_a = edi; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5549C3; continue; }
                pc = 0x5549B4;
                continue;
            }
            0x5549B4 => {
                edx = self.m.r32(eax.wrapping_add(0xC));
                esi = self.m.r32(edx.wrapping_add(edi.wrapping_mul(4)));
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5549B0; continue; }
                pc = 0x5549C1;
                continue;
            }
            0x5549C1 => {
                pc = 0x5549CB;
                continue;
            }
            0x5549C3 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x554A58; continue; }
                pc = 0x5549CB;
                continue;
            }
            0x5549CB => {
                eax = self.m.r32(ebx.wrapping_add(0x30));
                ecx = self.m.r32(ebx.wrapping_add(0x64));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                self.m.w32(esp.wrapping_add(0x14), (1));
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                pc = 0x5549E1;
                continue;
            }
            0x5549E1 => {
                ecx = self.m.r32(esi.wrapping_add(0x30));
                edx = 1;
                edx = edx.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = edx; fl_b = 0;
                fl_a = (((edx & 0xFF) & 0x3C) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x554A30; continue; }
                pc = 0x5549F0;
                continue;
            }
            0x5549F0 => {
                eax = self.m.r32(ebx.wrapping_add(0x38));
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x88));
                eax = eax.wrapping_sub(self.m.r32(esi.wrapping_add(0x88)));
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = eax;
                eax = self.m.r32(ebx.wrapping_add(0x34));
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x84));
                eax = eax.wrapping_sub(self.m.r32(esi.wrapping_add(0x84)));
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
                fl_a = ecx; fl_b = ebp;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x554A30; continue; }
                pc = 0x554A1A;
                continue;
            }
            0x554A1A => {
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(8));
                eax = esp.wrapping_add(0x10);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x51; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x554A30);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x554A30); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x554980, 0x554A30);
                pc = 0x554A30;
                continue;
            }
            0x554A30 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x528));
                ecx = self.m.r32(eax.wrapping_add(0x20));
                let addo = 0x18;
                eax = eax.wrapping_add(0x18);
                fl_a = eax; fl_b = addo;
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x554A41;
                continue;
            }
            0x554A41 => {
                fl_a = edi; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x554A54; continue; }
                pc = 0x554A45;
                continue;
            }
            0x554A45 => {
                edx = self.m.r32(eax.wrapping_add(0xC));
                esi = self.m.r32(edx.wrapping_add(edi.wrapping_mul(4)));
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x554A41; continue; }
                pc = 0x554A52;
                continue;
            }
            0x554A52 => {
                pc = 0x5549E1;
                continue;
            }
            0x554A54 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5549E1; continue; }
                pc = 0x554A58;
                continue;
            }
            0x554A58 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// HandleMessage (vtable slot 2; the viewer's render message 3)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_554a70(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x554A70, 0);
        let mut pc = 0x554A70u32;
        loop {
            match pc {
            0x554A70 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = eax; fl_b = 2;
                eax = eax.wrapping_sub(2);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                if fl_a == fl_b { pc = 0x554B13; continue; }
                pc = 0x554A88;
                continue;
            }
            0x554A88 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x554C77; continue; }
                pc = 0x554A91;
                continue;
            }
            0x554A91 => {
                edi = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(edi.wrapping_add(0x24));
                edx = self.m.r32(ecx.wrapping_add(0xD778));
                eax = self.m.r32(esi.wrapping_add(0x44));
                fl_a = edx; fl_b = 0x54;
                edx = edx.wrapping_sub(0x54);
                fl_a = edx; fl_b = 0x30;
                if fl_a < fl_b { pc = 0x554AAD; continue; }
                pc = 0x554AA8;
                continue;
            }
            0x554AA8 => {
                ebx = self.m.r32(esi.wrapping_add(0x40));
                pc = 0x554AB3;
                continue;
            }
            0x554AAD => {
                ebx = self.m.r32(esi.wrapping_add(0x60));
                let addo = self.m.r32(esi.wrapping_add(0x40));
                ebx = ebx.wrapping_add(self.m.r32(esi.wrapping_add(0x40)));
                fl_a = ebx; fl_b = addo;
                pc = 0x554AB3;
                continue;
            }
            0x554AB3 => {
                eax = eax & 0xFFFF0000;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x554C77; continue; }
                pc = 0x554AC3;
                continue;
            }
            0x554AC3 => {
                ecx = self.m.r32(edi.wrapping_add(0x8150));
                eax = self.m.r32(esi.wrapping_add(0x48));
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esi.wrapping_add(0x44));
                eax = eax.wrapping_add(self.m.r32(esi.wrapping_add(0x44)));
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x4C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                ebx = eax;
                eax = self.m.r32(esi.wrapping_add(0x3C));
                let addo = self.m.r32(esi.wrapping_add(0x38));
                ebx = ebx.wrapping_add(self.m.r32(esi.wrapping_add(0x38)));
                fl_a = ebx; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ecx = self.m.r32(esi.wrapping_add(0x58));
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esi.wrapping_add(0x34));
                eax = eax.wrapping_add(self.m.r32(esi.wrapping_add(0x34)));
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(edi.wrapping_add(0x524));
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x554B0E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542060(&mut r) { self.gen_bt.push(0x554B0E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x554A70, 0x554B0E);
                pc = 0x554C77;
                continue;
            }
            0x554B13 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = self.m.r32(edx.wrapping_add(0xD778));
                edx = self.m.r32(esi.wrapping_add(0x3C));
                let addo = edx;
                { let v = (self.m.r32(esi.wrapping_add(0x34)).wrapping_add(edx)); self.m.w32(esi.wrapping_add(0x34), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x34)); fl_b = addo;
                fl_a = eax; fl_b = 0x54;
                eax = eax.wrapping_sub(0x54);
                fl_a = eax; fl_b = 0x30;
                if fl_a < fl_b { pc = 0x554B3D; continue; }
                pc = 0x554B2D;
                continue;
            }
            0x554B2D => {
                eax = self.m.r32(esi.wrapping_add(0x40));
                edx = self.m.r32(esi.wrapping_add(0x60));
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x38)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x38), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x38)); fl_b = addo;
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x40), (edx));
                pc = 0x554B49;
                continue;
            }
            0x554B3D => {
                eax = self.m.r32(esi.wrapping_add(0x60));
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x40)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x40), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x40)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x40));
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x38)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x38), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x38)); fl_b = addo;
                pc = 0x554B49;
                continue;
            }
            0x554B49 => {
                eax = self.m.r32(ecx.wrapping_add(0x5CC));
                let addo = self.m.r32(ecx.wrapping_add(0x45EC));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(0x45EC)));
                fl_a = eax; fl_b = addo;
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x45EC), (eax));
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edi = self.m.r32(ecx.wrapping_add(0x5CC));
                let addo = self.m.r32(ecx.wrapping_add(0x45EC));
                edi = edi.wrapping_add(self.m.r32(ecx.wrapping_add(0x45EC)));
                fl_a = edi; fl_b = addo;
                edx = self.m.r32(ecx.wrapping_add(0x528));
                edx = self.m.r32(edx.wrapping_add(0x230));
                edi = edi.wrapping_mul(0x19660D);
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(0x8000);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = 0x3C6EF35F;
                edi = edi.wrapping_add(0x3C6EF35F);
                fl_a = edi; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x45EC), (edi));
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x3C)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x3C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x3C)); fl_b = addo;
                ebx = self.m.r32(esi.wrapping_add(0x3C));
                ecx = self.m.r32(esi.wrapping_add(0x5C));
                eax = edi;
                edi = self.m.r32(esi.wrapping_add(0x2C));
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x8000;
                eax = eax.wrapping_sub(0x8000);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x40)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x40), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x40)); fl_b = addo;
                fl_a = (((self.m.r8(edi.wrapping_add(0x7E28)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x554BD6; continue; }
                pc = 0x554BCD;
                continue;
            }
            0x554BCD => {
                eax = 0x10000;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                ecx = eax;
                pc = 0x554BD6;
                continue;
            }
            0x554BD6 => {
                eax = ebx;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x3C), (eax));
                eax = self.m.r32(esi.wrapping_add(0x40));
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ecx = self.m.r32(esi.wrapping_add(0x48));
                let addo = ecx;
                { let v = (self.m.r32(esi.wrapping_add(0x44)).wrapping_add(ecx)); self.m.w32(esi.wrapping_add(0x44), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x44)); fl_b = addo;
                ecx = self.m.r32(esi.wrapping_add(0x44));
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = ecx;
                edx = edx & 0xFFFF0000;
                fl_a = edx; fl_b = 0;
                fl_a = edx; fl_b = 0x10000;
                self.m.w32(esi.wrapping_add(0x40), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x554C20; continue; }
                pc = 0x554C0C;
                continue;
            }
            0x554C0C => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(4));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x554C17);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x554C17); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x554A70, 0x554C17);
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
            0x554C20 => {
                eax = self.m.r32(edi.wrapping_add(0x5CC));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edi = 0xB;
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = edi as i32 as i64; if d == 0 { return Err(Gap::Insn(0x554C2C)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = edx & edx; fl_b = 0;
                if fl_a != 0 { pc = 0x554C4B; continue; }
                pc = 0x554C32;
                continue;
            }
            0x554C32 => {
                eax = self.m.r32(esi.wrapping_add(0x50));
                edx = self.m.r32(esi.wrapping_add(0x54));
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                edx = edx.wrapping_mul(ecx);
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0xC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x554C4B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_554980(&mut r) { self.gen_bt.push(0x554C4B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x554A70, 0x554C4B);
                pc = 0x554C4B;
                continue;
            }
            0x554C4B => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = 0xFFFFFFCE;
                fl_a = self.m.r32(eax.wrapping_add(0x5DC)); fl_b = ecx;
                edx = 0x32;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x554C66; continue; }
                pc = 0x554C60;
                continue;
            }
            0x554C60 => {
                self.m.w32(eax.wrapping_add(0x5DC), (edx));
                pc = 0x554C66;
                continue;
            }
            0x554C66 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x7E48)); fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x554C77; continue; }
                pc = 0x554C71;
                continue;
            }
            0x554C71 => {
                self.m.w32(eax.wrapping_add(0x7E48), (edx));
                pc = 0x554C77;
                continue;
            }
            0x554C77 => {
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(ebp.wrapping_add(0x10));
                eax = self.m.r32(ebp.wrapping_add(0xC));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x554C8E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562f30(&mut r) { self.gen_bt.push(0x554C8E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x554A70, 0x554C8E);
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

    /// WA 0x554ca0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_554ca0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x554CA0, 0);
        let mut pc = 0x554CA0u32;
        loop {
            match pc {
            0x554CA0 => {
                eax = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60ABD8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(eax.wrapping_add(0x2C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x554CC9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5625a0(&mut r) { self.gen_bt.push(0x554CC9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x554CA0, 0x554CC9);
                eax = self.m.r32(esp.wrapping_add(0x20));
                edx = self.m.r32(esp.wrapping_add(0x1C));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0xC), (ecx));
                self.m.w32(edi.wrapping_add(0x44), (eax));
                eax = self.m.r32(esp.wrapping_add(0x2C));
                self.m.w32(edi.wrapping_add(0x40), (edx));
                edx = self.m.r32(esp.wrapping_add(0x24));
                self.m.w32(edi.wrapping_add(0x54), (eax));
                eax = edi.wrapping_add(0x30);
                self.m.w32(edi.wrapping_add(0x48), (ecx));
                self.m.w32(edi.wrapping_add(0x4C), (ecx));
                self.m.w32(edi, (0x669E6C));
                self.m.w32(edi.wrapping_add(0x20), (0x1D));
                self.m.w32(edi.wrapping_add(0x50), (edx));
                self.m.w32(eax, (ecx));
                self.m.w32(eax.wrapping_add(4), (ecx));
                self.m.w32(eax.wrapping_add(8), (ecx));
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x28));
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x554D19);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d34f0(&mut r) { self.gen_bt.push(0x554D19); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x554CA0, 0x554D19);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x554D21);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_554df0(&mut r) { self.gen_bt.push(0x554D21); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x554CA0, 0x554D21);
                ecx = self.m.r32(esp.wrapping_add(4));
                eax = edi;
                edi = self.m.r32(esp);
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

    /// WA 0x554d40 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_554d40(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x554D40, 0);
        let mut pc = 0x554D40u32;
        loop {
            match pc {
            0x554D40 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x554D48);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_554d60(&mut r) { self.gen_bt.push(0x554D48); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x554D40, 0x554D48);
                fl_a = (((self.m.r8(esp.wrapping_add(8)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x554D58; continue; }
                pc = 0x554D4F;
                continue;
            }
            0x554D4F => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x554D55);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x554D55); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x554D40, 0x554D55);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x554D58;
                continue;
            }
            0x554D58 => {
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

    /// WA 0x554d60 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_554d60(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x554D60, 0);
        let mut pc = 0x554D60u32;
        loop {
            match pc {
            0x554D60 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60ABB8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                self.m.w32(esp.wrapping_add(4), (edi));
                self.m.w32(edi, (0x669E6C));
                self.m.w32(esp.wrapping_add(0x10), (0));
                eax = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x7EF8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x554DC9; continue; }
                pc = 0x554D97;
                continue;
            }
            0x554D97 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(edi.wrapping_add(0x58));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x554DC8; continue; }
                pc = 0x554D9F;
                continue;
            }
            0x554D9F => {
                ecx = self.m.r32(esi.wrapping_add(0xC));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x554DAF; continue; }
                pc = 0x554DA6;
                continue;
            }
            0x554DA6 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x554DAF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x554DAF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x554D60, 0x554DAF);
                pc = 0x554DAF;
                continue;
            }
            0x554DAF => {
                ecx = self.m.r32(esi.wrapping_add(0x10));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x554DBF; continue; }
                pc = 0x554DB6;
                continue;
            }
            0x554DB6 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x554DBF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x554DBF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x554D60, 0x554DBF);
                pc = 0x554DBF;
                continue;
            }
            0x554DBF => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x554DC5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x554DC5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x554D60, 0x554DC5);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x554DC8;
                continue;
            }
            0x554DC8 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x554DC9;
                continue;
            }
            0x554DC9 => {
                self.m.w32(esp.wrapping_add(0x10), (0xFFFFFFFF));
                ecx = edi;
                self.m.w32(edi, (0x669D1C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x554DDE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562820(&mut r) { self.gen_bt.push(0x554DDE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x554D60, 0x554DDE);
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

    /// 0x554DF0 (EDI = score bubble): its display part
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_554df0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x554DF0, 0);
        let mut pc = 0x554DF0u32;
        loop {
            match pc {
            0x554DF0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B6A8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x7EF8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x554E71; continue; }
                pc = 0x554E12;
                continue;
            }
            0x554E12 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x158; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x554E1D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x554E1D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x554DF0, 0x554E1D);
                { let v = 0x138; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x554E2C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x554E2C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x554DF0, 0x554E2C);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(4), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (0));
                if fl_a == 0 { pc = 0x554E6B; continue; }
                pc = 0x554E3F;
                continue;
            }
            0x554E3F => {
                ecx = self.m.r32(edi.wrapping_add(0x50));
                edx = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A90E8));
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(4));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x554E58);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4faf00(&mut r) { self.gen_bt.push(0x554E58); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x554DF0, 0x554E58);
                self.m.w32(edi.wrapping_add(0x58), (eax));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp.wrapping_add(4));
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x554E6B => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(edi.wrapping_add(0x58), (eax));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x554E71;
                continue;
            }
            0x554E71 => {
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

    /// HandleMessage (vtable slot 2; the viewer's render message 3)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_554e80(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x554E80, 0);
        let mut pc = 0x554E80u32;
        loop {
            match pc {
            0x554E80 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                eax = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                fl_a = eax; fl_b = 3;
                eax = eax.wrapping_sub(3);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                if fl_a == fl_b { pc = 0x554F3A; continue; }
                pc = 0x554E9A;
                continue;
            }
            0x554E9A => {
                fl_a = eax; fl_b = 2;
                eax = eax.wrapping_sub(2);
                if fl_a != fl_b { pc = 0x554FCE; continue; }
                pc = 0x554EA3;
                continue;
            }
            0x554EA3 => {
                eax = self.m.r32(esi.wrapping_add(0x48));
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x40)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x40), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x40)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x4C));
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x44)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x44), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x44)); fl_b = addo;
                let addo = 0xFFFFA3D8;
                eax = eax.wrapping_add(0xFFFFA3D8);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x4C), (eax));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x72EC));
                ecx = ecx.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                ecx = ecx.wrapping_add(0x3C6EF35F);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x72EC), (ecx));
                eax = self.m.r32(esi.wrapping_add(0x48));
                edx = ecx;
                fl_c = (edx >> (16 - 1)) & 1;
                edx = (edx >> (0x10 & 31));
                fl_a = edx; fl_b = 0;
                eax = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x8000);
                edx = 0xCCCC;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x48), (eax));
                eax = self.m.r32(esi.wrapping_add(0x4C));
                ecx = ecx & 0xFFFF;
                fl_a = ecx; fl_b = 0;
                eax = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x8000);
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ecx = 0xCCCC;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = (((self.m.r16(esi.wrapping_add(0x46)) as u32) as u16 as i16 as i32) as u32);
                self.m.w32(esi.wrapping_add(0x4C), (eax));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = edx; fl_b = self.m.r32(eax.wrapping_add(0x5E0));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x554FCE; continue; }
                pc = 0x554F26;
                continue;
            }
            0x554F26 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x554F31);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x554F31); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x554E80, 0x554F31);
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
            0x554F3A => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edi = self.m.r32(ecx.wrapping_add(0x8154));
                eax = self.m.r32(esi.wrapping_add(0x48));
                { let p = (eax as i32 as i64) * (edi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ebx = eax;
                eax = self.m.r32(esi.wrapping_add(0x4C));
                let addo = self.m.r32(esi.wrapping_add(0x40));
                ebx = ebx.wrapping_add(self.m.r32(esi.wrapping_add(0x40)));
                fl_a = ebx; fl_b = addo;
                { let p = (eax as i32 as i64) * (edi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                edi = eax;
                let addo = self.m.r32(esi.wrapping_add(0x44));
                edi = edi.wrapping_add(self.m.r32(esi.wrapping_add(0x44)));
                fl_a = edi; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = edi;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0x5E0));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x554FCE; continue; }
                pc = 0x554F72;
                continue;
            }
            0x554F72 => {
                eax = self.m.r32(ecx.wrapping_add(0x7324));
                ecx = self.m.r32(ecx.wrapping_add(0x7328));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x14);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x1C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x50));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x6A9160));
                eax = self.m.r32(esi.wrapping_add(0x58));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esi.wrapping_add(0x30);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x554FA7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb070(&mut r) { self.gen_bt.push(0x554FA7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x554E80, 0x554FA7);
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(esp.wrapping_add(0x14));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(0x524));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x54));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x150001;
                eax = eax.wrapping_add(0x150001);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x554FCE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542200(&mut r) { self.gen_bt.push(0x554FCE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x554E80, 0x554FCE);
                pc = 0x554FCE;
                continue;
            }
            0x554FCE => {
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

    /// WA 0x554fe0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_554fe0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x554FE0, 0);
        let mut pc = 0x554FE0u32;
        loop {
            match pc {
            0x554FE0 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                ecx = self.m.r32(eax.wrapping_add(0x2C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x554FEE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5625a0(&mut r) { self.gen_bt.push(0x554FEE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x554FE0, 0x554FEE);
                edx = self.m.r32(edi);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(edi.wrapping_add(8));
                self.m.w32(esi, (0x669E88));
                self.m.w32(esi.wrapping_add(0x20), (0x1B));
                let addo = 1;
                { let v = (self.m.r32(eax.wrapping_add(0x72F4)).wrapping_add(1)); self.m.w32(eax.wrapping_add(0x72F4), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x72F4)); fl_b = addo;
                eax = self.m.r32(edi.wrapping_add(4));
                self.m.w32(esi.wrapping_add(0x34), (eax));
                self.m.w32(esi.wrapping_add(0x30), (edx));
                edx = self.m.r32(edi.wrapping_add(0xC));
                edi = self.m.r32(edi.wrapping_add(0x10));
                eax = edi;
                eax = eax.wrapping_mul(0x9999);
                let addo = 0x6667;
                eax = eax.wrapping_add(0x6667);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x40), (eax));
                eax = 0;
                fl_a = 0; fl_b = 0;
                let addo = 0x26E;
                edi = edi.wrapping_add(0x26E);
                fl_a = edi; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x44), (eax));
                self.m.w32(esi.wrapping_add(0x48), (edi));
                self.m.w32(esi.wrapping_add(0x4C), (eax));
                self.m.w32(esi.wrapping_add(0x38), (ecx));
                self.m.w32(esi.wrapping_add(0x3C), (edx));
                eax = esi;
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

    /// WA 0x555050 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_555050(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x555050, 0);
        let mut pc = 0x555050u32;
        loop {
            match pc {
            0x555050 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(esi, (0x669E88));
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(eax.wrapping_add(0x72F4)).wrapping_add(0xFFFFFFFF)); self.m.w32(eax.wrapping_add(0x72F4), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x72F4)); fl_b = addo;
                self.m.w32(esi, (0x669D1C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55506E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562820(&mut r) { self.gen_bt.push(0x55506E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555050, 0x55506E);
                fl_a = (((self.m.r8(esp.wrapping_add(8)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x55507E; continue; }
                pc = 0x555075;
                continue;
            }
            0x555075 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55507B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x55507B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555050, 0x55507B);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x55507E;
                continue;
            }
            0x55507E => {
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

    /// HandleMessage (vtable slot 2; the viewer's render message 3)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_555090(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x555090, 0);
        let mut pc = 0x555090u32;
        loop {
            match pc {
            0x555090 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = eax; fl_b = 3;
                eax = eax.wrapping_sub(3);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x55515C; continue; }
                pc = 0x5550A6;
                continue;
            }
            0x5550A6 => {
                fl_a = eax; fl_b = 2;
                eax = eax.wrapping_sub(2);
                if fl_a != fl_b { pc = 0x5551BB; continue; }
                pc = 0x5550AF;
                continue;
            }
            0x5550AF => {
                eax = self.m.r32(ecx.wrapping_add(0x38));
                let addo = eax;
                { let v = (self.m.r32(ecx.wrapping_add(0x30)).wrapping_add(eax)); self.m.w32(ecx.wrapping_add(0x30), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x30)); fl_b = addo;
                esi = self.m.r32(ecx.wrapping_add(0x3C));
                let addo = esi;
                { let v = (self.m.r32(ecx.wrapping_add(0x34)).wrapping_add(esi)); self.m.w32(ecx.wrapping_add(0x34), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x34)); fl_b = addo;
                eax = 0x4CCC;
                { let p = (eax as i32 as i64) * (self.m.r32(ecx.wrapping_add(0x40)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                eax = self.m.r32(ecx.wrapping_add(0x2C));
                self.m.w32(ecx.wrapping_add(0x3C), (esi));
                esi = self.m.r32(eax.wrapping_add(0x72EC));
                esi = esi.wrapping_mul(0x19660D);
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = 0x3C6EF35F;
                esi = esi.wrapping_add(0x3C6EF35F);
                fl_a = esi; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x72EC), (esi));
                eax = self.m.r32(ecx.wrapping_add(0x38));
                edx = esi;
                fl_c = (edx >> (16 - 1)) & 1;
                edx = (edx >> (0x10 & 31));
                fl_a = edx; fl_b = 0;
                eax = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x8000);
                edx = 0xCCCC;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                self.m.w32(ecx.wrapping_add(0x38), (eax));
                eax = self.m.r32(ecx.wrapping_add(0x3C));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                esi = esi & 0xFFFF;
                fl_a = esi; fl_b = 0;
                eax = esi.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x8000);
                edx = 0xCCCC;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                self.m.w32(ecx.wrapping_add(0x3C), (eax));
                eax = (((self.m.r16(ecx.wrapping_add(0x36)) as u32) as u16 as i16 as i32) as u32);
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(ecx.wrapping_add(0x2C));
                fl_a = eax; fl_b = self.m.r32(edx.wrapping_add(0x5E0));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x55514C; continue; }
                pc = 0x55513A;
                continue;
            }
            0x55513A => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(4));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x555143);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x555143); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555090, 0x555143);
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
            0x55514C => {
                let addo = 0x189;
                { let v = (self.m.r32(ecx.wrapping_add(0x44)).wrapping_add(0x189)); self.m.w32(ecx.wrapping_add(0x44), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x44)); fl_b = addo;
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
            0x55515C => {
                edi = self.m.r32(ecx.wrapping_add(0x2C));
                ebx = self.m.r32(edi.wrapping_add(0x8154));
                eax = self.m.r32(ecx.wrapping_add(0x3C));
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                esi = eax;
                let addo = self.m.r32(ecx.wrapping_add(0x34));
                esi = esi.wrapping_add(self.m.r32(ecx.wrapping_add(0x34)));
                fl_a = esi; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = esi;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = self.m.r32(edi.wrapping_add(0x5E0));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5551BB; continue; }
                pc = 0x555183;
                continue;
            }
            0x555183 => {
                eax = 0x189;
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(ecx.wrapping_add(0x44));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(0x44)));
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(ecx.wrapping_add(0x48));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ecx.wrapping_add(0x38));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(ecx.wrapping_add(0x30));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(0x30)));
                fl_a = eax; fl_b = addo;
                ecx = self.m.r32(edi.wrapping_add(0x524));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x150000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5551BB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542060(&mut r) { self.gen_bt.push(0x5551BB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555090, 0x5551BB);
                pc = 0x5551BB;
                continue;
            }
            0x5551BB => {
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

    /// WA 0x5551d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5551d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5551D0, 0);
        let mut pc = 0x5551D0u32;
        loop {
            match pc {
            0x5551D0 => {
                ecx = self.m.r32(eax.wrapping_add(0x2C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5551DB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5625a0(&mut r) { self.gen_bt.push(0x5551DB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5551D0, 0x5551DB);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(esi, (0x669EA4));
                self.m.w32(esi.wrapping_add(0x20), (0x16));
                let addo = 1;
                { let v = (self.m.r32(eax.wrapping_add(0x72FC)).wrapping_add(1)); self.m.w32(eax.wrapping_add(0x72FC), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x72FC)); fl_b = addo;
                edx = self.m.r32(edi.wrapping_add(4));
                self.m.w32(esi.wrapping_add(0x34), (edx));
                eax = self.m.r32(edi.wrapping_add(8));
                self.m.w32(esi.wrapping_add(0x38), (eax));
                ecx = self.m.r32(edi.wrapping_add(0xC));
                self.m.w32(esi.wrapping_add(0x3C), (ecx));
                edx = self.m.r32(edi.wrapping_add(0x10));
                self.m.w32(esi.wrapping_add(0x40), (edx));
                eax = self.m.r32(edi.wrapping_add(0x14));
                self.m.w32(esi.wrapping_add(0x4C), (eax));
                self.m.w32(esi.wrapping_add(0x44), (0));
                ecx = self.m.r32(edi.wrapping_add(0x18));
                self.m.w32(esi.wrapping_add(0x48), (ecx));
                edx = self.m.r32(edi);
                self.m.w32(esi.wrapping_add(0x30), (edx));
                self.m.w32(esi.wrapping_add(0x50), (0xF333));
                self.m.w32(esi.wrapping_add(0x54), (0xFFFFD99A));
                eax = esi;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x555240 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_555240(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x555240, 0);
        let mut pc = 0x555240u32;
        loop {
            match pc {
            0x555240 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(esi, (0x669EA4));
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(eax.wrapping_add(0x72FC)).wrapping_add(0xFFFFFFFF)); self.m.w32(eax.wrapping_add(0x72FC), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x72FC)); fl_b = addo;
                self.m.w32(esi, (0x669D1C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55525E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562820(&mut r) { self.gen_bt.push(0x55525E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555240, 0x55525E);
                fl_a = (((self.m.r8(esp.wrapping_add(8)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x55526E; continue; }
                pc = 0x555265;
                continue;
            }
            0x555265 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55526B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x55526B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555240, 0x55526B);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x55526E;
                continue;
            }
            0x55526E => {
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

    /// HandleMessage (vtable slot 2; the viewer's render message 3)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_555280(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x555280, 0);
        let mut pc = 0x555280u32;
        loop {
            match pc {
            0x555280 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ebp.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                fl_a = eax; fl_b = 3;
                eax = eax.wrapping_sub(3);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                if fl_a == fl_b { pc = 0x555335; continue; }
                pc = 0x55529A;
                continue;
            }
            0x55529A => {
                fl_a = eax; fl_b = 2;
                eax = eax.wrapping_sub(2);
                if fl_a != fl_b { pc = 0x555398; continue; }
                pc = 0x5552A3;
                continue;
            }
            0x5552A3 => {
                eax = self.m.r32(esi.wrapping_add(0x3C));
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x34)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x34), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x34)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x40));
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x38)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x38), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x38)); fl_b = addo;
                ecx = self.m.r32(esi.wrapping_add(0x54));
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(esi.wrapping_add(0x40), (ecx));
                ecx = self.m.r32(eax.wrapping_add(0x72EC));
                ecx = ecx.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                ecx = ecx.wrapping_add(0x3C6EF35F);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x72EC), (ecx));
                eax = self.m.r32(esi.wrapping_add(0x3C));
                edi = self.m.r32(esi.wrapping_add(0x50));
                edx = ecx;
                fl_c = (edx >> (16 - 1)) & 1;
                edx = (edx >> (0x10 & 31));
                fl_a = edx; fl_b = 0;
                eax = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x8000);
                { let p = (eax as i32 as i64) * (edi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(esi.wrapping_add(0x40));
                self.m.w32(esi.wrapping_add(0x3C), (eax));
                ecx = ecx & 0xFFFF;
                fl_a = ecx; fl_b = 0;
                eax = ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(0x8000);
                { let p = (eax as i32 as i64) * (edi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x40), (eax));
                eax = self.m.r32(esi.wrapping_add(0x48));
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x44)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x44), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x44)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x44));
                eax = eax & 0xFFFF0000;
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x555398; continue; }
                pc = 0x555321;
                continue;
            }
            0x555321 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55532C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55532C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555280, 0x55532C);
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
            0x555335 => {
                edi = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(edi.wrapping_add(0x8154));
                eax = self.m.r32(esi.wrapping_add(0x48));
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esi.wrapping_add(0x44));
                eax = eax.wrapping_add(self.m.r32(esi.wrapping_add(0x44)));
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = eax;
                edx = edx & 0xFFFF0000;
                fl_a = edx; fl_b = 0;
                fl_a = edx; fl_b = 0x10000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x555398; continue; }
                pc = 0x55535D;
                continue;
            }
            0x55535D => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x4C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x40));
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esi.wrapping_add(0x38));
                eax = eax.wrapping_add(self.m.r32(esi.wrapping_add(0x38)));
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = self.m.r32(esi.wrapping_add(0x3C));
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ecx = self.m.r32(esi.wrapping_add(0x30));
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esi.wrapping_add(0x34));
                eax = eax.wrapping_add(self.m.r32(esi.wrapping_add(0x34)));
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x18));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(edi.wrapping_add(0x524));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x555398);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542060(&mut r) { self.gen_bt.push(0x555398); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555280, 0x555398);
                pc = 0x555398;
                continue;
            }
            0x555398 => {
                edx = self.m.r32(ebp.wrapping_add(0x14));
                eax = self.m.r32(ebp.wrapping_add(0x10));
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5553AC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562f30(&mut r) { self.gen_bt.push(0x5553AC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555280, 0x5553AC);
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

    /// WA 0x5553c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5553c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5553C0, 0);
        let mut pc = 0x5553C0u32;
        loop {
            match pc {
            0x5553C0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = 0x60D2F6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(eax.wrapping_add(0x2C));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x14));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5553EC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5625a0(&mut r) { self.gen_bt.push(0x5553EC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5553C0, 0x5553EC);
                edx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (edx));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(ebx, (0x669EC0));
                self.m.w32(ebx.wrapping_add(0x204), (0x669CFC));
                self.m.w32(ebx.wrapping_add(0x214), (ebx));
                self.m.w32(ebx.wrapping_add(0x208), (eax));
                ebp = self.m.r32(esp.wrapping_add(0x1BC));
                self.m.w8(esp.wrapping_add(0x18), (1) as u8);
                eax = self.m.r32(ebp.wrapping_add(0x18));
                self.m.w32(ebx.wrapping_add(0x30), (edx));
                self.m.w32(ebx.wrapping_add(0x34), (edx));
                edx = self.m.r32(ebp.wrapping_add(0x10));
                fl_c = ((edx as u64) >> (32 - 10)) as u32 & 1;
                edx = edx.wrapping_shl(0xA & 31);
                fl_a = edx; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edi = ebx.wrapping_add(0x44);
                ecx = 0x65;
                esi = esp.wrapping_add(0x28);
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                self.m.w32(ebx.wrapping_add(0x38), (eax));
                eax = self.m.r32(ebx.wrapping_add(0x4C));
                edi = ebx.wrapping_add(0x1D8);
                ecx = 0xB;
                esi = ebp;
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                ecx = self.m.r32(ebx.wrapping_add(0x50));
                eax = eax.wrapping_mul(ecx);
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = self.m.r32(ebx.wrapping_add(0x5C)); fl_b = 2;
                esi = 0xFF300000;
                self.m.w32(ebx.wrapping_add(0x20), (0x11));
                self.m.w32(ebx.wrapping_add(0x3C), (esi));
                self.m.w32(esp.wrapping_add(0x28), (eax));
                self.m.w32(ebx.wrapping_add(0x40), (eax));
                if fl_a != fl_b { pc = 0x5554A1; continue; }
                pc = 0x55547B;
                continue;
            }
            0x55547B => {
                fl_a = self.m.r32(ebx.wrapping_add(0xA0)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5554A1; continue; }
                pc = 0x555484;
                continue;
            }
            0x555484 => {
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                eax = 0x55555556;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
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
                self.m.w32(ebx.wrapping_add(0x40), (ecx));
                pc = 0x55551E;
                continue;
            }
            0x5554A1 => {
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(edx.wrapping_add(0x528));
                edx = self.m.r32(ecx.wrapping_add(0x22C));
                self.m.w32(esp.wrapping_add(0x24), (edx));
                edx = self.m.r32(esp.wrapping_add(0x1BC));
                edi = self.m.r32(edx.wrapping_add(0x1C));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi; fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5554F0; continue; }
                pc = 0x5554C6;
                continue;
            }
            0x5554C6 => {
                edx = self.m.r32(ebx.wrapping_add(0x54));
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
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
                pc = 0x5554E0;
                continue;
            }
            0x5554E0 => {
                let addo = self.m.r32(esp.wrapping_add(0x24));
                ecx = ecx.wrapping_add(self.m.r32(esp.wrapping_add(0x24)));
                fl_a = ecx; fl_b = addo;
                let addo = eax;
                ebp = ebp.wrapping_add(eax);
                fl_a = ebp; fl_b = addo;
                let addo = ecx;
                esi = esi.wrapping_add(ecx);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5554E0; continue; }
                pc = 0x5554EC;
                continue;
            }
            0x5554EC => {
                eax = self.m.r32(esp.wrapping_add(0x28));
                pc = 0x5554F0;
                continue;
            }
            0x5554F0 => {
                let addo = eax;
                ebp = ebp.wrapping_add(eax);
                fl_a = ebp; fl_b = addo;
                eax = self.m.r32(ebx.wrapping_add(0x50));
                ecx = eax.wrapping_mul(4);
                eax = 0x55555556;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x40), (ebp));
                fl_a = ebp; fl_b = eax;
                ebp = self.m.r32(esp.wrapping_add(0x1BC));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x55551E; continue; }
                pc = 0x55551B;
                continue;
            }
            0x55551B => {
                self.m.w32(ebx.wrapping_add(0x40), (eax));
                pc = 0x55551E;
                continue;
            }
            0x55551E => {
                eax = self.m.r32(ebx.wrapping_add(0x58));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x555557; continue; }
                pc = 0x555525;
                continue;
            }
            0x555525 => {
                fl_a = eax; fl_b = 0x34;
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x555551; continue; }
                pc = 0x555538;
                continue;
            }
            0x555538 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55553E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546e20(&mut r) { self.gen_bt.push(0x55553E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5553C0, 0x55553E);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x555557; continue; }
                pc = 0x555542;
                continue;
            }
            0x555542 => {
                esi = ebx.wrapping_add(0x204);
                edx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55554F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546f10(&mut r) { self.gen_bt.push(0x55554F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5553C0, 0x55554F);
                pc = 0x555557;
                continue;
            }
            0x555551 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x555557);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546e20(&mut r) { self.gen_bt.push(0x555557); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5553C0, 0x555557);
                pc = 0x555557;
                continue;
            }
            0x555557 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = 0xFFFFFFF4;
                fl_a = self.m.r32(eax.wrapping_add(0x5DC)); fl_b = ecx;
                edx = 0xC;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x555572; continue; }
                pc = 0x55556C;
                continue;
            }
            0x55556C => {
                self.m.w32(eax.wrapping_add(0x5DC), (edx));
                pc = 0x555572;
                continue;
            }
            0x555572 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x7E48)); fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x555583; continue; }
                pc = 0x55557D;
                continue;
            }
            0x55557D => {
                self.m.w32(eax.wrapping_add(0x7E48), (edx));
                pc = 0x555583;
                continue;
            }
            0x555583 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x48)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5555C9; continue; }
                pc = 0x555589;
                continue;
            }
            0x555589 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebx.wrapping_add(0x4C)); fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5555BE; continue; }
                pc = 0x555590;
                continue;
            }
            0x555590 => {
                ecx = self.m.r32(ebx.wrapping_add(0x50));
                eax = self.m.r32(ebx.wrapping_add(0x4C));
                eax = eax.wrapping_mul(ecx);
                ecx = ecx.wrapping_mul(esi);
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                let addo = self.m.r32(ebp.wrapping_add(0x18));
                ecx = ecx.wrapping_add(self.m.r32(ebp.wrapping_add(0x18)));
                fl_a = ecx; fl_b = addo;
                self.m.w32(ebx.wrapping_add(0x38), (ecx));
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5555B6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_555800(&mut r) { self.gen_bt.push(0x5555B6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5553C0, 0x5555B6);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = self.m.r32(ebx.wrapping_add(0x4C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x555590; continue; }
                pc = 0x5555BE;
                continue;
            }
            0x5555BE => {
                eax = self.m.r32(ebx);
                edx = self.m.r32(eax.wrapping_add(4));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5555C9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5555C9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5553C0, 0x5555C9);
                pc = 0x5555C9;
                continue;
            }
            0x5555C9 => {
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
                esp = esp.wrapping_add(0x1A4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5555e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5555e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5555E0, 0);
        let mut pc = 0x5555E0u32;
        loop {
            match pc {
            0x5555E0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                ecx = esi.wrapping_add(0x204);
                self.m.w32(esi, (0x669EC0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5555F4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5465b0(&mut r) { self.gen_bt.push(0x5555F4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5555E0, 0x5555F4);
                ecx = esi;
                self.m.w32(esi, (0x669D1C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x555601);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562820(&mut r) { self.gen_bt.push(0x555601); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5555E0, 0x555601);
                fl_a = (((self.m.r8(esp.wrapping_add(8)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x555611; continue; }
                pc = 0x555608;
                continue;
            }
            0x555608 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55560E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x55560E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5555E0, 0x55560E);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x555611;
                continue;
            }
            0x555611 => {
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

    /// WA 0x555630 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_555630(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x555630, 0);
        let mut pc = 0x555630u32;
        loop {
            match pc {
            0x555630 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x555639);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5469c0(&mut r) { self.gen_bt.push(0x555639); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555630, 0x555639);
                eax = self.m.r32(edi.wrapping_add(0x2C));
                self.m.w32(edi, (0x669EC0));
                self.m.w32(edi.wrapping_add(0x204), (0x669CFC));
                self.m.w32(edi.wrapping_add(0x214), (edi));
                self.m.w32(edi.wrapping_add(0x208), (eax));
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0xFFFFFFFF;
                eax = self.m.r32(esi.wrapping_add(0xC));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5556E9; continue; }
                pc = 0x55566E;
                continue;
            }
            0x55566E => {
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
                ecx = self.m.r32(eax.wrapping_add(8));
                self.m.w32(edi.wrapping_add(0x38), (ecx));
                edx = self.m.r32(eax.wrapping_add(0xC));
                self.m.w32(edi.wrapping_add(0x3C), (edx));
                ecx = self.m.r32(eax.wrapping_add(0x10));
                self.m.w32(edi.wrapping_add(0x40), (ecx));
                edx = self.m.r32(eax.wrapping_add(0x14));
                self.m.w32(edi.wrapping_add(0x44), (edx));
                ecx = self.m.r32(esi.wrapping_add(0xC));
                eax = self.m.r32(esi);
                let addo = 0x1B;
                ecx = ecx.wrapping_add(0x1B);
                fl_a = ecx; fl_b = addo;
                ecx = ecx & 0xFFFFFFFC;
                fl_a = ecx; fl_b = 0;
                self.m.w32(esi.wrapping_add(0xC), (ecx));
                eax = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)));
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esi.wrapping_add(0xC), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5556BA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5238e0(&mut r) { self.gen_bt.push(0x5556BA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555630, 0x5556BA);
                self.m.w32(edi.wrapping_add(0x48), (eax));
                eax = self.m.r32(esi.wrapping_add(0xC));
                ecx = self.m.r32(esi);
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                { let v = 0x1B8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi.wrapping_add(0x4C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0xC), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5556DC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5556DC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555630, 0x5556DC);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                let addo = 0x1B8;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(0x1B8)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = edi;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5556E9 => {
                ecx = self.m.r32(esi);
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                { let v = 0x1D4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi.wrapping_add(0x30);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0xC), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x555705);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x555705); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555630, 0x555705);
                let addo = 0x1D4;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(0x1D4)); self.m.w32(esi.wrapping_add(0xC), v); }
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

    /// WA 0x555720 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_555720(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x555720, 0);
        let mut pc = 0x555720u32;
        loop {
            match pc {
            0x555720 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0xC));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55572F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562710(&mut r) { self.gen_bt.push(0x55572F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555720, 0x55572F);
                ecx = self.m.r32(esi.wrapping_add(0xC));
                eax = self.m.r32(esi);
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)), (2) as u8);
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0xC));
                edx = self.m.r32(esi);
                self.m.w8(eax.wrapping_add(edx.wrapping_mul(1)), (0x11) as u8);
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0xC));
                self.m.w32(esi.wrapping_add(8), (eax));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0xFFFFFFFF;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5557DD; continue; }
                pc = 0x55575E;
                continue;
            }
            0x55575E => {
                edx = ebx.wrapping_add(0x30);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x18;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55576C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x55576C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555720, 0x55576C);
                eax = self.m.r32(ebx.wrapping_add(0x48));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x555774);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523850(&mut r) { self.gen_bt.push(0x555774); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555720, 0x555774);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55577C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460b0(&mut r) { self.gen_bt.push(0x55577C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555720, 0x55577C);
                eax = ebx.wrapping_add(0x4C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x14;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55578A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x55578A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555720, 0x55578A);
                fl_a = self.m.r32(ebx.wrapping_add(0x5C)); fl_b = 2;
                if fl_a != fl_b { pc = 0x5557B5; continue; }
                pc = 0x555790;
                continue;
            }
            0x555790 => {
                ecx = ebx.wrapping_add(0x60);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55579B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5085c0(&mut r) { self.gen_bt.push(0x55579B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555720, 0x55579B);
                let addo = 0x1D8;
                ebx = ebx.wrapping_add(0x1D8);
                fl_a = ebx; fl_b = addo;
                edi = 0x2C;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5557AC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x5557AC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555720, 0x5557AC);
                eax = edi.wrapping_sub(0x2B);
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
            0x5557B5 => {
                edx = ebx.wrapping_add(0x60);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x178;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5557C3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x5557C3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555720, 0x5557C3);
                let addo = 0x1D8;
                ebx = ebx.wrapping_add(0x1D8);
                fl_a = ebx; fl_b = addo;
                edi = 0x2C;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5557D4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x5557D4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555720, 0x5557D4);
                eax = edi.wrapping_sub(0x2B);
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
            0x5557DD => {
                let addo = 0x30;
                ebx = ebx.wrapping_add(0x30);
                fl_a = ebx; fl_b = addo;
                edi = 0x1D4;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5557EB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x5557EB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555720, 0x5557EB);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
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

    /// WA 0x555800 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_555800(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x555800, 0);
        let mut pc = 0x555800u32;
        loop {
            match pc {
            0x555800 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60D2C8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x30;
                esp = esp.wrapping_sub(0x30);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                ecx = self.m.r32(esi.wrapping_add(0x1DC));
                eax = self.m.r32(esi.wrapping_add(0x1D8));
                edx = self.m.r32(esi.wrapping_add(0x38));
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                ecx = self.m.r32(esi.wrapping_add(0x1E8));
                ecx = ecx.wrapping_mul(self.m.r32(esi.wrapping_add(0x54)));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                eax = self.m.r32(esi.wrapping_add(0x3C));
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                self.m.w32(esp.wrapping_add(0x18), (edx));
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ecx = self.m.r32(esi.wrapping_add(0x1F0));
                eax = self.m.r32(esi.wrapping_add(0x1FC));
                fl_c = (((edx as i32) >> (3 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (3 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = edx;
                fl_c = (edi >> (31 - 1)) & 1;
                edi = (edi >> (0x1F & 31));
                fl_a = edi; fl_b = 0;
                let addo = edx;
                edi = edi.wrapping_add(edx);
                fl_a = edi; fl_b = addo;
                edx = self.m.r32(esi.wrapping_add(0x1F4));
                self.m.w32(esp.wrapping_add(0x2C), (ecx));
                ecx = self.m.r32(esi.wrapping_add(0x200));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x30), (edx));
                self.m.w32(esp.wrapping_add(0x3C), (ecx));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                edx = ebx.wrapping_add(0x19);
                self.m.w32(esp.wrapping_add(0x28), (edi));
                self.m.w32(esp.wrapping_add(0x2C), (ebx));
                self.m.w32(esp.wrapping_add(0x38), (ebx));
                self.m.w32(esp.wrapping_add(0x3C), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55589C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x55589C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555800, 0x55589C);
                ebp = eax;
                eax = self.m.r32(esi.wrapping_add(0x5C));
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                if fl_a == fl_b { pc = 0x5559C9; continue; }
                pc = 0x5558A9;
                continue;
            }
            0x5558A9 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x555965; continue; }
                pc = 0x5558B2;
                continue;
            }
            0x5558B2 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x555A06; continue; }
                pc = 0x5558BB;
                continue;
            }
            0x5558BB => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x72A4));
                let addo = 7;
                ecx = ecx.wrapping_add(7);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 0x2BC;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55590F; continue; }
                pc = 0x5558CF;
                continue;
            }
            0x5558CF => {
                edx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x3C;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x555A06; continue; }
                pc = 0x5558DF;
                continue;
            }
            0x5558DF => {
                { let v = 0x70F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax.wrapping_add(0x4624), (6));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5558F3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x5558F3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555800, 0x5558F3);
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(ecx.wrapping_add(0x7EF4), (eax));
                ecx = self.m.r32(esp.wrapping_add(0x40));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x3C;
                esp = esp.wrapping_add(0x3C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x55590F => {
                { let v = 0x40C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x555919);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x555919); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555800, 0x555919);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x3EC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55592A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x55592A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555800, 0x55592A);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x10), (edi));
                fl_a = edi; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x48), (2));
                if fl_a == fl_b { pc = 0x555A06; continue; }
                pc = 0x555941;
                continue;
            }
            0x555941 => {
                edx = esp.wrapping_add(0x14);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x60;
                esi = esi.wrapping_add(0x60);
                fl_a = esi; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x555952);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_507d10(&mut r) { self.gen_bt.push(0x555952); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555800, 0x555952);
                ecx = self.m.r32(esp.wrapping_add(0x40));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x3C;
                esp = esp.wrapping_add(0x3C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x555965 => {
                { let v = 0x17C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55596F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x55596F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555800, 0x55596F);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x15C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x555981);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x555981); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555800, 0x555981);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x10), (ebx));
                fl_a = ebx & ebx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x48), (1));
                if fl_a == 0 { pc = 0x555A06; continue; }
                pc = 0x555994;
                continue;
            }
            0x555994 => {
                eax = self.m.r32(esp.wrapping_add(0x20));
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                edx = self.m.r32(esi.wrapping_add(0x1DC));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x1D8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5559B6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51feb0(&mut r) { self.gen_bt.push(0x5559B6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555800, 0x5559B6);
                ecx = self.m.r32(esp.wrapping_add(0x40));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x3C;
                esp = esp.wrapping_add(0x3C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5559C9 => {
                { let v = 0x1BC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5559D3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5559D3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555800, 0x5559D3);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x19C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5559E4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5559E4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555800, 0x5559E4);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x10), (edi));
                fl_a = edi; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x48), (ebx));
                if fl_a == fl_b { pc = 0x555A06; continue; }
                pc = 0x5559F3;
                continue;
            }
            0x5559F3 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x1C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x60;
                esi = esi.wrapping_add(0x60);
                fl_a = esi; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x555A06);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_506660(&mut r) { self.gen_bt.push(0x555A06); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555800, 0x555A06);
                pc = 0x555A06;
                continue;
            }
            0x555A06 => {
                ecx = self.m.r32(esp.wrapping_add(0x40));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x3C;
                esp = esp.wrapping_add(0x3C);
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
    pub(in crate::wa) fn f_555a20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x555A20, 0);
        let mut pc = 0x555A20u32;
        loop {
            match pc {
            0x555A20 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = eax; fl_b = 2;
                eax = eax.wrapping_sub(2);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                if fl_a == fl_b { pc = 0x555AC6; continue; }
                pc = 0x555A38;
                continue;
            }
            0x555A38 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x555B4A; continue; }
                pc = 0x555A41;
                continue;
            }
            0x555A41 => {
                ecx = self.m.r32(esi.wrapping_add(0x1E8));
                eax = self.m.r32(esi.wrapping_add(0x50));
                edi = self.m.r32(esi.wrapping_add(0x2C));
                eax = eax.wrapping_mul(ecx);
                ebx = self.m.r32(edi.wrapping_add(0x8150));
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                ecx = eax;
                let addo = self.m.r32(esi.wrapping_add(0x38));
                ecx = ecx.wrapping_add(self.m.r32(esi.wrapping_add(0x38)));
                fl_a = ecx; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = 0x4000;
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esi.wrapping_add(0x30));
                eax = eax.wrapping_add(self.m.r32(esi.wrapping_add(0x30)));
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x1E8)); fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x555AA5; continue; }
                pc = 0x555A7F;
                continue;
            }
            0x555A7F => {
                eax = self.m.r32(esi.wrapping_add(0x48));
                eax = eax | 0x40000;
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x3C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(edi.wrapping_add(0x524));
                { let v = 0x40000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x555A9C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542060(&mut r) { self.gen_bt.push(0x555A9C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555A20, 0x555A9C);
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
            0x555AA5 => {
                edx = self.m.r32(esi.wrapping_add(0x48));
                eax = self.m.r32(esi.wrapping_add(0x3C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(edi.wrapping_add(0x524));
                { let v = 0x40000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x555ABD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542060(&mut r) { self.gen_bt.push(0x555ABD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555A20, 0x555ABD);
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
            0x555AC6 => {
                fl_a = self.m.r32(esi.wrapping_add(0x34)); fl_b = 0;
                if fl_a != fl_b { pc = 0x555AF9; continue; }
                pc = 0x555ACC;
                continue;
            }
            0x555ACC => {
                ecx = self.m.r32(esi.wrapping_add(0x38));
                eax = ecx;
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x1F0));
                eax = eax.wrapping_sub(self.m.r32(esi.wrapping_add(0x1F0)));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x40));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x555AE8; continue; }
                pc = 0x555AE1;
                continue;
            }
            0x555AE1 => {
                self.m.w32(esi.wrapping_add(0x34), (1));
                pc = 0x555AE8;
                continue;
            }
            0x555AE8 => {
                edx = self.m.r32(esi.wrapping_add(0x3C));
                { let v = 7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x555AF3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547d10(&mut r) { self.gen_bt.push(0x555AF3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555A20, 0x555AF3);
                fl_a = self.m.r32(esi.wrapping_add(0x34)); fl_b = 0;
                if fl_a == fl_b { pc = 0x555B0A; continue; }
                pc = 0x555AF9;
                continue;
            }
            0x555AF9 => {
                fl_a = self.m.r32(esi.wrapping_add(0x4C)); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x555B53; continue; }
                pc = 0x555AFF;
                continue;
            }
            0x555AFF => {
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x555B06);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_555800(&mut r) { self.gen_bt.push(0x555B06); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555A20, 0x555B06);
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(esi.wrapping_add(0x4C)).wrapping_add(0xFFFFFFFF)); self.m.w32(esi.wrapping_add(0x4C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x4C)); fl_b = addo;
                pc = 0x555B0A;
                continue;
            }
            0x555B0A => {
                eax = self.m.r32(esi.wrapping_add(0x1E8));
                eax = eax.wrapping_mul(self.m.r32(esi.wrapping_add(0x50)));
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x38)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x38), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x38)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x2C));
                let addo = 0x4000;
                { let v = (self.m.r32(esi.wrapping_add(0x30)).wrapping_add(0x4000)); self.m.w32(esi.wrapping_add(0x30), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x30)); fl_b = addo;
                ecx = 0xFFFFFFF4;
                fl_a = self.m.r32(eax.wrapping_add(0x5DC)); fl_b = ecx;
                edx = 0xC;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x555B39; continue; }
                pc = 0x555B33;
                continue;
            }
            0x555B33 => {
                self.m.w32(eax.wrapping_add(0x5DC), (edx));
                pc = 0x555B39;
                continue;
            }
            0x555B39 => {
                esi = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(esi.wrapping_add(0x7E48)); fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x555B4A; continue; }
                pc = 0x555B44;
                continue;
            }
            0x555B44 => {
                self.m.w32(esi.wrapping_add(0x7E48), (edx));
                pc = 0x555B4A;
                continue;
            }
            0x555B4A => {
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
            0x555B53 => {
                eax = self.m.r32(esi.wrapping_add(0x1E8));
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x555B68; continue; }
                pc = 0x555B5D;
                continue;
            }
            0x555B5D => {
                fl_a = self.m.r32(esi.wrapping_add(0x38)); fl_b = 0xFC000000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x555B81; continue; }
                pc = 0x555B66;
                continue;
            }
            0x555B66 => {
                fl_a = eax & eax; fl_b = 0;
                pc = 0x555B68;
                continue;
            }
            0x555B68 => {
                if (fl_a as i32) <= 0 { pc = 0x555B0A; continue; }
                pc = 0x555B6A;
                continue;
            }
            0x555B6A => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x77C0));
                let addo = 0x400;
                ecx = ecx.wrapping_add(0x400);
                fl_a = ecx; fl_b = addo;
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x38)); fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x555B0A; continue; }
                pc = 0x555B81;
                continue;
            }
            0x555B81 => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = (((self.m.r8(edx.wrapping_add(0x7E2A)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x555B97; continue; }
                pc = 0x555B8D;
                continue;
            }
            0x555B8D => {
                edx = 0xC;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x555B97);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547ed0(&mut r) { self.gen_bt.push(0x555B97); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555A20, 0x555B97);
                pc = 0x555B97;
                continue;
            }
            0x555B97 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(4));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x555BA2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x555BA2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555A20, 0x555BA2);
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

    /// WA 0x555bb0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_555bb0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x555BB0, 0);
        let mut pc = 0x555BB0u32;
        loop {
            match pc {
            0x555BB0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x611880; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                eax = self.m.r32(esp.wrapping_add(0x1C));
                ecx = self.m.r32(eax.wrapping_add(0x2C));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x24));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x555BDF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5625a0(&mut r) { self.gen_bt.push(0x555BDF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555BB0, 0x555BDF);
                edi = self.m.r32(esp.wrapping_add(0x30));
                edx = self.m.r32(esp.wrapping_add(0x34));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x20), (ebx));
                self.m.w32(esi.wrapping_add(0x30), (0x669E20));
                self.m.w32(esi, (0x669EE4));
                self.m.w32(esi.wrapping_add(0x30), (0x669F00));
                self.m.w32(esi.wrapping_add(0x218), (ebx));
                self.m.w32(esi.wrapping_add(0x3AC), (ebx));
                self.m.w32(esi.wrapping_add(0x20), (0xA));
                self.m.w32(esi.wrapping_add(0x38), (edi));
                self.m.w32(esi.wrapping_add(0x3C), (ebx));
                self.m.w32(esi.wrapping_add(0x5C), (ebx));
                eax = (((self.m.r8(edx) as u32) as u8 as i8 as i32) as u32);
                ecx = edi;
                ecx = ecx.wrapping_mul(0xBB8);
                self.m.w32(esi.wrapping_add(0x40), (eax));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(esi.wrapping_add(0x4C), (ebx));
                self.m.w32(esi.wrapping_add(0x44), (ebx));
                self.m.w32(esi.wrapping_add(0x48), (ebx));
                self.m.w32(esi.wrapping_add(0x60), (ebx));
                self.m.w32(esi.wrapping_add(0x64), (ebx));
                ebp = self.m.r32(eax.wrapping_add(0x24));
                ecx = (self.m.r8(ecx.wrapping_add(ebp.wrapping_mul(1)).wrapping_sub(0x767)) as u32);
                self.m.w32(esi.wrapping_add(0x50), (ecx));
                self.m.w32(esi.wrapping_add(0x58), (ebx));
                self.m.w32(esi.wrapping_add(0x78), (ebx));
                self.m.w32(esi.wrapping_add(0x54), (ebx));
                self.m.w32(esi.wrapping_add(0x84), (ebx));
                self.m.w32(esi.wrapping_add(0x80), (ebx));
                self.m.w32(esi.wrapping_add(0x68), (ebx));
                self.m.w32(esi.wrapping_add(0x6C), (ebx));
                self.m.w32(esi.wrapping_add(0x70), (ebx));
                self.m.w32(esi.wrapping_add(0x74), (ebx));
                eax = self.m.r32(eax.wrapping_add(0x24));
                ecx = self.m.r32(eax.wrapping_add(0xD778));
                fl_a = ecx; fl_b = 0x4D;
                ecx = ecx.wrapping_sub(0x4D);
                fl_a = ecx; fl_b = 0x10;
                if fl_a >= fl_b { pc = 0x555CA4; continue; }
                pc = 0x555C7D;
                continue;
            }
            0x555C7D => {
                ecx = ebx.wrapping_add(1);
                pc = 0x555C80;
                continue;
            }
            0x555C80 => {
                eax = self.m.r32(esi.wrapping_add(0x218));
                ebp = eax.wrapping_add(1);
                fl_a = ebp; fl_b = 0x64;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x555C9C; continue; }
                pc = 0x555C8E;
                continue;
            }
            0x555C8E => {
                self.m.w32(esi.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x88), (ecx));
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0x218)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0x218), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x218)); fl_b = addo;
                pc = 0x555C9C;
                continue;
            }
            0x555C9C => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 8;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x555C80; continue; }
                pc = 0x555CA4;
                continue;
            }
            0x555CA4 => {
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(edx.wrapping_add(0xBB4)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a <= fl_b { pc = 0x555D3F; continue; }
                pc = 0x555CB2;
                continue;
            }
            0x555CB2 => {
                let addo = 0xA74;
                edx = edx.wrapping_add(0xA74);
                fl_a = edx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x10), (ebx));
                self.m.w32(esp.wrapping_add(0x2C), (edx));
                pc = 0x555CC0;
                continue;
            }
            0x555CC0 => {
                { let v = 0x41C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x555CCA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x555CCA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555BB0, 0x555CCA);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x3FC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x555CDB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x555CDB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555BB0, 0x555CDB);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (edi));
                fl_a = edi; fl_b = ebx;
                self.m.w8(esp.wrapping_add(0x20), (1) as u8);
                if fl_a == fl_b { pc = 0x555D00; continue; }
                pc = 0x555CEB;
                continue;
            }
            0x555CEB => {
                edx = self.m.r32(esp.wrapping_add(0x2C));
                ecx = self.m.r32(esp.wrapping_add(0x30));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_add(1);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x555D00);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50bfb0(&mut r) { self.gen_bt.push(0x555D00); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555BB0, 0x555D00);
                pc = 0x555D00;
                continue;
            }
            0x555D00 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                let addo = 0x28;
                { let v = (self.m.r32(esp.wrapping_add(0x2C)).wrapping_add(0x28)); self.m.w32(esp.wrapping_add(0x2C), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x2C)); fl_b = addo;
                self.m.w8(esp.wrapping_add(0x20), ((ebx & 0xFF)) as u8);
                edx = self.m.r32(esi.wrapping_add(0x38));
                edx = edx.wrapping_mul(0x51C);
                let addo = self.m.r32(esi.wrapping_add(0x2C));
                edx = edx.wrapping_add(self.m.r32(esi.wrapping_add(0x2C)));
                fl_a = edx; fl_b = addo;
                let addo = 0x9C;
                eax = eax.wrapping_add(0x9C);
                fl_a = eax; fl_b = addo;
                self.m.w32(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x411C), (ebx));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                eax = self.m.r32(esp.wrapping_add(0x34));
                ecx = (self.m.r8(eax.wrapping_add(0xBB4)) as u32);
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = ebp; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x555CC0; continue; }
                pc = 0x555D3B;
                continue;
            }
            0x555D3B => {
                edi = self.m.r32(esp.wrapping_add(0x30));
                pc = 0x555D3F;
                continue;
            }
            0x555D3F => {
                edx = self.m.r32(esi.wrapping_add(0x38));
                ebp = self.m.r32(esi.wrapping_add(0x24));
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                { let v = 0x30; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x3E4), (ebx));
                self.m.w32(esi.wrapping_add(0x3E8), (ebx));
                self.m.w32(esi.wrapping_add(0x3D4), (ebx));
                self.m.w32(esi.wrapping_add(0x3D8), (ebx));
                self.m.w32(esi.wrapping_add(0x3DC), (ebx));
                self.m.w32(esi.wrapping_add(0x3F4), (eax));
                self.m.w32(esi.wrapping_add(0x3F8), (eax));
                self.m.w32(esi.wrapping_add(0x3FC), (eax));
                self.m.w32(esi.wrapping_add(0x3EC), (1));
                self.m.w32(esi.wrapping_add(0x3F0), (ebx));
                self.m.w32(esi.wrapping_add(0x400), (ebx));
                self.m.w32(esi.wrapping_add(0x40C), (ebx));
                self.m.w32(esi.wrapping_add(0x410), (ebx));
                self.m.w32(esi.wrapping_add(0x420), (ebx));
                self.m.w32(esi.wrapping_add(0x34), (edx));
                self.m.w32(esi.wrapping_add(0x3D0), (ebx));
                self.m.w32(esi.wrapping_add(0x3E0), (ebx));
                self.m.w32(esi.wrapping_add(0x1C), (0x15));
                self.m.w32(esi.wrapping_add(0x18), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x555DC0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x555DC0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555BB0, 0x555DC0);
                ecx = edi;
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                self.m.w32(eax, (ebx));
                self.m.w32(eax.wrapping_add(4), (ebx));
                ecx = ecx.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x15);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                ecx = ecx & 0x800000FF;
                fl_a = ecx; fl_b = 0;
                self.m.w32(eax.wrapping_add(8), (ebx));
                self.m.w32(eax.wrapping_add(0xC), (ebx));
                if (fl_a as i32) >= 0 { pc = 0x555DE7; continue; }
                pc = 0x555DDF;
                continue;
            }
            0x555DDF => {
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                ecx = ecx | 0xFFFFFF00;
                fl_a = ecx; fl_b = 0;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = 0;
                pc = 0x555DE7;
                continue;
            }
            0x555DE7 => {
                edx = self.m.r32(ebp.wrapping_add(ecx.wrapping_mul(4)));
                self.m.w32(eax.wrapping_add(8), (edi));
                self.m.w32(eax.wrapping_add(0xC), (esi));
                self.m.w32(eax, (edx));
                self.m.w32(eax.wrapping_add(4), (0x15));
                self.m.w32(ebp.wrapping_add(ecx.wrapping_mul(4)), (eax));
                ecx = self.m.r32(esp.wrapping_add(0x18));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x555e20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_555e20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x555E20, 0);
        let mut pc = 0x555E20u32;
        loop {
            match pc {
            0x555E20 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x555E28);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_556030(&mut r) { self.gen_bt.push(0x555E28); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555E20, 0x555E28);
                fl_a = (((self.m.r8(esp.wrapping_add(8)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x555E38; continue; }
                pc = 0x555E2F;
                continue;
            }
            0x555E2F => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x555E35);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x555E35); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555E20, 0x555E35);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x555E38;
                continue;
            }
            0x555E38 => {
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

    /// WA 0x555e40 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_555e40(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x555E40, 0);
        let mut pc = 0x555E40u32;
        loop {
            match pc {
            0x555E40 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x555E49);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5469c0(&mut r) { self.gen_bt.push(0x555E49); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555E40, 0x555E49);
                self.m.w32(edi.wrapping_add(0x30), (0x669E20));
                self.m.w32(edi, (0x669EE4));
                self.m.w32(edi.wrapping_add(0x30), (0x669F00));
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(edi.wrapping_add(0x218), (eax));
                self.m.w32(edi.wrapping_add(0x3AC), (eax));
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
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x4D;
                edx = edi.wrapping_add(0x38);
                self.m.w32(esi.wrapping_add(0xC), (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x555EA3; continue; }
                pc = 0x555E91;
                continue;
            }
            0x555E91 => {
                { let v = 0x50; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x555E9A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x555E9A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555E40, 0x555E9A);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                let addo = 0x50;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(0x50)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                pc = 0x555EB9;
                continue;
            }
            0x555EA3 => {
                { let v = 0x378; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x555EAF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x555EAF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555E40, 0x555EAF);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                let addo = 0x378;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(0x378)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                pc = 0x555EB9;
                continue;
            }
            0x555EB9 => {
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x555EC0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5560b0(&mut r) { self.gen_bt.push(0x555EC0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555E40, 0x555EC0);
                eax = self.m.r32(esi.wrapping_add(0x20));
                ecx = self.m.r32(esi.wrapping_add(0x14));
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x20), (eax));
                ecx = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)));
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x20), (eax));
                self.m.w32(edi.wrapping_add(0x3EC), (ecx));
                eax = self.m.r32(esi.wrapping_add(0x20));
                edx = self.m.r32(esi.wrapping_add(0x14));
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x20), (eax));
                ecx = self.m.r32(eax.wrapping_add(edx.wrapping_mul(1)));
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x20), (eax));
                self.m.w32(edi.wrapping_add(0x3F0), (ecx));
                eax = self.m.r32(esi.wrapping_add(0x20));
                ecx = self.m.r32(esi.wrapping_add(0x14));
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x20), (eax));
                ecx = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)));
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x20), (eax));
                self.m.w32(edi.wrapping_add(0x404), (ecx));
                eax = self.m.r32(esi.wrapping_add(0x20));
                edx = self.m.r32(esi.wrapping_add(0x14));
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x20), (eax));
                ecx = self.m.r32(eax.wrapping_add(edx.wrapping_mul(1)));
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x20), (eax));
                self.m.w32(edi.wrapping_add(0x408), (ecx));
                eax = self.m.r32(esi.wrapping_add(0x20));
                ecx = self.m.r32(esi.wrapping_add(0x14));
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x20), (eax));
                ecx = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)));
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x20), (eax));
                self.m.w32(edi.wrapping_add(0x400), (ecx));
                eax = self.m.r32(esi.wrapping_add(0x20));
                edx = self.m.r32(esi.wrapping_add(0x14));
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x20), (eax));
                ecx = self.m.r32(eax.wrapping_add(edx.wrapping_mul(1)));
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x20), (eax));
                self.m.w32(edi.wrapping_add(0x410), (ecx));
                eax = edi;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x555f80 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_555f80(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x555F80, 0);
        let mut pc = 0x555F80u32;
        loop {
            match pc {
            0x555F80 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0xC));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x555F8F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562710(&mut r) { self.gen_bt.push(0x555F8F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555F80, 0x555F8F);
                ecx = self.m.r32(esi.wrapping_add(0xC));
                eax = self.m.r32(esi);
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)), (2) as u8);
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0xC));
                edx = self.m.r32(esi);
                self.m.w8(eax.wrapping_add(edx.wrapping_mul(1)), (0xA) as u8);
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0xC));
                self.m.w32(esi.wrapping_add(8), (eax));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x4D;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x555FC9; continue; }
                pc = 0x555FBE;
                continue;
            }
            0x555FBE => {
                edx = ebx.wrapping_add(0x38);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x50;
                pc = 0x555FD2;
                continue;
            }
            0x555FC9 => {
                eax = ebx.wrapping_add(0x38);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x378;
                pc = 0x555FD2;
                continue;
            }
            0x555FD2 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x555FD7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x555FD7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555F80, 0x555FD7);
                ecx = self.m.r32(ebx.wrapping_add(0x3EC));
                eax = esi.wrapping_add(0x14);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x555FE6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460b0(&mut r) { self.gen_bt.push(0x555FE6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555F80, 0x555FE6);
                edx = self.m.r32(ebx.wrapping_add(0x3F0));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x555FF2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460b0(&mut r) { self.gen_bt.push(0x555FF2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555F80, 0x555FF2);
                ecx = self.m.r32(ebx.wrapping_add(0x404));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x555FFE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460b0(&mut r) { self.gen_bt.push(0x555FFE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555F80, 0x555FFE);
                edx = self.m.r32(ebx.wrapping_add(0x408));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55600A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460b0(&mut r) { self.gen_bt.push(0x55600A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555F80, 0x55600A);
                ecx = self.m.r32(ebx.wrapping_add(0x400));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x556016);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460b0(&mut r) { self.gen_bt.push(0x556016); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555F80, 0x556016);
                edx = self.m.r32(ebx.wrapping_add(0x410));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x556022);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460b0(&mut r) { self.gen_bt.push(0x556022); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x555F80, 0x556022);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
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

    /// WA 0x556030 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_556030(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x556030, 0);
        let mut pc = 0x556030u32;
        loop {
            match pc {
            0x556030 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                fl_a = self.m.r32(esi.wrapping_add(0x3FC)); fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi.wrapping_add(0x3FC);
                self.m.w32(esi, (0x669EE4));
                self.m.w32(esi.wrapping_add(0x30), (0x669F00));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55605D; continue; }
                pc = 0x556050;
                continue;
            }
            0x556050 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                let addo = 0x7718;
                eax = eax.wrapping_add(0x7718);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55605D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_526000(&mut r) { self.gen_bt.push(0x55605D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x556030, 0x55605D);
                pc = 0x55605D;
                continue;
            }
            0x55605D => {
                fl_a = self.m.r32(esi.wrapping_add(0x3F4)); fl_b = 0;
                edi = esi.wrapping_add(0x3F4);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x556079; continue; }
                pc = 0x55606C;
                continue;
            }
            0x55606C => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                let addo = 0x7650;
                eax = eax.wrapping_add(0x7650);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x556079);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_526000(&mut r) { self.gen_bt.push(0x556079); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x556030, 0x556079);
                pc = 0x556079;
                continue;
            }
            0x556079 => {
                fl_a = self.m.r32(esi.wrapping_add(0x3F8)); fl_b = 0;
                edi = esi.wrapping_add(0x3F8);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x556095; continue; }
                pc = 0x556088;
                continue;
            }
            0x556088 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                let addo = 0x76B4;
                eax = eax.wrapping_add(0x76B4);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x556095);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_526000(&mut r) { self.gen_bt.push(0x556095); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x556030, 0x556095);
                pc = 0x556095;
                continue;
            }
            0x556095 => {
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
                self.m.ctx = (0x556030, 0x56285D);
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
                self.m.ctx = (0x556030, 0x56286B);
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
                self.m.ctx = (0x556030, 0x56287F);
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
                self.m.ctx = (0x556030, 0x562893);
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
                self.m.ctx = (0x556030, 0x56289F);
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

    /// WA 0x5560b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5560b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5560B0, 0);
        let mut pc = 0x5560B0u32;
        loop {
            match pc {
            0x5560B0 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                edx = edx | 0xFFFFFFFF;
                fl_a = edx; fl_b = 0;
                self.m.w32(eax.wrapping_add(0x3E4), (ecx));
                self.m.w32(eax.wrapping_add(0x3E8), (ecx));
                self.m.w32(eax.wrapping_add(0x3D0), (ecx));
                self.m.w32(eax.wrapping_add(0x3E0), (ecx));
                self.m.w32(eax.wrapping_add(0x3D4), (ecx));
                self.m.w32(eax.wrapping_add(0x3D8), (ecx));
                self.m.w32(eax.wrapping_add(0x3DC), (ecx));
                self.m.w32(eax.wrapping_add(0x3F0), (ecx));
                self.m.w32(eax.wrapping_add(0x400), (ecx));
                self.m.w32(eax.wrapping_add(0x40C), (ecx));
                self.m.w32(eax.wrapping_add(0x410), (ecx));
                self.m.w32(eax.wrapping_add(0x420), (ecx));
                ecx = self.m.r32(eax.wrapping_add(0x38));
                self.m.w32(eax.wrapping_add(0x3F4), (edx));
                self.m.w32(eax.wrapping_add(0x3F8), (edx));
                self.m.w32(eax.wrapping_add(0x3FC), (edx));
                self.m.w32(eax.wrapping_add(0x3EC), (1));
                self.m.w32(eax.wrapping_add(0x34), (ecx));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x556120 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_556120(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x556120, 0);
        let mut pc = 0x556120u32;
        loop {
            match pc {
            0x556120 => {
                ecx = self.m.r32(edi.wrapping_add(0x48));
                fl_a = esp; fl_b = 0x40C;
                esp = esp.wrapping_sub(0x40C);
                ecx = ecx.wrapping_mul(0x9C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(edi.wrapping_add(0x2C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(edi.wrapping_add(0x38));
                eax = esi;
                eax = eax.wrapping_mul(0x51C);
                let addo = ebx;
                ecx = ecx.wrapping_add(ebx);
                fl_a = ecx; fl_b = addo;
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(ecx.wrapping_add(0x4090)); fl_b = 0x64;
                if fl_a != fl_b { pc = 0x556178; continue; }
                pc = 0x55614D;
                continue;
            }
            0x55614D => {
                eax = self.m.r32(eax.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x462C));
                eax = eax.wrapping_mul(0x238);
                ecx = self.m.r32(eax.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x657C));
                fl_a = ecx & ecx; fl_b = 0;
                eax = eax.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x657C);
                ebp = 0x28;
                if (fl_a as i32) < 0 { pc = 0x556197; continue; }
                pc = 0x556171;
                continue;
            }
            0x556171 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax, (ecx));
                pc = 0x556197;
                continue;
            }
            0x556178 => {
                ebp = self.m.r32(ecx.wrapping_add(0x411C));
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x5561B1; continue; }
                pc = 0x556182;
                continue;
            }
            0x556182 => {
                eax = self.m.r32(ebx.wrapping_add(0x510));
                edx = ebp;
                edx = edx.wrapping_mul(0x1D0);
                fl_a = self.m.r32(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0xC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5561B1; continue; }
                pc = 0x556197;
                continue;
            }
            0x556197 => {
                ebx = self.m.r32(edi.wrapping_add(0x2C));
                eax = self.m.r32(edi.wrapping_add(0x38));
                esi = ebx.wrapping_add(0x4628);
                edx = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5561AA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5225e0(&mut r) { self.gen_bt.push(0x5561AA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x556120, 0x5561AA);
                fl_a = eax & eax; fl_b = 0;
                esi = self.m.r32(edi.wrapping_add(0x38));
                if fl_a != 0 { pc = 0x5561C1; continue; }
                pc = 0x5561B1;
                continue;
            }
            0x5561B1 => {
                eax = self.m.r32(esp.wrapping_add(0x41C));
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5561BF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_556230(&mut r) { self.gen_bt.push(0x5561BF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x556120, 0x5561BF);
                ebp = eax;
                pc = 0x5561C1;
                continue;
            }
            0x5561C1 => {
                ecx = self.m.r32(edi.wrapping_add(0x48));
                esi = esi.wrapping_mul(0x51C);
                ecx = ecx.wrapping_mul(0x9C);
                let addo = ebx;
                esi = esi.wrapping_add(ebx);
                fl_a = esi; fl_b = addo;
                fl_a = ebp & ebp; fl_b = 0;
                self.m.w32(ecx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x411C), (ebp));
                if fl_a == 0 { pc = 0x55621C; continue; }
                pc = 0x5561DD;
                continue;
            }
            0x5561DD => {
                edx = self.m.r32(edi.wrapping_add(0x38));
                eax = self.m.r32(edi.wrapping_add(0x48));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (edx));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x14);
                self.m.w32(esp.wrapping_add(0x18), (eax));
                self.m.w32(esp.wrapping_add(0x1C), (ebp));
                self.m.w32(esp.wrapping_add(0x20), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x556202);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x556202); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x556120, 0x556202);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55621C; continue; }
                pc = 0x556206;
                continue;
            }
            0x556206 => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x33; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55621C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55621C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x556120, 0x55621C);
                pc = 0x55621C;
                continue;
            }
            0x55621C => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x40C;
                esp = esp.wrapping_add(0x40C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x556230 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_556230(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x556230, 0);
        let mut pc = 0x556230u32;
        loop {
            match pc {
            0x556230 => {
                fl_a = esp; fl_b = 0x28;
                esp = esp.wrapping_sub(0x28);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                ecx = self.m.r32(esi.wrapping_add(0x38));
                edx = ecx;
                edx = edx.wrapping_mul(0x4B);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esi.wrapping_add(0x2C));
                ebx = self.m.r32(edi.wrapping_add(0x24));
                edx = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x13);
                edx = edx.wrapping_add(edx.wrapping_mul(4));
                ebx = self.m.r32(ebx.wrapping_add(edx.wrapping_mul(8)));
                fl_a = ebx & ebx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                if fl_a == 0 { pc = 0x55627A; continue; }
                pc = 0x556258;
                continue;
            }
            0x556258 => {
                fl_a = self.m.r32(esi.wrapping_add(0x40)); fl_b = 0;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x55627A; continue; }
                pc = 0x55625E;
                continue;
            }
            0x55625E => {
                esi = edi.wrapping_add(0x4628);
                edx = ebx;
                eax = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55626D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5225e0(&mut r) { self.gen_bt.push(0x55626D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x556230, 0x55626D);
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = eax & ebx;
                fl_a = eax; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x28;
                esp = esp.wrapping_add(0x28);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x55627A => {
                edx = ecx;
                eax = eax.wrapping_mul(0x9C);
                edx = edx.wrapping_mul(0x51C);
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                eax = self.m.r32(eax.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x4090));
                fl_a = eax; fl_b = 0x78;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x34), (edx));
                if fl_a == fl_b { pc = 0x5562AD; continue; }
                pc = 0x55629B;
                continue;
            }
            0x55629B => {
                fl_a = eax; fl_b = 0x7A;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55643C; continue; }
                pc = 0x5562A4;
                continue;
            }
            0x5562A4 => {
                fl_a = eax; fl_b = 0x7D;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x55643C; continue; }
                pc = 0x5562AD;
                continue;
            }
            0x5562AD => {
                ebp = self.m.r32(edi.wrapping_add(0x510));
                ebx = 1;
                let addo = 0x1D0;
                ebp = ebp.wrapping_add(0x1D0);
                fl_a = ebp; fl_b = addo;
                pc = 0x5562C0;
                continue;
            }
            0x5562C0 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x30)); fl_b = 2;
                if fl_a != fl_b { pc = 0x556321; continue; }
                pc = 0x5562C6;
                continue;
            }
            0x5562C6 => {
                esi = edi.wrapping_add(0x4628);
                edx = ebx;
                eax = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5562D5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5225e0(&mut r) { self.gen_bt.push(0x5562D5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x556230, 0x5562D5);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55631D; continue; }
                pc = 0x5562D9;
                continue;
            }
            0x5562D9 => {
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55631D; continue; }
                pc = 0x5562DF;
                continue;
            }
            0x5562DF => {
                eax = esp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x24);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x2C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x20);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x3C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x48);
                edx = esp.wrapping_add(0x4C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55630B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565c10(&mut r) { self.gen_bt.push(0x55630B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x556230, 0x55630B);
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55631D; continue; }
                pc = 0x556312;
                continue;
            }
            0x556312 => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55658A; continue; }
                pc = 0x55631D;
                continue;
            }
            0x55631D => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x556321;
                continue;
            }
            0x556321 => {
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                let addo = 0x1D0;
                ebp = ebp.wrapping_add(0x1D0);
                fl_a = ebp; fl_b = addo;
                fl_a = ebx; fl_b = 0x47;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5562C0; continue; }
                pc = 0x55632F;
                continue;
            }
            0x55632F => {
                ebp = 1;
                pc = 0x556340;
                continue;
            }
            0x556340 => {
                eax = self.m.r32(edi.wrapping_add(0x510));
                edx = ebp;
                edx = edx.wrapping_mul(0x1D0);
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                fl_a = self.m.r32(edx.wrapping_add(0x30)); fl_b = 2;
                self.m.w32(esp.wrapping_add(0x18), (edx));
                if fl_a != fl_b { pc = 0x55642C; continue; }
                pc = 0x55635E;
                continue;
            }
            0x55635E => {
                ecx = ecx.wrapping_mul(0x51C);
                eax = self.m.r32(ecx.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x462C));
                ecx = ecx.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x4628);
                eax = eax.wrapping_mul(0x8E);
                esi = eax.wrapping_add(ebp.wrapping_mul(1));
                fl_a = self.m.r32(edi.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x65F8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5563A7; continue; }
                pc = 0x556385;
                continue;
            }
            0x556385 => {
                fl_a = self.m.r32(edi.wrapping_add(0x7234)); fl_b = 0;
                if fl_a == fl_b { pc = 0x556428; continue; }
                pc = 0x556392;
                continue;
            }
            0x556392 => {
                fl_a = self.m.r32(edi.wrapping_add(0x7250)); fl_b = 0x1E4;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5563A7; continue; }
                pc = 0x55639E;
                continue;
            }
            0x55639E => {
                fl_a = ebp; fl_b = 0x28;
                if fl_a != fl_b { pc = 0x556428; continue; }
                pc = 0x5563A7;
                continue;
            }
            0x5563A7 => {
                fl_a = self.m.r32(edi.wrapping_add(0x7250)); fl_b = 0xFFFFFFFE;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5563E0; continue; }
                pc = 0x5563B0;
                continue;
            }
            0x5563B0 => {
                fl_a = ebp; fl_b = 0x3B;
                if fl_a != fl_b { pc = 0x5563E0; continue; }
                pc = 0x5563B5;
                continue;
            }
            0x5563B5 => {
                edx = self.m.r32(ecx.wrapping_sub(4));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx; fl_b = 1;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x556428; continue; }
                pc = 0x5563BF;
                continue;
            }
            0x5563BF => {
                eax = ecx.wrapping_sub(0x4A0);
                pc = 0x5563C5;
                continue;
            }
            0x5563C5 => {
                fl_a = self.m.r32(eax); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5563CD; continue; }
                pc = 0x5563CA;
                continue;
            }
            0x5563CA => {
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                pc = 0x5563CD;
                continue;
            }
            0x5563CD => {
                let addo = 0x9C;
                eax = eax.wrapping_add(0x9C);
                fl_a = eax; fl_b = addo;
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x5563C5; continue; }
                pc = 0x5563D7;
                continue;
            }
            0x5563D7 => {
                fl_a = ebx; fl_b = 1;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x556428; continue; }
                pc = 0x5563DC;
                continue;
            }
            0x5563DC => {
                edx = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x5563E0;
                continue;
            }
            0x5563E0 => {
                fl_a = self.m.r32(edi.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x64DC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x556428; continue; }
                pc = 0x5563EA;
                continue;
            }
            0x5563EA => {
                eax = esp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x24);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x2C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x20);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x3C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x48);
                edx = esp.wrapping_add(0x4C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x556416);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565c10(&mut r) { self.gen_bt.push(0x556416); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x556230, 0x556416);
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 0;
                if fl_a != fl_b { pc = 0x556428; continue; }
                pc = 0x55641D;
                continue;
            }
            0x55641D => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 0;
                if fl_a == fl_b { pc = 0x556580; continue; }
                pc = 0x556428;
                continue;
            }
            0x556428 => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x55642C;
                continue;
            }
            0x55642C => {
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = ebp; fl_b = 0x47;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x556340; continue; }
                pc = 0x556438;
                continue;
            }
            0x556438 => {
                edx = self.m.r32(esp.wrapping_add(0x34));
                pc = 0x55643C;
                continue;
            }
            0x55643C => {
                fl_a = (((self.m.r8(edx.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x4628)) as u32) & 4) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x55655B; continue; }
                pc = 0x55644A;
                continue;
            }
            0x55644A => {
                ebx = 1;
                pc = 0x556450;
                continue;
            }
            0x556450 => {
                eax = self.m.r32(edi.wrapping_add(0x510));
                edx = ebx;
                edx = edx.wrapping_mul(0x1D0);
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                fl_a = self.m.r32(edx.wrapping_add(0x30)); fl_b = 1;
                self.m.w32(esp.wrapping_add(0x18), (edx));
                if fl_a != fl_b { pc = 0x55654F; continue; }
                pc = 0x55646E;
                continue;
            }
            0x55646E => {
                eax = self.m.r32(edx.wrapping_add(0x38));
                fl_a = eax; fl_b = 2;
                if fl_a == fl_b { pc = 0x55647F; continue; }
                pc = 0x556476;
                continue;
            }
            0x556476 => {
                fl_a = eax; fl_b = 4;
                if fl_a != fl_b { pc = 0x55654F; continue; }
                pc = 0x55647F;
                continue;
            }
            0x55647F => {
                ecx = ecx.wrapping_mul(0x51C);
                eax = self.m.r32(ecx.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x462C));
                ecx = ecx.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x4628);
                eax = eax.wrapping_mul(0x8E);
                ebp = eax.wrapping_add(ebx.wrapping_mul(1));
                fl_a = self.m.r32(edi.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(0x65F8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5564C8; continue; }
                pc = 0x5564A6;
                continue;
            }
            0x5564A6 => {
                fl_a = self.m.r32(edi.wrapping_add(0x7234)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55654B; continue; }
                pc = 0x5564B3;
                continue;
            }
            0x5564B3 => {
                fl_a = self.m.r32(edi.wrapping_add(0x7250)); fl_b = 0x1E4;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5564C8; continue; }
                pc = 0x5564BF;
                continue;
            }
            0x5564BF => {
                fl_a = ebx; fl_b = 0x28;
                if fl_a != fl_b { pc = 0x55654B; continue; }
                pc = 0x5564C8;
                continue;
            }
            0x5564C8 => {
                fl_a = self.m.r32(edi.wrapping_add(0x7250)); fl_b = 0xFFFFFFFE;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x556501; continue; }
                pc = 0x5564D1;
                continue;
            }
            0x5564D1 => {
                fl_a = ebx; fl_b = 0x3B;
                if fl_a != fl_b { pc = 0x556501; continue; }
                pc = 0x5564D6;
                continue;
            }
            0x5564D6 => {
                edx = self.m.r32(ecx.wrapping_sub(4));
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx; fl_b = 1;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55654B; continue; }
                pc = 0x5564E0;
                continue;
            }
            0x5564E0 => {
                eax = ecx.wrapping_sub(0x4A0);
                pc = 0x5564E6;
                continue;
            }
            0x5564E6 => {
                fl_a = self.m.r32(eax); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5564EE; continue; }
                pc = 0x5564EB;
                continue;
            }
            0x5564EB => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                pc = 0x5564EE;
                continue;
            }
            0x5564EE => {
                let addo = 0x9C;
                eax = eax.wrapping_add(0x9C);
                fl_a = eax; fl_b = addo;
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x5564E6; continue; }
                pc = 0x5564F8;
                continue;
            }
            0x5564F8 => {
                fl_a = esi; fl_b = 1;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55654B; continue; }
                pc = 0x5564FD;
                continue;
            }
            0x5564FD => {
                edx = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x556501;
                continue;
            }
            0x556501 => {
                fl_a = self.m.r32(edi.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(0x64DC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55654B; continue; }
                pc = 0x55650B;
                continue;
            }
            0x55650B => {
                fl_a = self.m.r32(edx.wrapping_add(0xC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55654B; continue; }
                pc = 0x556511;
                continue;
            }
            0x556511 => {
                eax = esp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x24);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x2C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x20);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x3C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x48);
                edx = esp.wrapping_add(0x4C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55653D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565c10(&mut r) { self.gen_bt.push(0x55653D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x556230, 0x55653D);
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55654B; continue; }
                pc = 0x556544;
                continue;
            }
            0x556544 => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55658A; continue; }
                pc = 0x55654B;
                continue;
            }
            0x55654B => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x55654F;
                continue;
            }
            0x55654F => {
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = 0x47;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x556450; continue; }
                pc = 0x55655B;
                continue;
            }
            0x55655B => {
                ecx = ecx.wrapping_mul(0x51C);
                ebx = self.m.r32(ecx.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x462C));
                ebp = ecx.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x4628);
                ebx = ebx.wrapping_mul(0x8E);
                esi = 1;
                self.m.w32(esp.wrapping_add(0x34), (ebx));
                pc = 0x5565A4;
                continue;
            }
            0x556580 => {
                eax = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x28;
                esp = esp.wrapping_add(0x28);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x55658A => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebx;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x28;
                esp = esp.wrapping_add(0x28);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5565A0 => {
                ebx = self.m.r32(esp.wrapping_add(0x34));
                pc = 0x5565A4;
                continue;
            }
            0x5565A4 => {
                let addo = esi;
                ebx = ebx.wrapping_add(esi);
                fl_a = ebx; fl_b = addo;
                fl_a = self.m.r32(edi.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0x65F8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5565D2; continue; }
                pc = 0x5565B0;
                continue;
            }
            0x5565B0 => {
                fl_a = self.m.r32(edi.wrapping_add(0x7234)); fl_b = 0;
                if fl_a == fl_b { pc = 0x556661; continue; }
                pc = 0x5565BD;
                continue;
            }
            0x5565BD => {
                fl_a = self.m.r32(edi.wrapping_add(0x7250)); fl_b = 0x1E4;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5565D2; continue; }
                pc = 0x5565C9;
                continue;
            }
            0x5565C9 => {
                fl_a = esi; fl_b = 0x28;
                if fl_a != fl_b { pc = 0x556661; continue; }
                pc = 0x5565D2;
                continue;
            }
            0x5565D2 => {
                fl_a = self.m.r32(edi.wrapping_add(0x7250)); fl_b = 0xFFFFFFFE;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x556607; continue; }
                pc = 0x5565DB;
                continue;
            }
            0x5565DB => {
                fl_a = esi; fl_b = 0x3B;
                if fl_a != fl_b { pc = 0x556607; continue; }
                pc = 0x5565E0;
                continue;
            }
            0x5565E0 => {
                ecx = self.m.r32(ebp.wrapping_sub(4));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = 1;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x556661; continue; }
                pc = 0x5565EA;
                continue;
            }
            0x5565EA => {
                eax = ebp.wrapping_sub(0x4A0);
                pc = 0x5565F0;
                continue;
            }
            0x5565F0 => {
                fl_a = self.m.r32(eax); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5565F8; continue; }
                pc = 0x5565F5;
                continue;
            }
            0x5565F5 => {
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                pc = 0x5565F8;
                continue;
            }
            0x5565F8 => {
                let addo = 0x9C;
                eax = eax.wrapping_add(0x9C);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x5565F0; continue; }
                pc = 0x556602;
                continue;
            }
            0x556602 => {
                fl_a = edx; fl_b = 1;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x556661; continue; }
                pc = 0x556607;
                continue;
            }
            0x556607 => {
                fl_a = self.m.r32(edi.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0x64DC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x556661; continue; }
                pc = 0x556611;
                continue;
            }
            0x556611 => {
                eax = self.m.r32(edi.wrapping_add(0x510));
                edx = esi;
                edx = edx.wrapping_mul(0x1D0);
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(eax.wrapping_add(0xC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x556661; continue; }
                pc = 0x556627;
                continue;
            }
            0x556627 => {
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x24);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x2C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x20);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x20);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x3C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x48);
                edx = esp.wrapping_add(0x4C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x556653);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565c10(&mut r) { self.gen_bt.push(0x556653); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x556230, 0x556653);
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 0;
                if fl_a != fl_b { pc = 0x556661; continue; }
                pc = 0x55665A;
                continue;
            }
            0x55665A => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 0;
                if fl_a == fl_b { pc = 0x556677; continue; }
                pc = 0x556661;
                continue;
            }
            0x556661 => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = 0x47;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5565A0; continue; }
                pc = 0x55666D;
                continue;
            }
            0x55666D => {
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
                let addo = 0x28;
                esp = esp.wrapping_add(0x28);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x556677 => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x28;
                esp = esp.wrapping_add(0x28);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x556690 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_556690(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x556690, 0);
        let mut pc = 0x556690u32;
        loop {
            match pc {
            0x556690 => {
                edx = self.m.r32(ecx.wrapping_add(0x38));
                eax = self.m.r32(ecx.wrapping_add(0x2C));
                edx = edx.wrapping_mul(0x51C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x4624));
                eax = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD925)) as u32)) & 0xFF); fl_b = ((2) & 0xFF);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x55683B; continue; }
                pc = 0x5566B6;
                continue;
            }
            0x5566B6 => {
                eax = ebx.wrapping_add(ebx.wrapping_mul(1));
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5567D8; continue; }
                pc = 0x5566C3;
                continue;
            }
            0x5566C3 => {
                pc = 0x5566D0;
                continue;
            }
            0x5566D0 => {
                eax = self.m.r32(ecx.wrapping_add(0x2C));
                edx = self.m.r32(eax.wrapping_add(0x5CC));
                let addo = self.m.r32(eax.wrapping_add(0x45EC));
                edx = edx.wrapping_add(self.m.r32(eax.wrapping_add(0x45EC)));
                fl_a = edx; fl_b = addo;
                edx = edx.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                edx = edx.wrapping_add(0x3C6EF35F);
                fl_a = edx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x45EC), (edx));
                eax = (edx & 0xFFFF);
                edx = 0;
                fl_a = 0; fl_b = 0;
                { let n = ((edx as u64) << 32) | eax as u64; let d = self.m.r32(ecx.wrapping_add(0x218)) as u64; if d == 0 { return Err(Gap::Insn(0x5566F6)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                esi = self.m.r32(ecx.wrapping_add(0x3AC));
                eax = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x88));
                self.m.w32(ecx.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x21C), (eax));
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(ecx.wrapping_add(0x218)).wrapping_add(0xFFFFFFFF)); self.m.w32(ecx.wrapping_add(0x218), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x218)); fl_b = addo;
                let addo = 1;
                { let v = (self.m.r32(ecx.wrapping_add(0x3AC)).wrapping_add(1)); self.m.w32(ecx.wrapping_add(0x3AC), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x3AC)); fl_b = addo;
                esi = self.m.r32(ecx.wrapping_add(0x218));
                esi = self.m.r32(ecx.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x88));
                self.m.w32(ecx.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x88), (esi));
                fl_a = self.m.r32(ecx.wrapping_add(0x218)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55677F; continue; }
                pc = 0x55673B;
                continue;
            }
            0x55673B => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0x3AC)); fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x556769; continue; }
                pc = 0x556745;
                continue;
            }
            0x556745 => {
                pc = 0x556750;
                continue;
            }
            0x556750 => {
                esi = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x21C));
                self.m.w32(ecx.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x88), (esi));
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0x3AC));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x556750; continue; }
                pc = 0x556769;
                continue;
            }
            0x556769 => {
                edx = self.m.r32(ecx.wrapping_add(0x3AC));
                self.m.w32(ecx.wrapping_add(0x218), (edx));
                self.m.w32(ecx.wrapping_add(0x3AC), (0));
                pc = 0x55677F;
                continue;
            }
            0x55677F => {
                edx = self.m.r32(ecx.wrapping_add(0x2C));
                fl_a = (((self.m.r8(edx.wrapping_add(0x7E21)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x556793; continue; }
                pc = 0x55678B;
                continue;
            }
            0x55678B => {
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5566D0; continue; }
                pc = 0x556793;
                continue;
            }
            0x556793 => {
                fl_a = edi; fl_b = 2;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5567A6; continue; }
                pc = 0x556798;
                continue;
            }
            0x556798 => {
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0x48));
                if fl_a != fl_b { pc = 0x5567A6; continue; }
                pc = 0x55679D;
                continue;
            }
            0x55679D => {
                fl_a = self.m.r32(edx.wrapping_add(0x5EC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5567CA; continue; }
                pc = 0x5567A6;
                continue;
            }
            0x5567A6 => {
                edx = self.m.r32(ecx.wrapping_add(0x38));
                esi = eax;
                edx = edx.wrapping_mul(0x51C);
                esi = esi.wrapping_mul(0x9C);
                let addo = esi;
                edx = edx.wrapping_add(esi);
                fl_a = edx; fl_b = addo;
                esi = self.m.r32(ecx.wrapping_add(0x2C));
                fl_a = self.m.r32(edx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x40EC)); fl_b = 0;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x556877; continue; }
                pc = 0x5567CA;
                continue;
            }
            0x5567CA => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                eax = ebx.wrapping_add(ebx.wrapping_mul(1));
                fl_a = edi; fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5566D0; continue; }
                pc = 0x5567D8;
                continue;
            }
            0x5567D8 => {
                eax = self.m.r32(ecx.wrapping_add(0x2C));
                self.m.w32(eax.wrapping_add(0x4624), (6));
                eax = self.m.r32(0x7A0EE0);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x556812; continue; }
                pc = 0x5567EE;
                continue;
            }
            0x5567EE => {
                edx = self.m.r32(eax.wrapping_add(8));
                fl_a = self.m.r32(edx.wrapping_add(0x1C5C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x556812; continue; }
                pc = 0x5567FA;
                continue;
            }
            0x5567FA => {
                eax = self.m.r32(eax.wrapping_add(4));
                let addo = self.m.r32(edx.wrapping_add(0x1C5C));
                eax = eax.wrapping_add(self.m.r32(edx.wrapping_add(0x1C5C)));
                fl_a = eax; fl_b = addo;
                ecx = self.m.r32(ecx.wrapping_add(0x2C));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ecx.wrapping_add(0x7EF4), (eax));
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x556812 => {
                eax = self.m.r32(0x7A0EDC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x556827; continue; }
                pc = 0x55681B;
                continue;
            }
            0x55681B => {
                edx = self.m.r32(eax.wrapping_add(8));
                fl_a = self.m.r32(edx.wrapping_add(0x1C5C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5567FA; continue; }
                pc = 0x556827;
                continue;
            }
            0x556827 => {
                eax = self.m.r32(0x699364);
                ecx = self.m.r32(ecx.wrapping_add(0x2C));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ecx.wrapping_add(0x7EF4), (eax));
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x55683B => {
                eax = self.m.r32(ecx.wrapping_add(0x48));
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x556875; continue; }
                pc = 0x556844;
                continue;
            }
            0x556844 => {
                ecx = self.m.r32(ecx.wrapping_add(0x2C));
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                pc = 0x556850;
                continue;
            }
            0x556850 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55685C; continue; }
                pc = 0x556857;
                continue;
            }
            0x556857 => {
                eax = 1;
                pc = 0x55685C;
                continue;
            }
            0x55685C => {
                edx = eax;
                edx = edx.wrapping_mul(0x9C);
                fl_a = self.m.r32(edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x40EC)); fl_b = 0;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x556877; continue; }
                pc = 0x55686E;
                continue;
            }
            0x55686E => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x556850; continue; }
                pc = 0x556875;
                continue;
            }
            0x556875 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x556877;
                continue;
            }
            0x556877 => {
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

    /// WA 0x556880 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_556880(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x556880, 0);
        let mut pc = 0x556880u32;
        loop {
            match pc {
            0x556880 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0xC));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55688F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_558f20(&mut r) { self.gen_bt.push(0x55688F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x556880, 0x55688F);
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x3F4)); fl_b = ebp;
                edi = esi.wrapping_add(0x3F4);
                self.m.w32(esi.wrapping_add(0x3D0), (ebp));
                self.m.w32(esi.wrapping_add(0x3E0), (ebp));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5568B8; continue; }
                pc = 0x5568AB;
                continue;
            }
            0x5568AB => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                let addo = 0x7650;
                eax = eax.wrapping_add(0x7650);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5568B8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_526000(&mut r) { self.gen_bt.push(0x5568B8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x556880, 0x5568B8);
                pc = 0x5568B8;
                continue;
            }
            0x5568B8 => {
                eax = self.m.r32(esi.wrapping_add(0x48));
                fl_a = ebx; fl_b = eax;
                self.m.w32(esi.wrapping_add(0x400), (ebp));
                if fl_a == fl_b { pc = 0x556960; continue; }
                pc = 0x5568C9;
                continue;
            }
            0x5568C9 => {
                fl_a = self.m.r32(esi.wrapping_add(0x3C)); fl_b = ebp;
                if fl_a == fl_b { pc = 0x556960; continue; }
                pc = 0x5568D2;
                continue;
            }
            0x5568D2 => {
                ecx = self.m.r32(esi.wrapping_add(0x38));
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 2;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5568E5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x5568E5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x556880, 0x5568E5);
                fl_a = eax; fl_b = ebp;
                if fl_a == fl_b { pc = 0x5568F7; continue; }
                pc = 0x5568E9;
                continue;
            }
            0x5568E9 => {
                edx = self.m.r32(eax);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x37; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5568F7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5568F7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x556880, 0x5568F7);
                pc = 0x5568F7;
                continue;
            }
            0x5568F7 => {
                fl_a = self.m.r32(esi.wrapping_add(0x48)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x556911; continue; }
                pc = 0x5568FC;
                continue;
            }
            0x5568FC => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x1E7;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x556911; continue; }
                pc = 0x55690E;
                continue;
            }
            0x55690E => {
                self.m.w32(esi.wrapping_add(0x64), (ebp));
                pc = 0x556911;
                continue;
            }
            0x556911 => {
                ecx = self.m.r32(esi.wrapping_add(0x38));
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                let addo = ebx;
                ecx = ecx.wrapping_add(ebx);
                fl_a = ecx; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 2;
                self.m.w32(esi.wrapping_add(0x48), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x556927);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x556927); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x556880, 0x556927);
                fl_a = eax; fl_b = ebp;
                if fl_a == fl_b { pc = 0x556939; continue; }
                pc = 0x55692B;
                continue;
            }
            0x55692B => {
                edx = self.m.r32(eax);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x34; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x556939);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x556939); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x556880, 0x556939);
                pc = 0x556939;
                continue;
            }
            0x556939 => {
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x76; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55694E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546e20(&mut r) { self.gen_bt.push(0x55694E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x556880, 0x55694E);
                ecx = self.m.r32(esi.wrapping_add(0x48));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x556959);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_556120(&mut r) { self.gen_bt.push(0x556959); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x556880, 0x556959);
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
            0x556960 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0x48), (ebx));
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

    /// WA 0x556970 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_556970(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x556970, 0);
        let mut pc = 0x556970u32;
        loop {
            match pc {
            0x556970 => {
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                fl_a = self.m.r32(esi.wrapping_add(0x3E4)); fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x556A2C; continue; }
                pc = 0x556986;
                continue;
            }
            0x556986 => {
                eax = self.m.r32(esi.wrapping_add(0x38));
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = eax.wrapping_mul(0x51C);
                eax = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4628));
                edi = self.m.r32(ecx.wrapping_add(0x540));
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x1C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5569AE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5404f0(&mut r) { self.gen_bt.push(0x5569AE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x556970, 0x5569AE);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x556A2C; continue; }
                pc = 0x5569B2;
                continue;
            }
            0x5569B2 => {
                ebx = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edi = self.m.r32(esp.wrapping_add(0x18));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ecx.wrapping_add(0x77B4));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                ebp = eax;
                eax = ebx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_c = (((ebp as i32) >> (1 - 1)) as u32) & 1;
                ebp = (((ebp as i32) >> (1 & 31)) as u32);
                fl_a = ebp; fl_b = 0;
                fl_a = ebp; fl_b = eax;
                ebp = ebp.wrapping_sub(eax);
                edx = 0x10000;
                fl_a = edx; fl_b = self.m.r32(esi.wrapping_add(0x3E4));
                edx = edx.wrapping_sub(self.m.r32(esi.wrapping_add(0x3E4)));
                eax = edi.wrapping_add(0x1E);
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                ebx = eax;
                eax = ecx;
                eax = self.m.r32(eax.wrapping_add(0x77AC));
                ecx = self.m.r32(ecx.wrapping_add(0x524));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                esi = eax;
                eax = edi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((esi as i32) >> (1 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (1 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                fl_a = esi; fl_b = 0xA;
                esi = esi.wrapping_sub(0xA);
                fl_c = ((esi as u64) >> (32 - 16)) as u32 & 1;
                esi = esi.wrapping_shl(0x10 & 31);
                fl_a = esi; fl_b = 0;
                fl_a = ebp; fl_b = 0x17;
                ebp = ebp.wrapping_sub(0x17);
                let addo = esi;
                ebx = ebx.wrapping_add(esi);
                fl_a = ebx; fl_b = addo;
                fl_c = ((ebp as u64) >> (32 - 16)) as u32 & 1;
                ebp = ebp.wrapping_shl(0x10 & 31);
                fl_a = ebp; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x556A2C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542170(&mut r) { self.gen_bt.push(0x556A2C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x556970, 0x556A2C);
                pc = 0x556A2C;
                continue;
            }
            0x556A2C => {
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
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x556a40 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_556a40(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x556A40, 0);
        let mut pc = 0x556A40u32;
        loop {
            match pc {
            0x556A40 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x3C)); fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x556A8E; continue; }
                pc = 0x556A4D;
                continue;
            }
            0x556A4D => {
                eax = self.m.r32(ecx.wrapping_add(0x2C));
                edx = self.m.r32(eax.wrapping_add(0x548));
                fl_a = self.m.r32(edx.wrapping_add(0x1D8)); fl_b = 0;
                if fl_a != fl_b { pc = 0x556A8E; continue; }
                pc = 0x556A5F;
                continue;
            }
            0x556A5F => {
                edx = self.m.r32(ecx.wrapping_add(0x38));
                esi = edx;
                esi = esi.wrapping_mul(0x51C);
                fl_a = (((self.m.r8(esi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4628)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x556A8E; continue; }
                pc = 0x556A74;
                continue;
            }
            0x556A74 => {
                fl_a = self.m.r32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x7E6C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x556A8E; continue; }
                pc = 0x556A7E;
                continue;
            }
            0x556A7E => {
                fl_a = self.m.r32(eax.wrapping_add(0x98AC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x556A8E; continue; }
                pc = 0x556A87;
                continue;
            }
            0x556A87 => {
                esi = 0x10000;
                pc = 0x556A90;
                continue;
            }
            0x556A8E => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x556A90;
                continue;
            }
            0x556A90 => {
                edi = self.m.r32(ecx.wrapping_add(0x3E4));
                eax = esi;
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = ebx;
                self.m.w32(ecx.wrapping_add(0x3E8), (esi));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x556ABF; continue; }
                pc = 0x556AA9;
                continue;
            }
            0x556AA9 => {
                fl_a = esi; fl_b = edi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x556AAF; continue; }
                pc = 0x556AAD;
                continue;
            }
            0x556AAD => {
                fl_a = 0; fl_b = ebx;
                ebx = 0u32.wrapping_sub(ebx);
                pc = 0x556AAF;
                continue;
            }
            0x556AAF => {
                eax = ebx;
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x3E4), (edi));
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
            0x556ABF => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ecx.wrapping_add(0x3E4), (esi));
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

    /// WA 0x556ad0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_556ad0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x556AD0, 0);
        let mut pc = 0x556AD0u32;
        loop {
            match pc {
            0x556AD0 => {
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                eax = self.m.r32(edi.wrapping_add(0x38));
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x7E6C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x556AFD; continue; }
                pc = 0x556AE9;
                continue;
            }
            0x556AE9 => {
                eax = eax.wrapping_mul(0x51C);
                fl_a = (((self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4628)) as u32) & 8) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x556CF2; continue; }
                pc = 0x556AFD;
                continue;
            }
            0x556AFD => {
                fl_a = self.m.r32(edi.wrapping_add(0x400)); fl_b = 0;
                if fl_a == fl_b { pc = 0x556B31; continue; }
                pc = 0x556B06;
                continue;
            }
            0x556B06 => {
                eax = self.m.r32(edi.wrapping_add(0x40C));
                edx = self.m.r32(edi.wrapping_add(0x50));
                ecx = self.m.r32(ecx.wrapping_add(0x524));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi.wrapping_add(0x404));
                let addo = 0x26;
                edx = edx.wrapping_add(0x26);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi.wrapping_add(0x408));
                { let v = 0x18001; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x556B31);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542060(&mut r) { self.gen_bt.push(0x556B31); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x556AD0, 0x556B31);
                pc = 0x556B31;
                continue;
            }
            0x556B31 => {
                eax = self.m.r32(edi.wrapping_add(0x3D0));
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x556B4B; continue; }
                pc = 0x556B3B;
                continue;
            }
            0x556B3B => {
                fl_a = self.m.r32(edi.wrapping_add(0x3E0)); fl_b = eax;
                if fl_a == fl_b { pc = 0x556CF2; continue; }
                pc = 0x556B47;
                continue;
            }
            0x556B47 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x556B6E; continue; }
                pc = 0x556B4B;
                continue;
            }
            0x556B4B => {
                esi = self.m.r32(edi.wrapping_add(0x3F4));
                fl_a = esi & esi; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x556B67; continue; }
                pc = 0x556B55;
                continue;
            }
            0x556B55 => {
                edx = self.m.r32(edi.wrapping_add(0x2C));
                let addo = 0x7650;
                edx = edx.wrapping_add(0x7650);
                fl_a = edx; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x556B63);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_525fd0(&mut r) { self.gen_bt.push(0x556B63); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x556AD0, 0x556B63);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x556B6E; continue; }
                pc = 0x556B67;
                continue;
            }
            0x556B67 => {
                ebp = 0x8000000;
                pc = 0x556B70;
                continue;
            }
            0x556B6E => {
                ebp = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x556B70;
                continue;
            }
            0x556B70 => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x7380));
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0x8CEC));
                self.m.w32(esp.wrapping_add(0x10), (ebp));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x556B91; continue; }
                pc = 0x556B85;
                continue;
            }
            0x556B85 => {
                let addo = 0xC8;
                { let v = (self.m.r32(eax.wrapping_add(0x7EA0)).wrapping_add(0xC8)); self.m.w32(eax.wrapping_add(0x7EA0), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x7EA0)); fl_b = addo;
                pc = 0x556B9B;
                continue;
            }
            0x556B91 => {
                let addo = 0xFFFFFF38;
                { let v = (self.m.r32(eax.wrapping_add(0x7EA0)).wrapping_add(0xFFFFFF38)); self.m.w32(eax.wrapping_add(0x7EA0), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x7EA0)); fl_b = addo;
                pc = 0x556B9B;
                continue;
            }
            0x556B9B => {
                ebx = self.m.r32(edi.wrapping_add(0x60));
                fl_a = ebx; fl_b = 0x28;
                if fl_a != fl_b { pc = 0x556C00; continue; }
                pc = 0x556BA3;
                continue;
            }
            0x556BA3 => {
                esi = self.m.r32(edi.wrapping_add(0x2C));
                eax = self.m.r32(edi.wrapping_add(0x38));
                ecx = esi.wrapping_add(0x4628);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x556BB4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_522930(&mut r) { self.gen_bt.push(0x556BB4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x556AD0, 0x556BB4);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x556C00; continue; }
                pc = 0x556BB8;
                continue;
            }
            0x556BB8 => {
                edx = self.m.r32(esi.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0xFFFFFFFE;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x556C4E; continue; }
                pc = 0x556BC8;
                continue;
            }
            0x556BC8 => {
                eax = self.m.r32(edi.wrapping_add(0x40C));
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
                ecx = esi;
                eax = self.m.r32(ecx.wrapping_add(0x7380));
                ebp = ebp | 0xB9;
                fl_a = ebp; fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ecx.wrapping_add(0x7384));
                ecx = self.m.r32(ecx.wrapping_add(0x524));
                { let v = 0x40001; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x556BFE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542060(&mut r) { self.gen_bt.push(0x556BFE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x556AD0, 0x556BFE);
                pc = 0x556C4E;
                continue;
            }
            0x556C00 => {
                fl_a = ebx; fl_b = 0x22;
                if fl_a == fl_b { pc = 0x556C0A; continue; }
                pc = 0x556C05;
                continue;
            }
            0x556C05 => {
                fl_a = ebx; fl_b = 0x24;
                if fl_a != fl_b { pc = 0x556C4E; continue; }
                pc = 0x556C0A;
                continue;
            }
            0x556C0A => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(edi.wrapping_add(0x3F0));
                ecx = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x384));
                edx = self.m.r32(ecx.wrapping_add(0x18));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ecx.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax.wrapping_add(0x7384));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax.wrapping_add(0x7380));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax.wrapping_add(0x524));
                { let v = 0x40001; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x556C41);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542200(&mut r) { self.gen_bt.push(0x556C41); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x556AD0, 0x556C41);
                fl_a = self.m.r32(edi.wrapping_add(0x3F0)); fl_b = 0;
                if fl_a == fl_b { pc = 0x556CF2; continue; }
                pc = 0x556C4E;
                continue;
            }
            0x556C4E => {
                ecx = self.m.r32(edi.wrapping_add(0x3D4));
                eax = ecx;
                fl_c = (((eax as i32) >> (6 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (6 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                eax = eax & 0x3FF;
                fl_a = eax; fl_b = 0;
                ebp = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x6A1C60));
                let addo = 0x100;
                eax = eax.wrapping_add(0x100);
                fl_a = eax; fl_b = addo;
                eax = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x6A1864));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ecx;
                esi = ecx;
                edx = ecx;
                ecx = self.m.r32(edi.wrapping_add(0x50));
                let addo = 0x20;
                ecx = ecx.wrapping_add(0x20);
                fl_a = ecx; fl_b = addo;
                ecx = ecx | self.m.r32(esp.wrapping_add(0x14));
                fl_a = ecx; fl_b = 0;
                edx = edx & 0x3F;
                fl_a = edx; fl_b = 0;
                fl_c = ((edx as u64) >> (32 - 10)) as u32 & 1;
                edx = edx.wrapping_shl(0xA & 31);
                fl_a = edx; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x1C), (ebp));
                ecx = ebp;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                edi = self.m.r32(ecx.wrapping_add(0x7384));
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                fl_a = edi; fl_b = eax;
                edi = edi.wrapping_sub(eax);
                fl_c = (((esi as i32) >> (6 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (6 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                esi = esi & 0x3FF;
                fl_a = esi; fl_b = 0;
                ebp = self.m.r32(esi.wrapping_mul(4).wrapping_add(0x6A1860));
                eax = self.m.r32(esi.wrapping_mul(4).wrapping_add(0x6A1864));
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ebx = ebx & 0x3F;
                fl_a = ebx; fl_b = 0;
                fl_c = ((ebx as u64) >> (32 - 10)) as u32 & 1;
                ebx = ebx.wrapping_shl(0xA & 31);
                fl_a = ebx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(ecx.wrapping_add(0x7380));
                ecx = self.m.r32(ecx.wrapping_add(0x524));
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x18000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x556CF2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542060(&mut r) { self.gen_bt.push(0x556CF2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x556AD0, 0x556CF2);
                pc = 0x556CF2;
                continue;
            }
            0x556CF2 => {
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
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x556d00 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_556d00(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x556D00, 0);
        let mut pc = 0x556D00u32;
        loop {
            match pc {
            0x556D00 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0x3F4)); fl_b = ecx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax.wrapping_add(0x3F4);
                self.m.w32(eax.wrapping_add(0x3D0), (ecx));
                self.m.w32(eax.wrapping_add(0x3E0), (ecx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x556D2A; continue; }
                pc = 0x556D1D;
                continue;
            }
            0x556D1D => {
                eax = self.m.r32(eax.wrapping_add(0x2C));
                let addo = 0x7650;
                eax = eax.wrapping_add(0x7650);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x556D2A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_526000(&mut r) { self.gen_bt.push(0x556D2A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x556D00, 0x556D2A);
                pc = 0x556D2A;
                continue;
            }
            0x556D2A => {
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

    /// WA 0x556d30 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_556d30(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x556D30, 0);
        let mut pc = 0x556D30u32;
        loop {
            match pc {
            0x556D30 => {
                ecx = self.m.r32(esi.wrapping_add(0x38));
                eax = self.m.r32(esi.wrapping_add(0x48));
                edx = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = esp; fl_b = 0x394;
                esp = esp.wrapping_sub(0x394);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ecx;
                ebx = ebx.wrapping_mul(0x51C);
                ebp = eax;
                ebp = ebp.wrapping_mul(0x9C);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = edx;
                ebx = ebx.wrapping_add(edx);
                fl_a = ebx; fl_b = addo;
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebx.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(0x4090)); fl_b = 0x64;
                if fl_a != fl_b { pc = 0x556DC4; continue; }
                pc = 0x556D60;
                continue;
            }
            0x556D60 => {
                eax = self.m.r32(edx.wrapping_add(0x5E0));
                fl_a = eax; fl_b = 0x18;
                eax = eax.wrapping_sub(0x18);
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                fl_a = self.m.r32(edx.wrapping_add(0x7384)); fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x556D7A; continue; }
                pc = 0x556D74;
                continue;
            }
            0x556D74 => {
                self.m.w32(edx.wrapping_add(0x7384), (eax));
                pc = 0x556D7A;
                continue;
            }
            0x556D7A => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(eax.wrapping_add(0x72E4), (0xE));
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x556D90;
                continue;
            }
            0x556D90 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x73B0), (edi));
                let addo = 0x14;
                eax = eax.wrapping_add(0x14);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x118;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x556D90; continue; }
                pc = 0x556DA4;
                continue;
            }
            0x556DA4 => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(edx.wrapping_add(0x739C), (edi));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(eax.wrapping_add(0x7384));
                ecx = self.m.r32(eax.wrapping_add(0x7380));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x556DC2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547e70(&mut r) { self.gen_bt.push(0x556DC2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x556D30, 0x556DC2);
                pc = 0x556E0C;
                continue;
            }
            0x556DC4 => {
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 2;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x556DD4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x556DD4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x556D30, 0x556DD4);
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(0xC));
                ecx = esp.wrapping_add(0xC);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x556DEC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x556DEC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x556D30, 0x556DEC);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(esp.wrapping_add(0xC));
                self.m.w32(eax.wrapping_add(0x7380), (ecx));
                edx = self.m.r32(esp.wrapping_add(0x10));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                let addo = 0xFFE00000;
                edx = edx.wrapping_add(0xFFE00000);
                fl_a = edx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x7384), (edx));
                pc = 0x556E0C;
                continue;
            }
            0x556E0C => {
                fl_a = self.m.r32(esi.wrapping_add(0x3BC)); fl_b = edi;
                if fl_a != fl_b { pc = 0x556E26; continue; }
                pc = 0x556E14;
                continue;
            }
            0x556E14 => {
                self.m.w32(esi.wrapping_add(0x3D8), (0x9FFB));
                self.m.w32(esi.wrapping_add(0x3D4), (edi));
                pc = 0x556E3B;
                continue;
            }
            0x556E26 => {
                eax = self.m.r32(esi.wrapping_add(0x3EC));
                fl_c = ((eax as u64) >> (32 - 13)) as u32 & 1;
                eax = eax.wrapping_shl(0xD & 31);
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x3D8), (eax));
                self.m.w32(esi.wrapping_add(0x3D4), (eax));
                pc = 0x556E3B;
                continue;
            }
            0x556E3B => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = (((self.m.r8(ecx.wrapping_add(0xD9DC)) as u32) as u8 as i8 as i32) as u32);
                fl_a = edx; fl_b = self.m.r32(esi.wrapping_add(0x40));
                if fl_a != fl_b { pc = 0x556E7C; continue; }
                pc = 0x556E4D;
                continue;
            }
            0x556E4D => {
                fl_a = self.m.r32(esi.wrapping_add(0x3F4)); fl_b = edi;
                self.m.w32(esi.wrapping_add(0x3D0), (1));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x556E86; continue; }
                pc = 0x556E5F;
                continue;
            }
            0x556E5F => {
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax.wrapping_add(0x7650);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x556E6C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_525f50(&mut r) { self.gen_bt.push(0x556E6C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x556D30, 0x556E6C);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0x3F4), (eax));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x394;
                esp = esp.wrapping_add(0x394);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x556E7C => {
                self.m.w32(esi.wrapping_add(0x3E0), (1));
                pc = 0x556E86;
                continue;
            }
            0x556E86 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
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

    /// WA 0x556e90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_556e90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x556E90, 0);
        let mut pc = 0x556E90u32;
        loop {
            match pc {
            0x556E90 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x12D;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) < (fl_b as i32) { pc = 0x556EBE; continue; }
                pc = 0x556EA5;
                continue;
            }
            0x556EA5 => {
                edx = self.m.r32(esi.wrapping_add(0x38));
                edx = edx.wrapping_mul(0x51C);
                ecx = self.m.r32(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x462C));
                eax = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x7238));
                pc = 0x556EC1;
                continue;
            }
            0x556EBE => {
                eax = self.m.r32(esi.wrapping_add(0x5C));
                pc = 0x556EC1;
                continue;
            }
            0x556EC1 => {
                fl_a = eax; fl_b = 1;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x557268; continue; }
                pc = 0x556ECA;
                continue;
            }
            0x556ECA => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                eax = ebx.wrapping_add(1);
                pc = 0x556ECF;
                continue;
            }
            0x556ECF => {
                ecx = self.m.r32(esi.wrapping_add(0x38));
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x51C);
                edi = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x462C));
                edi = edi.wrapping_mul(0x8E);
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                edi = self.m.r32(edx.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0x65F8));
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x556F60; continue; }
                pc = 0x556EF5;
                continue;
            }
            0x556EF5 => {
                ecx = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x462C));
                ecx = ecx.wrapping_mul(0x8E);
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                fl_a = edi; fl_b = 1;
                ebp = edi.wrapping_sub(1);
                self.m.w32(edx.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x65F8), (ebp));
                if fl_a != fl_b { pc = 0x556F60; continue; }
                pc = 0x556F13;
                continue;
            }
            0x556F13 => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(edx.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x19D;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x556F49; continue; }
                pc = 0x556F25;
                continue;
            }
            0x556F25 => {
                edi = self.m.r32(esi.wrapping_add(0x38));
                edi = edi.wrapping_mul(0x51C);
                ecx = edx;
                edi = self.m.r32(edi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x462C));
                edi = edi.wrapping_mul(0x8E);
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                fl_a = self.m.r32(ecx.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0x64DC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x556F60; continue; }
                pc = 0x556F49;
                continue;
            }
            0x556F49 => {
                ecx = self.m.r32(edx.wrapping_add(0x548));
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x556F60; continue; }
                pc = 0x556F56;
                continue;
            }
            0x556F56 => {
                self.m.w32(ecx.wrapping_add(0x1CC), (1));
                pc = 0x556F60;
                continue;
            }
            0x556F60 => {
                ecx = self.m.r32(esi.wrapping_add(0x38));
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x51C);
                edi = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x462C));
                edi = edi.wrapping_mul(0x8E);
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                edi = self.m.r32(edx.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0x65FC));
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x556FF1; continue; }
                pc = 0x556F86;
                continue;
            }
            0x556F86 => {
                ecx = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x462C));
                ecx = ecx.wrapping_mul(0x8E);
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                fl_a = edi; fl_b = 1;
                ebp = edi.wrapping_sub(1);
                self.m.w32(edx.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x65FC), (ebp));
                if fl_a != fl_b { pc = 0x556FF1; continue; }
                pc = 0x556FA4;
                continue;
            }
            0x556FA4 => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(edx.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x19D;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x556FDA; continue; }
                pc = 0x556FB6;
                continue;
            }
            0x556FB6 => {
                edi = self.m.r32(esi.wrapping_add(0x38));
                edi = edi.wrapping_mul(0x51C);
                ecx = edx;
                edi = self.m.r32(edi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x462C));
                edi = edi.wrapping_mul(0x8E);
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                fl_a = self.m.r32(ecx.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0x64E0)); fl_b = 0;
                if fl_a == fl_b { pc = 0x556FF1; continue; }
                pc = 0x556FDA;
                continue;
            }
            0x556FDA => {
                ecx = self.m.r32(edx.wrapping_add(0x548));
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x556FF1; continue; }
                pc = 0x556FE7;
                continue;
            }
            0x556FE7 => {
                self.m.w32(ecx.wrapping_add(0x1CC), (1));
                pc = 0x556FF1;
                continue;
            }
            0x556FF1 => {
                ecx = self.m.r32(esi.wrapping_add(0x38));
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x51C);
                edi = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x462C));
                edi = edi.wrapping_mul(0x8E);
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                edi = self.m.r32(edx.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0x6600));
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x557082; continue; }
                pc = 0x557017;
                continue;
            }
            0x557017 => {
                ecx = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x462C));
                ecx = ecx.wrapping_mul(0x8E);
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                fl_a = edi; fl_b = 1;
                ebp = edi.wrapping_sub(1);
                self.m.w32(edx.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x6600), (ebp));
                if fl_a != fl_b { pc = 0x557082; continue; }
                pc = 0x557035;
                continue;
            }
            0x557035 => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(edx.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x19D;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55706B; continue; }
                pc = 0x557047;
                continue;
            }
            0x557047 => {
                edi = self.m.r32(esi.wrapping_add(0x38));
                edi = edi.wrapping_mul(0x51C);
                ecx = edx;
                edi = self.m.r32(edi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x462C));
                edi = edi.wrapping_mul(0x8E);
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                fl_a = self.m.r32(ecx.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0x64E4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x557082; continue; }
                pc = 0x55706B;
                continue;
            }
            0x55706B => {
                ecx = self.m.r32(edx.wrapping_add(0x548));
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x557082; continue; }
                pc = 0x557078;
                continue;
            }
            0x557078 => {
                self.m.w32(ecx.wrapping_add(0x1CC), (1));
                pc = 0x557082;
                continue;
            }
            0x557082 => {
                ecx = self.m.r32(esi.wrapping_add(0x38));
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x51C);
                edi = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x462C));
                edi = edi.wrapping_mul(0x8E);
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                edi = self.m.r32(edx.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0x6604));
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x557113; continue; }
                pc = 0x5570A8;
                continue;
            }
            0x5570A8 => {
                ecx = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x462C));
                ecx = ecx.wrapping_mul(0x8E);
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                fl_a = edi; fl_b = 1;
                ebp = edi.wrapping_sub(1);
                self.m.w32(edx.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x6604), (ebp));
                if fl_a != fl_b { pc = 0x557113; continue; }
                pc = 0x5570C6;
                continue;
            }
            0x5570C6 => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(edx.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x19D;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5570FC; continue; }
                pc = 0x5570D8;
                continue;
            }
            0x5570D8 => {
                edi = self.m.r32(esi.wrapping_add(0x38));
                edi = edi.wrapping_mul(0x51C);
                ecx = edx;
                edi = self.m.r32(edi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x462C));
                edi = edi.wrapping_mul(0x8E);
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                fl_a = self.m.r32(ecx.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0x64E8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x557113; continue; }
                pc = 0x5570FC;
                continue;
            }
            0x5570FC => {
                ecx = self.m.r32(edx.wrapping_add(0x548));
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x557113; continue; }
                pc = 0x557109;
                continue;
            }
            0x557109 => {
                self.m.w32(ecx.wrapping_add(0x1CC), (1));
                pc = 0x557113;
                continue;
            }
            0x557113 => {
                ecx = self.m.r32(esi.wrapping_add(0x38));
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x51C);
                edi = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x462C));
                edi = edi.wrapping_mul(0x8E);
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                edi = self.m.r32(edx.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0x6608));
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5571A4; continue; }
                pc = 0x557139;
                continue;
            }
            0x557139 => {
                ecx = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x462C));
                ecx = ecx.wrapping_mul(0x8E);
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                fl_a = edi; fl_b = 1;
                ebp = edi.wrapping_sub(1);
                self.m.w32(edx.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x6608), (ebp));
                if fl_a != fl_b { pc = 0x5571A4; continue; }
                pc = 0x557157;
                continue;
            }
            0x557157 => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(edx.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x19D;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55718D; continue; }
                pc = 0x557169;
                continue;
            }
            0x557169 => {
                edi = self.m.r32(esi.wrapping_add(0x38));
                edi = edi.wrapping_mul(0x51C);
                ecx = edx;
                edi = self.m.r32(edi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x462C));
                edi = edi.wrapping_mul(0x8E);
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                fl_a = self.m.r32(ecx.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0x64EC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5571A4; continue; }
                pc = 0x55718D;
                continue;
            }
            0x55718D => {
                ecx = self.m.r32(edx.wrapping_add(0x548));
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5571A4; continue; }
                pc = 0x55719A;
                continue;
            }
            0x55719A => {
                self.m.w32(ecx.wrapping_add(0x1CC), (1));
                pc = 0x5571A4;
                continue;
            }
            0x5571A4 => {
                let addo = 5;
                eax = eax.wrapping_add(5);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x47;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x556ECF; continue; }
                pc = 0x5571B0;
                continue;
            }
            0x5571B0 => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x557268; continue; }
                pc = 0x5571B8;
                continue;
            }
            0x5571B8 => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x69C;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5571C9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ec70(&mut r) { self.gen_bt.push(0x5571C9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x556E90, 0x5571C9);
                edx = self.m.r32(esi.wrapping_add(0x38));
                edi = self.m.r32(esi.wrapping_add(0x2C));
                edx = edx.wrapping_mul(0xBB8);
                edi = self.m.r32(edi.wrapping_add(0x24));
                ecx = self.m.r32(esi.wrapping_add(0x50));
                edx = edx.wrapping_add(edi.wrapping_mul(1)).wrapping_sub(0x762);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x11;
                ecx = ecx.wrapping_add(0x11);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5571F1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5480f0(&mut r) { self.gen_bt.push(0x5571F1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x556E90, 0x5571F1);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x23;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x557251; continue; }
                pc = 0x557200;
                continue;
            }
            0x557200 => {
                ecx = self.m.r32(esi.wrapping_add(0x38));
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                let addo = self.m.r32(esi.wrapping_add(0x48));
                ecx = ecx.wrapping_add(self.m.r32(esi.wrapping_add(0x48)));
                fl_a = ecx; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 2;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x557214);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x557214); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x556E90, 0x557214);
                edi = eax;
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                { let v = 0x7C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x557226);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x557226); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x556E90, 0x557226);
                edx = self.m.r32(esi.wrapping_add(0x38));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edx = edx.wrapping_mul(0xF0);
                ecx = self.m.r32(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x7720));
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x557248);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x557248); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x556E90, 0x557248);
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x557251 => {
                edx = self.m.r32(esi.wrapping_add(0x38));
                let addo = 0x7F;
                edx = edx.wrapping_add(0x7F);
                fl_a = edx; fl_b = addo;
                edx = edx.wrapping_mul(0xF0);
                eax = self.m.r32(edx.wrapping_add(eax.wrapping_mul(1)));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x557268);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546d60(&mut r) { self.gen_bt.push(0x557268); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x556E90, 0x557268);
                pc = 0x557268;
                continue;
            }
            0x557268 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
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

    /// WA 0x557270 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_557270(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x557270, 0);
        let mut pc = 0x557270u32;
        loop {
            match pc {
            0x557270 => {
                fl_a = esp; fl_b = 0x410;
                esp = esp.wrapping_sub(0x410);
                fl_a = self.m.r32(edi.wrapping_add(0x3C)); fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x5572FC; continue; }
                pc = 0x55727F;
                continue;
            }
            0x55727F => {
                fl_a = self.m.r32(edi.wrapping_add(0x58)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5572FC; continue; }
                pc = 0x557285;
                continue;
            }
            0x557285 => {
                edx = self.m.r32(edi.wrapping_add(0x64));
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x557303; continue; }
                pc = 0x55728C;
                continue;
            }
            0x55728C => {
                ebx = self.m.r32(edi.wrapping_add(0x38));
                ebp = self.m.r32(edi.wrapping_add(0x48));
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = ebx;
                ecx = ecx.wrapping_mul(0x51C);
                esi = ebp;
                esi = esi.wrapping_mul(0x9C);
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4128)); fl_b = 0;
                if fl_a != fl_b { pc = 0x557303; continue; }
                pc = 0x5572B1;
                continue;
            }
            0x5572B1 => {
                esi = eax.wrapping_add(0x4628);
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5572BE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5225e0(&mut r) { self.gen_bt.push(0x5572BE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557270, 0x5572BE);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5572FC; continue; }
                pc = 0x5572C2;
                continue;
            }
            0x5572C2 => {
                eax = self.m.r32(edi.wrapping_add(0x64));
                edx = esp.wrapping_add(0x10);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x33; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x28), (eax));
                esi = 0;
                fl_a = 0; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                eax = edi;
                self.m.w32(esp.wrapping_add(0x24), (ebx));
                self.m.w32(esp.wrapping_add(0x28), (ebp));
                self.m.w32(esp.wrapping_add(0x30), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5572EF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562ef0(&mut r) { self.gen_bt.push(0x5572EF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557270, 0x5572EF);
                self.m.w32(edi.wrapping_add(0x64), (esi));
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
            0x5572FC => {
                self.m.w32(edi.wrapping_add(0x64), (0));
                pc = 0x557303;
                continue;
            }
            0x557303 => {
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
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// HandleMessage (vtable slot 2; the viewer's render message 3)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_557310(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x557310, 0);
        let mut pc = 0x557310u32;
        loop {
            match pc {
            0x557310 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                eax = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6154AB; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x748;
                esp = esp.wrapping_sub(0x748);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_add(0xC));
                eax = edi.wrapping_sub(2);
                fl_a = eax; fl_b = 0x84;
                ebx = ecx;
                if fl_a > fl_b { pc = 0x557664; continue; }
                pc = 0x557347;
                continue;
            }
            0x557347 => {
                eax = (self.m.r8(eax.wrapping_add(0x558AE8)) as u32);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x558A34));
                continue;
            }
            0x557355 => {
                eax = self.m.r32(ebp.wrapping_add(0x14));
                ecx = self.m.r32(eax);
                fl_a = ecx; fl_b = self.m.r32(ebx.wrapping_add(0x38));
                if fl_a != fl_b { pc = 0x557678; continue; }
                pc = 0x557363;
                continue;
            }
            0x557363 => {
                edx = self.m.r32(eax.wrapping_add(4));
                self.m.w32(ebx.wrapping_add(0x3F0), (edx));
                ecx = self.m.r32(esp.wrapping_add(0x754));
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
            0x557383 => {
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                eax = self.m.r32(ecx);
                fl_a = eax; fl_b = self.m.r32(ebx.wrapping_add(0x38));
                if fl_a != fl_b { pc = 0x557678; continue; }
                pc = 0x557391;
                continue;
            }
            0x557391 => {
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0xFFFFFFFF;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5573B1; continue; }
                pc = 0x5573A0;
                continue;
            }
            0x5573A0 => {
                eax = self.m.r32(ecx.wrapping_add(4));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 1;
                if fl_a != fl_b { pc = 0x557678; continue; }
                pc = 0x5573B1;
                continue;
            }
            0x5573B1 => {
                eax = self.m.r32(ecx.wrapping_add(4));
                self.m.w32(ebx.wrapping_add(0x3EC), (eax));
                fl_c = ((eax as u64) >> (32 - 13)) as u32 & 1;
                eax = eax.wrapping_shl(0xD & 31);
                fl_a = eax; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x3D8), (eax));
                ecx = self.m.r32(esp.wrapping_add(0x754));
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
            0x5573DA => {
                eax = self.m.r32(ebp.wrapping_add(0x14));
                ecx = self.m.r32(eax);
                fl_a = ecx; fl_b = self.m.r32(ebx.wrapping_add(0x38));
                if fl_a != fl_b { pc = 0x557678; continue; }
                pc = 0x5573E8;
                continue;
            }
            0x5573E8 => {
                edx = self.m.r32(eax.wrapping_add(4));
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                self.m.w32(ecx.wrapping_add(0x7380), (edx));
                edx = self.m.r32(eax.wrapping_add(8));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                self.m.w32(eax.wrapping_add(0x7384), (edx));
                fl_a = self.m.r32(ebx.wrapping_add(0x3BC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55743E; continue; }
                pc = 0x55740F;
                continue;
            }
            0x55740F => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x77A0));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = 0x40000;
                ecx = ecx.wrapping_sub(0x40000);
                fl_a = self.m.r32(eax.wrapping_add(0x7380)); fl_b = ecx;
                edx = (edx & !0xFF) | ((((fl_a as i32) > (fl_b as i32)) as u32) & 0xFF);
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                edx = edx & 0x37FB;
                fl_a = edx; fl_b = 0;
                let addo = 0x6800;
                edx = edx.wrapping_add(0x6800);
                fl_a = edx; fl_b = addo;
                self.m.w32(ebx.wrapping_add(0x3D8), (edx));
                pc = 0x55743E;
                continue;
            }
            0x55743E => {
                self.m.w32(ebx.wrapping_add(0x3DC), (1));
                ecx = self.m.r32(esp.wrapping_add(0x754));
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
            0x55745F => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x548));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x557476; continue; }
                pc = 0x55746C;
                continue;
            }
            0x55746C => {
                self.m.w32(eax.wrapping_add(0x1CC), (1));
                pc = 0x557476;
                continue;
            }
            0x557476 => {
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(ebp.wrapping_add(0x10));
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x557671;
                continue;
            }
            0x557488 => {
                eax = self.m.r32(ebp.wrapping_add(0x14));
                ecx = self.m.r32(eax);
                fl_a = ecx; fl_b = self.m.r32(ebx.wrapping_add(0x38));
                if fl_a != fl_b { pc = 0x557499; continue; }
                pc = 0x557492;
                continue;
            }
            0x557492 => {
                self.m.w32(ebx.wrapping_add(0x58), (1));
                pc = 0x557499;
                continue;
            }
            0x557499 => {
                edx = self.m.r32(ebp.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x557671;
                continue;
            }
            0x5574A8 => {
                eax = self.m.r32(ebp.wrapping_add(0x14));
                ecx = self.m.r32(eax);
                fl_a = ecx; fl_b = self.m.r32(ebx.wrapping_add(0x38));
                if fl_a != fl_b { pc = 0x5574B9; continue; }
                pc = 0x5574B2;
                continue;
            }
            0x5574B2 => {
                self.m.w32(ebx.wrapping_add(0x58), (0));
                pc = 0x5574B9;
                continue;
            }
            0x5574B9 => {
                edx = self.m.r32(ebp.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x557671;
                continue;
            }
            0x5574C8 => {
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(ecx);
                fl_a = edx; fl_b = self.m.r32(ebx.wrapping_add(0x38));
                if fl_a != fl_b { pc = 0x557678; continue; }
                pc = 0x5574D6;
                continue;
            }
            0x5574D6 => {
                let addo = 1;
                { let v = (self.m.r32(ebx.wrapping_add(0x70)).wrapping_add(1)); self.m.w32(ebx.wrapping_add(0x70), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x70)); fl_b = addo;
                ecx = self.m.r32(esp.wrapping_add(0x754));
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
            0x5574F1 => {
                eax = self.m.r32(ebp.wrapping_add(0x14));
                ecx = self.m.r32(eax);
                fl_a = ecx; fl_b = self.m.r32(ebx.wrapping_add(0x38));
                if fl_a != fl_b { pc = 0x557678; continue; }
                pc = 0x5574FF;
                continue;
            }
            0x5574FF => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(ebx.wrapping_add(0x70)).wrapping_add(0xFFFFFFFF)); self.m.w32(ebx.wrapping_add(0x70), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x70)); fl_b = addo;
                ecx = self.m.r32(esp.wrapping_add(0x754));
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
            0x55751A => {
                edx = self.m.r32(ebp.wrapping_add(0x14));
                eax = self.m.r32(edx);
                fl_a = eax; fl_b = self.m.r32(ebx.wrapping_add(0x38));
                if fl_a != fl_b { pc = 0x557678; continue; }
                pc = 0x557528;
                continue;
            }
            0x557528 => {
                let addo = 1;
                { let v = (self.m.r32(ebx.wrapping_add(0x420)).wrapping_add(1)); self.m.w32(ebx.wrapping_add(0x420), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x420)); fl_b = addo;
                ecx = self.m.r32(esp.wrapping_add(0x754));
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
            0x557546 => {
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(ecx);
                fl_a = edx; fl_b = self.m.r32(ebx.wrapping_add(0x38));
                if fl_a != fl_b { pc = 0x557678; continue; }
                pc = 0x557554;
                continue;
            }
            0x557554 => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(ebx.wrapping_add(0x420)).wrapping_add(0xFFFFFFFF)); self.m.w32(ebx.wrapping_add(0x420), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x420)); fl_b = addo;
                ecx = self.m.r32(esp.wrapping_add(0x754));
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
            0x557572 => {
                eax = self.m.r32(ebp.wrapping_add(0x14));
                ecx = self.m.r32(eax);
                fl_a = ecx; fl_b = self.m.r32(ebx.wrapping_add(0x38));
                if fl_a != fl_b { pc = 0x557678; continue; }
                pc = 0x557580;
                continue;
            }
            0x557580 => {
                let addo = 1;
                { let v = (self.m.r32(ebx.wrapping_add(0x74)).wrapping_add(1)); self.m.w32(ebx.wrapping_add(0x74), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x74)); fl_b = addo;
                ecx = self.m.r32(esp.wrapping_add(0x754));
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
            0x55759B => {
                edx = self.m.r32(ebp.wrapping_add(0x14));
                eax = self.m.r32(edx);
                fl_a = eax; fl_b = self.m.r32(ebx.wrapping_add(0x38));
                if fl_a != fl_b { pc = 0x557678; continue; }
                pc = 0x5575A9;
                continue;
            }
            0x5575A9 => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(ebx.wrapping_add(0x74)).wrapping_add(0xFFFFFFFF)); self.m.w32(ebx.wrapping_add(0x74), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x74)); fl_b = addo;
                ecx = self.m.r32(esp.wrapping_add(0x754));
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
            0x5575C4 => {
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(ecx);
                fl_a = edx; fl_b = self.m.r32(ebx.wrapping_add(0x38));
                if fl_a != fl_b { pc = 0x557678; continue; }
                pc = 0x5575D2;
                continue;
            }
            0x5575D2 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x68)); fl_b = 0;
                if fl_a != fl_b { pc = 0x557678; continue; }
                pc = 0x5575DC;
                continue;
            }
            0x5575DC => {
                edi = self.m.r32(ebp.wrapping_add(8));
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                { let v = 0x5B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5575EF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x5575EF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x5575EF);
                self.m.w32(ebx.wrapping_add(0x68), (1));
                ecx = self.m.r32(esp.wrapping_add(0x754));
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
            0x55760D => {
                let addo = 1;
                { let v = (self.m.r32(ebx.wrapping_add(0x6C)).wrapping_add(1)); self.m.w32(ebx.wrapping_add(0x6C), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x6C)); fl_b = addo;
                ecx = self.m.r32(esp.wrapping_add(0x754));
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
            0x557628 => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(ebx.wrapping_add(0x6C)).wrapping_add(0xFFFFFFFF)); self.m.w32(ebx.wrapping_add(0x6C), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x6C)); fl_b = addo;
                if fl_a != 0 { pc = 0x557678; continue; }
                pc = 0x55762E;
                continue;
            }
            0x55762E => {
                self.m.w32(ebx.wrapping_add(0x400), (0));
                ecx = self.m.r32(esp.wrapping_add(0x754));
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
            0x55764F => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x557656);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_556970(&mut r) { self.gen_bt.push(0x557656); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x557656);
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55765D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_556ad0(&mut r) { self.gen_bt.push(0x55765D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x55765D);
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x557664);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_558be0(&mut r) { self.gen_bt.push(0x557664); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x557664);
                pc = 0x557664;
                continue;
            }
            0x557664 => {
                eax = self.m.r32(ebp.wrapping_add(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x557668;
                continue;
            }
            0x557668 => {
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x55766D;
                continue;
            }
            0x55766D => {
                edx = self.m.r32(ebp.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x557671;
                continue;
            }
            0x557671 => {
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x557678);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562f30(&mut r) { self.gen_bt.push(0x557678); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x557678);
                pc = 0x557678;
                continue;
            }
            0x557678 => {
                ecx = self.m.r32(esp.wrapping_add(0x754));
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
            0x55768F => {
                self.m.w32(ebx.wrapping_add(0x80), (1));
                pc = 0x557664;
                continue;
            }
            0x55769B => {
                self.m.w32(ebx.wrapping_add(0x80), (0));
                pc = 0x557664;
                continue;
            }
            0x5576A7 => {
                eax = self.m.r32(ebp.wrapping_add(0x14));
                ecx = self.m.r32(eax);
                fl_a = ecx; fl_b = self.m.r32(ebx.wrapping_add(0x38));
                if fl_a != fl_b { pc = 0x557678; continue; }
                pc = 0x5576B1;
                continue;
            }
            0x5576B1 => {
                edx = self.m.r32(eax.wrapping_add(4));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5576BC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_556880(&mut r) { self.gen_bt.push(0x5576BC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x5576BC);
                ecx = self.m.r32(esp.wrapping_add(0x754));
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
            0x5576D3 => {
                eax = self.m.r32(ebp.wrapping_add(0x14));
                ecx = self.m.r32(eax);
                fl_a = ecx; fl_b = self.m.r32(ebx.wrapping_add(0x38));
                if fl_a != fl_b { pc = 0x557678; continue; }
                pc = 0x5576DD;
                continue;
            }
            0x5576DD => {
                fl_a = self.m.r32(ebx.wrapping_add(0x44)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5576F5; continue; }
                pc = 0x5576E3;
                continue;
            }
            0x5576E3 => {
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x1E7;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x557678; continue; }
                pc = 0x5576F5;
                continue;
            }
            0x5576F5 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(0xD961)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x55770B; continue; }
                pc = 0x557704;
                continue;
            }
            0x557704 => {
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55770B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_558bb0(&mut r) { self.gen_bt.push(0x55770B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x55770B);
                pc = 0x55770B;
                continue;
            }
            0x55770B => {
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x557712);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_556690(&mut r) { self.gen_bt.push(0x557712); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x557712);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x557735; continue; }
                pc = 0x557716;
                continue;
            }
            0x557716 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55771E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_556880(&mut r) { self.gen_bt.push(0x55771E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x55771E);
                ecx = self.m.r32(esp.wrapping_add(0x754));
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
            0x557735 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x1EB;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x557678; continue; }
                pc = 0x55774B;
                continue;
            }
            0x55774B => {
                ecx = 6;
                fl_a = self.m.r32(eax.wrapping_add(0x4624)); fl_b = ecx;
                if fl_a == fl_b { pc = 0x557678; continue; }
                pc = 0x55775C;
                continue;
            }
            0x55775C => {
                { let v = 0x718; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax.wrapping_add(0x4624), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55776C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x55776C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x55776C);
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(edx.wrapping_add(0x7EF4), (eax));
                ecx = self.m.r32(esp.wrapping_add(0x754));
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
            0x55778C => {
                ecx = self.m.r32(ebx.wrapping_add(0x38));
                eax = self.m.r32(ebp.wrapping_add(0x14));
                fl_a = self.m.r32(eax); fl_b = ecx;
                if fl_a != fl_b { pc = 0x557678; continue; }
                pc = 0x55779A;
                continue;
            }
            0x55779A => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                esi = self.m.r32(eax.wrapping_add(0x548));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5577F3; continue; }
                pc = 0x5577A7;
                continue;
            }
            0x5577A7 => {
                edi = self.m.r32(eax.wrapping_add(0x24));
                eax = (eax & !0xFF) | (((self.m.r8(edi.wrapping_add(0xD9DC)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0xC) & 0xFF);
                if fl_a != fl_b { pc = 0x5577C7; continue; }
                pc = 0x5577B4;
                continue;
            }
            0x5577B4 => {
                ecx = ecx.wrapping_mul(0xBB8);
                eax = (((self.m.r8(ecx.wrapping_add(edi.wrapping_mul(1)).wrapping_sub(0x765)) as u32) as u8 as i8 as i32) as u32);
                self.m.w32(esi.wrapping_add(4), (eax));
                pc = 0x5577E0;
                continue;
            }
            0x5577C7 => {
                eax = (((eax & 0xFF) as u8 as i8 as i32) as u32);
                fl_a = self.m.r32(ebx.wrapping_add(0x40)); fl_b = eax;
                if fl_a != fl_b { pc = 0x5577F3; continue; }
                pc = 0x5577CF;
                continue;
            }
            0x5577CF => {
                fl_a = ecx & ecx; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x1C8), (ecx));
                if fl_a == 0 { pc = 0x5577E0; continue; }
                pc = 0x5577D9;
                continue;
            }
            0x5577D9 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5577E0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_569530(&mut r) { self.gen_bt.push(0x5577E0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x5577E0);
                pc = 0x5577E0;
                continue;
            }
            0x5577E0 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x548));
                self.m.w32(edx.wrapping_add(0x1CC), (1));
                pc = 0x5577F3;
                continue;
            }
            0x5577F3 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x7EF8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x557819; continue; }
                pc = 0x5577FF;
                continue;
            }
            0x5577FF => {
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = (((self.m.r8(ecx.wrapping_add(0xD9DC)) as u32) as u8 as i8 as i32) as u32);
                fl_a = self.m.r32(ebx.wrapping_add(0x40)); fl_b = edx;
                if fl_a != fl_b { pc = 0x557819; continue; }
                pc = 0x55780E;
                continue;
            }
            0x55780E => {
                eax = self.m.r32(eax);
                edx = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(0x1C));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x557819);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x557819); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x557819);
                pc = 0x557819;
                continue;
            }
            0x557819 => {
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                edi = self.m.r32(ebp.wrapping_add(0x10));
                edx = self.m.r32(ebp.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x2A; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55782E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562f30(&mut r) { self.gen_bt.push(0x55782E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x55782E);
                fl_a = self.m.r32(ebx.wrapping_add(0x3F0)); fl_b = 0;
                esi = 1;
                if fl_a != fl_b { pc = 0x557842; continue; }
                pc = 0x55783C;
                continue;
            }
            0x55783C => {
                self.m.w32(ebx.wrapping_add(0x3F0), (esi));
                pc = 0x557842;
                continue;
            }
            0x557842 => {
                eax = ebx;
                self.m.w32(ebx.wrapping_add(0x80), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55784F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_556d00(&mut r) { self.gen_bt.push(0x55784F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x55784F);
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(ebx.wrapping_add(0x400), (0));
                fl_a = self.m.r32(eax.wrapping_add(0x7234)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55787F; continue; }
                pc = 0x557865;
                continue;
            }
            0x557865 => {
                ecx = self.m.r32(ebx.wrapping_add(0x38));
                let addo = esi;
                { let v = (self.m.r32(ebx.wrapping_add(0x5C)).wrapping_add(esi)); self.m.w32(ebx.wrapping_add(0x5C), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x5C)); fl_b = addo;
                ecx = ecx.wrapping_mul(0x51C);
                ecx = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x462C));
                let addo = esi;
                { let v = (self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x7238)).wrapping_add(esi)); self.m.w32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x7238), v); }
                fl_a = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x7238)); fl_b = addo;
                pc = 0x55787F;
                continue;
            }
            0x55787F => {
                eax = self.m.r32(ebx);
                edx = self.m.r32(eax.wrapping_add(8));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x58; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55788F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55788F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x55788F);
                eax = self.m.r32(ebp.wrapping_add(0x14));
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                edx = self.m.r32(ebp.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebx.wrapping_add(0x38));
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                let addo = self.m.r32(ebx.wrapping_add(0x48));
                ecx = ecx.wrapping_add(self.m.r32(ebx.wrapping_add(0x48)));
                fl_a = ecx; fl_b = addo;
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                self.m.w32(ebx.wrapping_add(0x3C), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5578B1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562ef0(&mut r) { self.gen_bt.push(0x5578B1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x5578B1);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5578F9; continue; }
                pc = 0x5578B5;
                continue;
            }
            0x5578B5 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = 6;
                fl_a = self.m.r32(eax.wrapping_add(0x4624)); fl_b = ecx;
                if fl_a == fl_b { pc = 0x557678; continue; }
                pc = 0x5578C9;
                continue;
            }
            0x5578C9 => {
                { let v = 0x71A; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax.wrapping_add(0x4624), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5578D9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x5578D9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x5578D9);
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(ecx.wrapping_add(0x7EF4), (eax));
                ecx = self.m.r32(esp.wrapping_add(0x754));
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
            0x5578F9 => {
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x557900);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_556e90(&mut r) { self.gen_bt.push(0x557900); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x557900);
                self.m.w32(esp.wrapping_add(0xC), (eax));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(eax.wrapping_add(0x24));
                ecx = (((self.m.r8(edx.wrapping_add(0xD9DC)) as u32) as u8 as i8 as i32) as u32);
                fl_a = self.m.r32(ebx.wrapping_add(0x40)); fl_b = ecx;
                if fl_a != fl_b { pc = 0x557946; continue; }
                pc = 0x557916;
                continue;
            }
            0x557916 => {
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax.wrapping_add(0x7718);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x557923);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_525f50(&mut r) { self.gen_bt.push(0x557923); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x557923);
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x76B4;
                ecx = ecx.wrapping_add(0x76B4);
                fl_a = ecx; fl_b = addo;
                self.m.w32(ebx.wrapping_add(0x3FC), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x557939);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_525f50(&mut r) { self.gen_bt.push(0x557939); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x557939);
                self.m.w32(ebx.wrapping_add(0x3F8), (eax));
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x557946);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_558f20(&mut r) { self.gen_bt.push(0x557946); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x557946);
                pc = 0x557946;
                continue;
            }
            0x557946 => {
                edx = self.m.r32(ebx.wrapping_add(0x48));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x557951);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_556120(&mut r) { self.gen_bt.push(0x557951); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x557951);
                fl_a = self.m.r32(ebx.wrapping_add(0x40)); fl_b = 0;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x557A77; continue; }
                pc = 0x55795B;
                continue;
            }
            0x55795B => {
                esi = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(esi.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD94E)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x557992; continue; }
                pc = 0x55796A;
                continue;
            }
            0x55796A => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55797C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562ef0(&mut r) { self.gen_bt.push(0x55797C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x55797C);
                esi = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(esi.wrapping_add(0x24));
                edx = (self.m.r8(ecx.wrapping_add(0xD94E)) as u32);
                edx = edx.wrapping_mul(0x3E8);
                self.m.w32(ebx.wrapping_add(0x78), (edx));
                pc = 0x557992;
                continue;
            }
            0x557992 => {
                fl_a = self.m.r32(esp.wrapping_add(0xC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x557678; continue; }
                pc = 0x55799D;
                continue;
            }
            0x55799D => {
                edi = self.m.r32(ebx.wrapping_add(0x38));
                ecx = edi;
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                let addo = self.m.r32(ebx.wrapping_add(0x48));
                ecx = ecx.wrapping_add(self.m.r32(ebx.wrapping_add(0x48)));
                fl_a = ecx; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 2;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5579B3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x5579B3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x5579B3);
                edi = edi.wrapping_mul(0xF0);
                fl_a = self.m.r32(eax.wrapping_add(0x88)); fl_b = 0xD8F00000;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5579F9; continue; }
                pc = 0x5579C5;
                continue;
            }
            0x5579C5 => {
                ecx = self.m.r32(esi.wrapping_add(0x7384));
                edx = self.m.r32(esi.wrapping_add(0x7380));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(edi.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x77D0));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5579E2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546db0(&mut r) { self.gen_bt.push(0x5579E2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x5579E2);
                ecx = self.m.r32(esp.wrapping_add(0x754));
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
            0x5579F9 => {
                esi = self.m.r32(edi.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x77D0));
                ebx = eax.wrapping_add(0xE8);
                eax = self.m.r32(eax.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xF348)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x557678; continue; }
                pc = 0x557A19;
                continue;
            }
            0x557A19 => {
                edx = self.m.r32(eax.wrapping_add(0x5CC));
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0xF344));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x557678; continue; }
                pc = 0x557A2B;
                continue;
            }
            0x557A2B => {
                edi = self.m.r32(eax.wrapping_add(0xC));
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x557678; continue; }
                pc = 0x557A36;
                continue;
            }
            0x557A36 => {
                eax = self.m.r32(ebx);
                eax = self.m.r32(eax);
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x10);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x557A48);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x557A48); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x557A48);
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(esp.wrapping_add(0xC));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x557A60);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546360(&mut r) { self.gen_bt.push(0x557A60); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x557A60);
                ecx = self.m.r32(esp.wrapping_add(0x754));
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
            0x557A77 => {
                edi = 0x348C;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x557A81);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53e910(&mut r) { self.gen_bt.push(0x557A81); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x557A81);
                self.m.w32(esp.wrapping_add(0x14), (eax));
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = esi;
                self.m.w32(esp.wrapping_add(0x75C), (esi));
                if fl_a == fl_b { pc = 0x557AA9; continue; }
                pc = 0x557A92;
                continue;
            }
            0x557A92 => {
                ecx = self.m.r32(ebx.wrapping_add(0x84));
                edx = self.m.r32(ebx.wrapping_add(0x38));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebx.wrapping_add(0x40));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x557AA9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5485d0(&mut r) { self.gen_bt.push(0x557AA9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x557AA9);
                pc = 0x557AA9;
                continue;
            }
            0x557AA9 => {
                let addo = 0xFFFFFFF1;
                { let v = (self.m.r32(ebx.wrapping_add(0x84)).wrapping_add(0xFFFFFFF1)); self.m.w32(ebx.wrapping_add(0x84), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x84)); fl_b = addo;
                if (fl_a as i32) >= 0 { pc = 0x557AB8; continue; }
                pc = 0x557AB2;
                continue;
            }
            0x557AB2 => {
                self.m.w32(ebx.wrapping_add(0x84), (esi));
                pc = 0x557AB8;
                continue;
            }
            0x557AB8 => {
                self.m.w32(ebx.wrapping_add(0x54), (1));
                ecx = self.m.r32(esp.wrapping_add(0x754));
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
            0x557AD6 => {
                ecx = self.m.r32(ebx.wrapping_add(0x38));
                eax = self.m.r32(ebp.wrapping_add(0x14));
                fl_a = self.m.r32(eax); fl_b = ecx;
                if fl_a != fl_b { pc = 0x557678; continue; }
                pc = 0x557AE4;
                continue;
            }
            0x557AE4 => {
                edx = self.m.r32(ebp.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                let addo = self.m.r32(ebx.wrapping_add(0x48));
                ecx = ecx.wrapping_add(self.m.r32(ebx.wrapping_add(0x48)));
                fl_a = ecx; fl_b = addo;
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x557AFD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562ef0(&mut r) { self.gen_bt.push(0x557AFD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x557AFD);
                self.m.w32(ebx.wrapping_add(0x44), (1));
                ecx = self.m.r32(esp.wrapping_add(0x754));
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
            0x557B1B => {
                ecx = self.m.r32(ebx.wrapping_add(0x38));
                eax = self.m.r32(ebp.wrapping_add(0x14));
                fl_a = self.m.r32(eax); fl_b = ecx;
                if fl_a != fl_b { pc = 0x557678; continue; }
                pc = 0x557B29;
                continue;
            }
            0x557B29 => {
                edx = self.m.r32(ebp.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                let addo = self.m.r32(ebx.wrapping_add(0x48));
                ecx = ecx.wrapping_add(self.m.r32(ebx.wrapping_add(0x48)));
                fl_a = ecx; fl_b = addo;
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x557B42);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562ef0(&mut r) { self.gen_bt.push(0x557B42); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x557B42);
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(ebx.wrapping_add(0x44), (0));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = (((self.m.r8(ecx.wrapping_add(0xD9DC)) as u32) as u8 as i8 as i32) as u32);
                fl_a = self.m.r32(ebx.wrapping_add(0x40)); fl_b = edx;
                if fl_a != fl_b { pc = 0x557678; continue; }
                pc = 0x557B5F;
                continue;
            }
            0x557B5F => {
                fl_a = self.m.r32(ebx.wrapping_add(0x3FC)); fl_b = 0;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x557B82; continue; }
                pc = 0x557B68;
                continue;
            }
            0x557B68 => {
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax.wrapping_add(0x7718);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x557B75);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_525f50(&mut r) { self.gen_bt.push(0x557B75); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x557B75);
                self.m.w32(ebx.wrapping_add(0x3FC), (eax));
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x557B82);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_558f20(&mut r) { self.gen_bt.push(0x557B82); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x557B82);
                pc = 0x557B82;
                continue;
            }
            0x557B82 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x3F8)); fl_b = 0;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x557678; continue; }
                pc = 0x557B8F;
                continue;
            }
            0x557B8F => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x76B4;
                ecx = ecx.wrapping_add(0x76B4);
                fl_a = ecx; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x557B9F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_525f50(&mut r) { self.gen_bt.push(0x557B9F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x557B9F);
                self.m.w32(ebx.wrapping_add(0x3F8), (eax));
                ecx = self.m.r32(esp.wrapping_add(0x754));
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
            0x557BBC => {
                ecx = self.m.r32(ebx.wrapping_add(0x38));
                eax = self.m.r32(ebp.wrapping_add(0x14));
                fl_a = self.m.r32(eax); fl_b = ecx;
                if fl_a != fl_b { pc = 0x557678; continue; }
                pc = 0x557BCA;
                continue;
            }
            0x557BCA => {
                fl_a = self.m.r32(ebx.wrapping_add(0x40)); fl_b = 0;
                eax = 0x64;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x557BF0; continue; }
                pc = 0x557BD5;
                continue;
            }
            0x557BD5 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x54)); fl_b = 0;
                if fl_a == fl_b { pc = 0x557BF0; continue; }
                pc = 0x557BDB;
                continue;
            }
            0x557BDB => {
                let addo = 0x28;
                { let v = (self.m.r32(ebx.wrapping_add(0x84)).wrapping_add(0x28)); self.m.w32(ebx.wrapping_add(0x84), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x84)); fl_b = addo;
                fl_a = self.m.r32(ebx.wrapping_add(0x84)); fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x557BF0; continue; }
                pc = 0x557BEA;
                continue;
            }
            0x557BEA => {
                self.m.w32(ebx.wrapping_add(0x84), (eax));
                pc = 0x557BF0;
                continue;
            }
            0x557BF0 => {
                eax = self.m.r32(ebx.wrapping_add(0x48));
                edx = eax;
                esi = ecx;
                edx = edx.wrapping_mul(0x9C);
                esi = esi.wrapping_mul(0x51C);
                let addo = esi;
                edx = edx.wrapping_add(esi);
                fl_a = edx; fl_b = addo;
                esi = self.m.r32(ebx.wrapping_add(0x2C));
                fl_a = self.m.r32(edx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x4090)); fl_b = 0x87;
                if fl_a == fl_b { pc = 0x557C30; continue; }
                pc = 0x557C15;
                continue;
            }
            0x557C15 => {
                edx = self.m.r32(ebp.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebp.wrapping_add(0x10));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x557C30);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562ef0(&mut r) { self.gen_bt.push(0x557C30); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x557C30);
                pc = 0x557C30;
                continue;
            }
            0x557C30 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(ebx.wrapping_add(0x38));
                edi = 0;
                fl_a = 0; fl_b = 0;
                let addo = 0x4628;
                eax = eax.wrapping_add(0x4628);
                fl_a = eax; fl_b = addo;
                esi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x3C), (edi));
                self.m.w32(ebx.wrapping_add(0x44), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x557C4A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_522500(&mut r) { self.gen_bt.push(0x557C4A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x557C4A);
                fl_a = self.m.r32(ebx.wrapping_add(0x4C)); fl_b = edi;
                if fl_a == fl_b { pc = 0x557C56; continue; }
                pc = 0x557C4F;
                continue;
            }
            0x557C4F => {
                edx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x557C56);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_558e80(&mut r) { self.gen_bt.push(0x557C56); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x557C56);
                pc = 0x557C56;
                continue;
            }
            0x557C56 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x3FC)); fl_b = edi;
                ecx = ebx.wrapping_add(0x3FC);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x557C75; continue; }
                pc = 0x557C64;
                continue;
            }
            0x557C64 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                let addo = 0x7718;
                eax = eax.wrapping_add(0x7718);
                fl_a = eax; fl_b = addo;
                edi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x557C73);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_526000(&mut r) { self.gen_bt.push(0x557C73); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x557C73);
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x557C75;
                continue;
            }
            0x557C75 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x3F8)); fl_b = edi;
                ecx = ebx.wrapping_add(0x3F8);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x557C94; continue; }
                pc = 0x557C83;
                continue;
            }
            0x557C83 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                let addo = 0x76B4;
                eax = eax.wrapping_add(0x76B4);
                fl_a = eax; fl_b = addo;
                edi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x557C92);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_526000(&mut r) { self.gen_bt.push(0x557C92); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x557C92);
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x557C94;
                continue;
            }
            0x557C94 => {
                eax = ebx;
                self.m.w32(ebx.wrapping_add(0x60), (edi));
                self.m.w32(ebx.wrapping_add(0x64), (edi));
                self.m.w32(ebx.wrapping_add(0x58), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x557CA4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_556d00(&mut r) { self.gen_bt.push(0x557CA4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x557CA4);
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x548));
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x557CD9; continue; }
                pc = 0x557CB1;
                continue;
            }
            0x557CB1 => {
                self.m.w32(eax.wrapping_add(0x1CC), (1));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(eax.wrapping_add(0x24));
                ecx = (((self.m.r8(edx.wrapping_add(0xD9DC)) as u32) as u8 as i8 as i32) as u32);
                fl_a = self.m.r32(ebx.wrapping_add(0x40)); fl_b = ecx;
                if fl_a != fl_b { pc = 0x557CD9; continue; }
                pc = 0x557CCD;
                continue;
            }
            0x557CCD => {
                edx = self.m.r32(eax.wrapping_add(0x548));
                self.m.w32(edx.wrapping_add(0x1C8), (edi));
                pc = 0x557CD9;
                continue;
            }
            0x557CD9 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x6C)); fl_b = edi;
                if fl_a != fl_b { pc = 0x557CE4; continue; }
                pc = 0x557CDE;
                continue;
            }
            0x557CDE => {
                self.m.w32(ebx.wrapping_add(0x400), (edi));
                pc = 0x557CE4;
                continue;
            }
            0x557CE4 => {
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x557CEB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_558bb0(&mut r) { self.gen_bt.push(0x557CEB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x557CEB);
                esi = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(esi.wrapping_add(0x24));
                edi = self.m.r32(eax.wrapping_add(0xD778));
                fl_a = edi; fl_b = 0x18;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x557D12; continue; }
                pc = 0x557CFC;
                continue;
            }
            0x557CFC => {
                eax = esi.wrapping_add(0x4628);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x557D07);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5228d0(&mut r) { self.gen_bt.push(0x557D07); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x557D07);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x557D12; continue; }
                pc = 0x557D0B;
                continue;
            }
            0x557D0B => {
                edx = 0xC;
                pc = 0x557D33;
                continue;
            }
            0x557D12 => {
                fl_a = edi; fl_b = 0x1C7;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x557D2E; continue; }
                pc = 0x557D1A;
                continue;
            }
            0x557D1A => {
                eax = esi.wrapping_add(0x4628);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x557D25);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_522970(&mut r) { self.gen_bt.push(0x557D25); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x557D25);
                fl_a = eax & eax; fl_b = 0;
                edx = 0x24;
                if fl_a != 0 { pc = 0x557D33; continue; }
                pc = 0x557D2E;
                continue;
            }
            0x557D2E => {
                edx = 0x64;
                pc = 0x557D33;
                continue;
            }
            0x557D33 => {
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x557D3A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547ed0(&mut r) { self.gen_bt.push(0x557D3A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x557D3A);
                ecx = self.m.r32(ebx.wrapping_add(0x38));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 0x12;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x557D48);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x557D48); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x557D48);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x557678; continue; }
                pc = 0x557D50;
                continue;
            }
            0x557D50 => {
                fl_a = self.m.r32(eax.wrapping_add(0x3488)); fl_b = 0;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x557D7A; continue; }
                pc = 0x557D59;
                continue;
            }
            0x557D59 => {
                self.m.w32(eax.wrapping_add(0x3488), (1));
                ecx = self.m.r32(esp.wrapping_add(0x754));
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
            0x557D7A => {
                edx = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x557D85);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x557D85); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x557D85);
                ecx = self.m.r32(esp.wrapping_add(0x754));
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
            0x557D9C => {
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(ecx);
                fl_a = edx; fl_b = self.m.r32(ebx.wrapping_add(0x38));
                if fl_a != fl_b { pc = 0x557678; continue; }
                pc = 0x557DAA;
                continue;
            }
            0x557DAA => {
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x557DB1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_558bb0(&mut r) { self.gen_bt.push(0x557DB1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x557DB1);
                pc = 0x557664;
                continue;
            }
            0x557DB6 => {
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                eax = self.m.r32(ecx);
                fl_a = eax; fl_b = self.m.r32(ebx.wrapping_add(0x38));
                if fl_a != fl_b { pc = 0x557678; continue; }
                pc = 0x557DC4;
                continue;
            }
            0x557DC4 => {
                edx = self.m.r32(ecx.wrapping_add(4));
                fl_a = edx; fl_b = self.m.r32(ebx.wrapping_add(0x48));
                if fl_a != fl_b { pc = 0x557678; continue; }
                pc = 0x557DD0;
                continue;
            }
            0x557DD0 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x44)); fl_b = 0;
                if fl_a != fl_b { pc = 0x557678; continue; }
                pc = 0x557DDA;
                continue;
            }
            0x557DDA => {
                fl_a = self.m.r32(ebx.wrapping_add(0x3C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x557678; continue; }
                pc = 0x557DE4;
                continue;
            }
            0x557DE4 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x438)); fl_b = 0x28;
                if fl_a != fl_b { pc = 0x557678; continue; }
                pc = 0x557DF1;
                continue;
            }
            0x557DF1 => {
                eax = self.m.r32(ebx.wrapping_add(0x40));
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x557678; continue; }
                pc = 0x557DFC;
                continue;
            }
            0x557DFC => {
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                fl_a = (((self.m.r8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x7E30)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x557678; continue; }
                pc = 0x557E0D;
                continue;
            }
            0x557E0D => {
                eax = self.m.r32(ebp.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x557671;
                continue;
            }
            0x557E1C => {
                ecx = self.m.r32(ebx.wrapping_add(0x38));
                edi = self.m.r32(ebp.wrapping_add(0x14));
                fl_a = self.m.r32(edi); fl_b = ecx;
                if fl_a != fl_b { pc = 0x557678; continue; }
                pc = 0x557E2A;
                continue;
            }
            0x557E2A => {
                edx = self.m.r32(ebx.wrapping_add(0x48));
                fl_a = self.m.r32(edi.wrapping_add(4)); fl_b = edx;
                if fl_a != fl_b { pc = 0x557678; continue; }
                pc = 0x557E36;
                continue;
            }
            0x557E36 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x44)); fl_b = 0;
                if fl_a != fl_b { pc = 0x557678; continue; }
                pc = 0x557E40;
                continue;
            }
            0x557E40 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x3C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x557678; continue; }
                pc = 0x557E4A;
                continue;
            }
            0x557E4A => {
                eax = self.m.r32(ebx.wrapping_add(0x60));
                fl_a = eax; fl_b = 0x36;
                esi = 1;
                self.m.w32(esp.wrapping_add(0xC), (esi));
                if fl_a > fl_b { pc = 0x557FAC; continue; }
                pc = 0x557E5F;
                continue;
            }
            0x557E5F => {
                eax = (self.m.r8(eax.wrapping_add(0x558B78)) as u32);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x558B70));
                continue;
            }
            0x557E6D => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x7E6C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x557E90; continue; }
                pc = 0x557E7A;
                continue;
            }
            0x557E7A => {
                esi = ecx;
                esi = esi.wrapping_mul(0x51C);
                fl_a = (((self.m.r8(esi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4628)) as u32) & 8) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x557FD6; continue; }
                pc = 0x557E90;
                continue;
            }
            0x557E90 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x24));
                eax = self.m.r32(eax.wrapping_add(0xD778));
                fl_a = eax; fl_b = 0xFFFFFFFF;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x557F7B; continue; }
                pc = 0x557EA9;
                continue;
            }
            0x557EA9 => {
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 2;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x557EB9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x557EB9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x557EB9);
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x557FD6; continue; }
                pc = 0x557EC3;
                continue;
            }
            0x557EC3 => {
                eax = self.m.r32(ebx.wrapping_add(0x60));
                fl_a = eax; fl_b = 0x28;
                if fl_a != fl_b { pc = 0x557F49; continue; }
                pc = 0x557ECB;
                continue;
            }
            0x557ECB => {
                fl_a = self.m.r32(edi.wrapping_add(0xC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x557EDB; continue; }
                pc = 0x557ED1;
                continue;
            }
            0x557ED1 => {
                self.m.w32(ebx.wrapping_add(0x424), (1));
                pc = 0x557EDB;
                continue;
            }
            0x557EDB => {
                ecx = (((self.m.r16(edi.wrapping_add(8)) as u32) as u16 as i16 as i32) as u32);
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                self.m.w32(eax.wrapping_add(0x7380), (ecx));
                edx = (((self.m.r16(edi.wrapping_add(0xA)) as u32) as u16 as i16 as i32) as u32);
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                self.m.w32(eax.wrapping_add(0x7384), (edx));
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x1F;
                edx = ecx.wrapping_add(0x7384);
                eax = (eax & !0xFF) | ((((fl_a as i32) < (fl_b as i32)) as u32) & 0xFF);
                let addo = 0x7380;
                ecx = ecx.wrapping_add(0x7380);
                fl_a = ecx; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x557F1F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51f510(&mut r) { self.gen_bt.push(0x557F1F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x557F1F);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0xC), (eax));
                if fl_a == 0 { pc = 0x557FD6; continue; }
                pc = 0x557F2B;
                continue;
            }
            0x557F2B => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = (ecx & !0xFFFF) | (((self.m.r16(eax.wrapping_add(0x7382)) as u32)) & 0xFFFF);
                self.m.w16(edi.wrapping_add(8), ((ecx & 0xFFFF)) as u16);
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = (eax & !0xFFFF) | (((self.m.r16(edx.wrapping_add(0x7386)) as u32)) & 0xFFFF);
                self.m.w16(edi.wrapping_add(0xA), ((eax & 0xFFFF)) as u16);
                pc = 0x557F7B;
                continue;
            }
            0x557F49 => {
                fl_a = eax; fl_b = 0x22;
                if fl_a == fl_b { pc = 0x557F53; continue; }
                pc = 0x557F4E;
                continue;
            }
            0x557F4E => {
                fl_a = eax; fl_b = 0x24;
                if fl_a != fl_b { pc = 0x557F7B; continue; }
                pc = 0x557F53;
                continue;
            }
            0x557F53 => {
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 0x21;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x557F60; continue; }
                pc = 0x557F5A;
                continue;
            }
            0x557F5A => {
                fl_a = self.m.r32(edi.wrapping_add(0x10)); fl_b = 0;
                if fl_a == fl_b { pc = 0x557FD6; continue; }
                pc = 0x557F60;
                continue;
            }
            0x557F60 => {
                ecx = (((self.m.r16(edi.wrapping_add(0xA)) as u32) as u16 as i16 as i32) as u32);
                edx = (((self.m.r16(edi.wrapping_add(8)) as u32) as u16 as i16 as i32) as u32);
                eax = self.m.r32(edi.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x557F73);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51f350(&mut r) { self.gen_bt.push(0x557F73); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x557F73);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0xC), (eax));
                if fl_a == 0 { pc = 0x557FD6; continue; }
                pc = 0x557F7B;
                continue;
            }
            0x557F7B => {
                eax = self.m.r32(ebx.wrapping_add(0x50));
                ecx = (((self.m.r16(edi.wrapping_add(0xA)) as u32) as u16 as i16 as i32) as u32);
                { let v = 0xCCC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 8;
                eax = eax.wrapping_add(8);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = (((self.m.r16(edi.wrapping_add(8)) as u32) as u16 as i16 as i32) as u32);
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x557FAA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547c30(&mut r) { self.gen_bt.push(0x557FAA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x557FAA);
                pc = 0x557FD6;
                continue;
            }
            0x557FAC => {
                edx = (((self.m.r16(edi.wrapping_add(8)) as u32) as u16 as i16 as i32) as u32);
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x404), (edx));
                eax = (((self.m.r16(edi.wrapping_add(0xA)) as u32) as u16 as i16 as i32) as u32);
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x408), (eax));
                self.m.w32(ebx.wrapping_add(0x400), (esi));
                self.m.w32(ebx.wrapping_add(0x410), (0));
                pc = 0x557FD6;
                continue;
            }
            0x557FD6 => {
                edx = self.m.r32(ebx.wrapping_add(0x48));
                eax = self.m.r32(ebx.wrapping_add(0x38));
                edx = edx.wrapping_mul(0x9C);
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = eax.wrapping_mul(0x51C);
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                fl_a = self.m.r32(ebx.wrapping_add(0x3C8)); fl_b = 0;
                edx = self.m.r32(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x4090));
                if fl_a == fl_b { pc = 0x558031; continue; }
                pc = 0x557FFD;
                continue;
            }
            0x557FFD => {
                fl_a = edx; fl_b = 0x73;
                if fl_a != fl_b { pc = 0x55801C; continue; }
                pc = 0x558002;
                continue;
            }
            0x558002 => {
                eax = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD964)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x558021; continue; }
                pc = 0x55800E;
                continue;
            }
            0x55800E => {
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x181;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x558079; continue; }
                pc = 0x55801A;
                continue;
            }
            0x55801A => {
                pc = 0x558021;
                continue;
            }
            0x55801C => {
                fl_a = edx; fl_b = 0x67;
                if fl_a == fl_b { pc = 0x558079; continue; }
                pc = 0x558021;
                continue;
            }
            0x558021 => {
                eax = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x558028);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_516930(&mut r) { self.gen_bt.push(0x558028); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x558028);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x558079; continue; }
                pc = 0x55802C;
                continue;
            }
            0x55802C => {
                fl_a = edx; fl_b = 0x64;
                if fl_a == fl_b { pc = 0x558079; continue; }
                pc = 0x558031;
                continue;
            }
            0x558031 => {
                fl_a = self.m.r32(esp.wrapping_add(0xC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x558072; continue; }
                pc = 0x558038;
                continue;
            }
            0x558038 => {
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x1D5;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x558072; continue; }
                pc = 0x558047;
                continue;
            }
            0x558047 => {
                eax = self.m.r32(ecx.wrapping_add(0x7384));
                ecx = self.m.r32(ecx.wrapping_add(0x7380));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x78; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x558060);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546db0(&mut r) { self.gen_bt.push(0x558060); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x558060);
                edx = self.m.r32(ebp.wrapping_add(0x10));
                eax = self.m.r32(ebp.wrapping_add(0xC));
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x557671;
                continue;
            }
            0x558072 => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x558079);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_556d00(&mut r) { self.gen_bt.push(0x558079); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x558079);
                pc = 0x558079;
                continue;
            }
            0x558079 => {
                edx = self.m.r32(ebp.wrapping_add(0x10));
                eax = self.m.r32(ebp.wrapping_add(0xC));
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x557671;
                continue;
            }
            0x55808B => {
                eax = self.m.r32(ebx.wrapping_add(0x38));
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                fl_a = self.m.r32(ecx); fl_b = eax;
                if fl_a != fl_b { pc = 0x557678; continue; }
                pc = 0x558099;
                continue;
            }
            0x558099 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x44)); fl_b = 0;
                if fl_a != fl_b { pc = 0x557678; continue; }
                pc = 0x5580A3;
                continue;
            }
            0x5580A3 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x3C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x557678; continue; }
                pc = 0x5580AD;
                continue;
            }
            0x5580AD => {
                edx = self.m.r32(ebx.wrapping_add(0x48));
                eax = eax.wrapping_mul(0x51C);
                edx = edx.wrapping_mul(0x9C);
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                fl_a = self.m.r32(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4128)); fl_b = 0;
                if fl_a != fl_b { pc = 0x557678; continue; }
                pc = 0x5580CF;
                continue;
            }
            0x5580CF => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x557668;
                continue;
            }
            0x5580D5 => {
                eax = self.m.r32(ebx.wrapping_add(0x60));
                self.m.w32(ebx.wrapping_add(0x438), (eax));
                ecx = self.m.r32(esp.wrapping_add(0x754));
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
            0x5580F5 => {
                edi = self.m.r32(ebx.wrapping_add(0x38));
                edx = self.m.r32(ebp.wrapping_add(0x14));
                fl_a = self.m.r32(edx); fl_b = edi;
                if fl_a != fl_b { pc = 0x557678; continue; }
                pc = 0x558103;
                continue;
            }
            0x558103 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x24));
                eax = self.m.r32(eax.wrapping_add(0xD778));
                fl_a = eax; fl_b = 0xFFFFFFFF;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55814F; continue; }
                pc = 0x558118;
                continue;
            }
            0x558118 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x80)); fl_b = 0;
                if fl_a == fl_b { pc = 0x557678; continue; }
                pc = 0x558125;
                continue;
            }
            0x558125 => {
                fl_a = self.m.r32(edx.wrapping_add(8)); fl_b = 0x28;
                if fl_a == fl_b { pc = 0x55814F; continue; }
                pc = 0x55812B;
                continue;
            }
            0x55812B => {
                edx = self.m.r32(ebx.wrapping_add(0x48));
                edx = edx.wrapping_mul(0x9C);
                esi = edi;
                esi = esi.wrapping_mul(0x51C);
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x4090)); fl_b = 0x64;
                if fl_a == fl_b { pc = 0x557678; continue; }
                pc = 0x55814C;
                continue;
            }
            0x55814C => {
                edx = self.m.r32(ebp.wrapping_add(0x14));
                pc = 0x55814F;
                continue;
            }
            0x55814F => {
                fl_a = self.m.r32(ebx.wrapping_add(0x3C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x557678; continue; }
                pc = 0x558159;
                continue;
            }
            0x558159 => {
                fl_a = eax; fl_b = 0x1E4;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x558170; continue; }
                pc = 0x558160;
                continue;
            }
            0x558160 => {
                eax = self.m.r32(edx.wrapping_add(8));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x558168);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5659f0(&mut r) { self.gen_bt.push(0x558168); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x558168);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x557678; continue; }
                pc = 0x558170;
                continue;
            }
            0x558170 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x44)); fl_b = 0;
                if fl_a != fl_b { pc = 0x557678; continue; }
                pc = 0x55817A;
                continue;
            }
            0x55817A => {
                eax = self.m.r32(ebx.wrapping_add(0x48));
                eax = eax.wrapping_mul(0x9C);
                edx = edi;
                edx = edx.wrapping_mul(0x51C);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4128)); fl_b = 0;
                if fl_a != fl_b { pc = 0x557678; continue; }
                pc = 0x55819B;
                continue;
            }
            0x55819B => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                esi = eax.wrapping_add(0x4628);
                eax = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(eax.wrapping_add(8));
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5581B1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5225e0(&mut r) { self.gen_bt.push(0x5581B1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x5581B1);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x557678; continue; }
                pc = 0x5581B9;
                continue;
            }
            0x5581B9 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                fl_a = eax; fl_b = 0x1A;
                esi = 0x80;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5581D0; continue; }
                pc = 0x5581C7;
                continue;
            }
            0x5581C7 => {
                fl_a = eax; fl_b = 0x1D;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x558260; continue; }
                pc = 0x5581D0;
                continue;
            }
            0x5581D0 => {
                ecx = edi;
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                let addo = self.m.r32(ebx.wrapping_add(0x48));
                ecx = ecx.wrapping_add(self.m.r32(ebx.wrapping_add(0x48)));
                fl_a = ecx; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 2;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5581E3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x5581E3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x5581E3);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x558223; continue; }
                pc = 0x5581E7;
                continue;
            }
            0x5581E7 => {
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = esi;
                if fl_a == fl_b { pc = 0x558223; continue; }
                pc = 0x5581EC;
                continue;
            }
            0x5581EC => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                { let v = 0x719; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax.wrapping_add(0x4624), (6));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x558203);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x558203); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x558203);
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(ecx.wrapping_add(0x7EF4), (eax));
                ecx = self.m.r32(esp.wrapping_add(0x754));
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
            0x558223 => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(0xC));
                ecx = esp.wrapping_add(0x20);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55823B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55823B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x55823B);
                fl_a = self.m.r32(esp.wrapping_add(0x40)); fl_b = 0;
                if fl_a == fl_b { pc = 0x558260; continue; }
                pc = 0x558242;
                continue;
            }
            0x558242 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x1D;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x557678; continue; }
                pc = 0x558255;
                continue;
            }
            0x558255 => {
                fl_a = self.m.r32(esp.wrapping_add(0x3C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x557678; continue; }
                pc = 0x558260;
                continue;
            }
            0x558260 => {
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = esi;
                if fl_a != fl_b { pc = 0x558288; continue; }
                pc = 0x558265;
                continue;
            }
            0x558265 => {
                edx = self.m.r32(ebp.wrapping_add(0x14));
                eax = self.m.r32(edx.wrapping_add(8));
                self.m.w32(ebx.wrapping_add(0x438), (eax));
                ecx = self.m.r32(esp.wrapping_add(0x754));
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
            0x558288 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                esi = self.m.r32(ecx.wrapping_add(0x548));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5582B9; continue; }
                pc = 0x558295;
                continue;
            }
            0x558295 => {
                edx = self.m.r32(esi.wrapping_add(0x1C8));
                fl_a = edx; fl_b = self.m.r32(ebx.wrapping_add(0x38));
                if fl_a != fl_b { pc = 0x5582B9; continue; }
                pc = 0x5582A0;
                continue;
            }
            0x5582A0 => {
                fl_a = self.m.r32(esi.wrapping_add(0x1DC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5582B9; continue; }
                pc = 0x5582A9;
                continue;
            }
            0x5582A9 => {
                edi = self.m.r32(ebp.wrapping_add(0x14));
                fl_a = self.m.r32(edi.wrapping_add(0xC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5582BC; continue; }
                pc = 0x5582B2;
                continue;
            }
            0x5582B2 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5582B7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_569770(&mut r) { self.gen_bt.push(0x5582B7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x5582B7);
                pc = 0x5582BC;
                continue;
            }
            0x5582B9 => {
                edi = self.m.r32(ebp.wrapping_add(0x14));
                pc = 0x5582BC;
                continue;
            }
            0x5582BC => {
                eax = self.m.r32(edi.wrapping_add(8));
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(ebx.wrapping_add(0x60), (eax));
                eax = eax.wrapping_mul(0x1D0);
                let addo = self.m.r32(edx.wrapping_add(0x510));
                eax = eax.wrapping_add(self.m.r32(edx.wrapping_add(0x510)));
                fl_a = eax; fl_b = addo;
                ecx = eax;
                fl_a = self.m.r32(ecx.wrapping_add(0xC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5582F6; continue; }
                pc = 0x5582D9;
                continue;
            }
            0x5582D9 => {
                eax = self.m.r32(edi.wrapping_add(4));
                esi = self.m.r32(edi);
                eax = eax.wrapping_mul(0x9C);
                esi = esi.wrapping_mul(0x51C);
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = self.m.r32(edi.wrapping_add(8));
                self.m.w32(esi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x411C), (edx));
                pc = 0x5582F6;
                continue;
            }
            0x5582F6 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(ebx.wrapping_add(0x68), (0));
                fl_a = self.m.r32(eax.wrapping_add(0x98AC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x558407; continue; }
                pc = 0x55830D;
                continue;
            }
            0x55830D => {
                eax = ebx.wrapping_add(0x3C4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx.wrapping_add(0x3CC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx.wrapping_add(0x3C8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebx.wrapping_add(0x3BC);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx.wrapping_add(0x3B8);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebx.wrapping_add(0x3B0);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx.wrapping_add(0x3C0);
                edx = ebx.wrapping_add(0x3B4);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x558349);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565c10(&mut r) { self.gen_bt.push(0x558349); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x558349);
                fl_a = self.m.r32(ebx.wrapping_add(0x6C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x558359; continue; }
                pc = 0x55834F;
                continue;
            }
            0x55834F => {
                self.m.w32(ebx.wrapping_add(0x400), (0));
                pc = 0x558359;
                continue;
            }
            0x558359 => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x558360);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_556d00(&mut r) { self.gen_bt.push(0x558360); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x558360);
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(0x24));
                edx = (((self.m.r8(ecx.wrapping_add(0xD9DC)) as u32) as u8 as i8 as i32) as u32);
                eax = self.m.r32(ebx.wrapping_add(0x40));
                fl_a = edx; fl_b = eax;
                if fl_a == fl_b { pc = 0x558378; continue; }
                pc = 0x558374;
                continue;
            }
            0x558374 => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x5583D3; continue; }
                pc = 0x558378;
                continue;
            }
            0x558378 => {
                fl_a = self.m.r32(esi); fl_b = 0;
                if fl_a != fl_b { pc = 0x558386; continue; }
                pc = 0x55837D;
                continue;
            }
            0x55837D => {
                fl_a = self.m.r32(ebx.wrapping_add(0x3BC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5583D3; continue; }
                pc = 0x558386;
                continue;
            }
            0x558386 => {
                eax = self.m.r32(ecx.wrapping_add(0xD778));
                fl_a = eax; fl_b = 0x1E3;
                eax = eax.wrapping_sub(0x1E3);
                fl_a = eax; fl_b = 4;
                if fl_a >= fl_b { pc = 0x5583CC; continue; }
                pc = 0x558396;
                continue;
            }
            0x558396 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x14);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5583A1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x5583A1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x5583A1);
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(0xC));
                ecx = esp.wrapping_add(0x3B8);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5583BC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5583BC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x5583BC);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x3CC)); fl_b = eax;
                eax = (eax & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5583D3; continue; }
                pc = 0x5583CC;
                continue;
            }
            0x5583CC => {
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5583D3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_556d30(&mut r) { self.gen_bt.push(0x5583D3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x5583D3);
                pc = 0x5583D3;
                continue;
            }
            0x5583D3 => {
                eax = self.m.r32(ebx.wrapping_add(0x60));
                fl_a = eax; fl_b = 0x22;
                edi = self.m.r32(ebp.wrapping_add(0x14));
                if fl_a == fl_b { pc = 0x5583E3; continue; }
                pc = 0x5583DE;
                continue;
            }
            0x5583DE => {
                fl_a = eax; fl_b = 0x24;
                if fl_a != fl_b { pc = 0x558407; continue; }
                pc = 0x5583E3;
                continue;
            }
            0x5583E3 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(ebx.wrapping_add(0x3F0));
                edx = eax.wrapping_add(0x7384);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = eax.wrapping_add(0x7380);
                eax = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x384));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x558407);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5593c0(&mut r) { self.gen_bt.push(0x558407); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x558407);
                pc = 0x558407;
                continue;
            }
            0x558407 => {
                eax = self.m.r32(ebp.wrapping_add(0x10));
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x55766D;
                continue;
            }
            0x558415 => {
                eax = self.m.r32(ebx.wrapping_add(0x38));
                esi = self.m.r32(ebp.wrapping_add(0x14));
                fl_a = self.m.r32(esi); fl_b = eax;
                if fl_a != fl_b { pc = 0x557678; continue; }
                pc = 0x558423;
                continue;
            }
            0x558423 => {
                edx = 1;
                self.m.w32(ebx.wrapping_add(0x4C), (edx));
                fl_a = self.m.r32(esi.wrapping_add(0x18)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55845B; continue; }
                pc = 0x558431;
                continue;
            }
            0x558431 => {
                fl_a = self.m.r32(esi.wrapping_add(0x10)); fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55845B; continue; }
                pc = 0x558436;
                continue;
            }
            0x558436 => {
                ecx = self.m.r32(ebx.wrapping_add(0x60));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                let addo = 0x4628;
                ecx = ecx.wrapping_add(0x4628);
                fl_a = ecx; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x558448);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_522680(&mut r) { self.gen_bt.push(0x558448); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x558448);
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x548));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55845B; continue; }
                pc = 0x558455;
                continue;
            }
            0x558455 => {
                self.m.w32(eax.wrapping_add(0x1CC), (edx));
                pc = 0x55845B;
                continue;
            }
            0x55845B => {
                eax = self.m.r32(esi.wrapping_add(0xC));
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5584E9; continue; }
                pc = 0x558466;
                continue;
            }
            0x558466 => {
                ecx = esi;
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(8));
                eax = eax.wrapping_sub(self.m.r32(ecx.wrapping_add(8)));
                esi = edx;
                edi = eax;
                if fl_a != fl_b { pc = 0x55847E; continue; }
                pc = 0x558471;
                continue;
            }
            0x558471 => {
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x18));
                { let v = 0x6B3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5584CD;
                continue;
            }
            0x55847E => {
                fl_a = edi; fl_b = 1;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5584C2; continue; }
                pc = 0x558483;
                continue;
            }
            0x558483 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = (eax & !0xFF) | (((self.m.r8(ecx.wrapping_add(0x7E27)) as u32)) & 0xFF);
                ecx = self.m.r32(ecx.wrapping_add(0x18));
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                { let v = 0x6B5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                eax = eax & 3;
                fl_a = eax; fl_b = 0;
                esi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5584A3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x5584A3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x5584A3);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5584AD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x5584AD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x5584AD);
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                edx = 0;
                fl_a = 0; fl_b = 0;
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = (((self.m.r8(ecx.wrapping_add(0x7E27)) as u32)) & 0xFF); fl_b = (((edx & 0xFF)) & 0xFF);
                edx = (edx & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                esi = edx;
                pc = 0x5584D3;
                continue;
            }
            0x5584C2 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x18));
                { let v = 0x6B4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5584CD;
                continue;
            }
            0x5584CD => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5584D3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x5584D3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x5584D3);
                pc = 0x5584D3;
                continue;
            }
            0x5584D3 => {
                ecx = self.m.r32(ebx.wrapping_add(0x50));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                let addo = 0x11;
                ecx = ecx.wrapping_add(0x11);
                fl_a = ecx; fl_b = addo;
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5584E3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547fc0(&mut r) { self.gen_bt.push(0x5584E3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x5584E3);
                esi = self.m.r32(ebp.wrapping_add(0x14));
                edi = self.m.r32(ebp.wrapping_add(0xC));
                pc = 0x5584E9;
                continue;
            }
            0x5584E9 => {
                ecx = self.m.r32(esi.wrapping_add(8));
                fl_a = ecx; fl_b = self.m.r32(esi.wrapping_add(0xC));
                if fl_a != fl_b { pc = 0x5584F8; continue; }
                pc = 0x5584F1;
                continue;
            }
            0x5584F1 => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5584F8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_556d00(&mut r) { self.gen_bt.push(0x5584F8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x5584F8);
                pc = 0x5584F8;
                continue;
            }
            0x5584F8 => {
                edx = self.m.r32(ebp.wrapping_add(0x10));
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x557671;
                continue;
            }
            0x558507 => {
                eax = self.m.r32(ebx.wrapping_add(0x38));
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                fl_a = self.m.r32(ecx); fl_b = eax;
                if fl_a != fl_b { pc = 0x557678; continue; }
                pc = 0x558515;
                continue;
            }
            0x558515 => {
                edx = self.m.r32(ebx.wrapping_add(0x48));
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                edx = edx.wrapping_mul(0x9C);
                esi = eax;
                esi = esi.wrapping_mul(0x51C);
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x40EC)); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x558574; continue; }
                pc = 0x558535;
                continue;
            }
            0x558535 => {
                edi = self.m.r32(ebx.wrapping_add(0x60));
                esi = self.m.r32(ecx.wrapping_add(0x510));
                edx = edi;
                edx = edx.wrapping_mul(0x1D0);
                fl_a = self.m.r32(edx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0xC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55855C; continue; }
                pc = 0x55854D;
                continue;
            }
            0x55854D => {
                eax = self.m.r32(ebx.wrapping_add(0x48));
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x558557);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_556230(&mut r) { self.gen_bt.push(0x558557); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x558557);
                self.m.w32(ebx.wrapping_add(0x64), (eax));
                pc = 0x55857B;
                continue;
            }
            0x55855C => {
                esi = ecx.wrapping_add(0x4628);
                edx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x558569);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5225e0(&mut r) { self.gen_bt.push(0x558569); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x558569);
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                eax = eax & edi;
                fl_a = eax; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x64), (eax));
                pc = 0x55857B;
                continue;
            }
            0x558574 => {
                self.m.w32(ebx.wrapping_add(0x64), (0));
                pc = 0x55857B;
                continue;
            }
            0x55857B => {
                fl_a = self.m.r32(ebx.wrapping_add(0x4C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x558588; continue; }
                pc = 0x558581;
                continue;
            }
            0x558581 => {
                edx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x558588);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_558e80(&mut r) { self.gen_bt.push(0x558588); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x558588);
                pc = 0x558588;
                continue;
            }
            0x558588 => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55858F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_556d00(&mut r) { self.gen_bt.push(0x55858F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x55858F);
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x558596);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_558ee0(&mut r) { self.gen_bt.push(0x558596); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x558596);
                fl_a = self.m.r32(ebx.wrapping_add(0x3F0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x557678; continue; }
                pc = 0x5585A3;
                continue;
            }
            0x5585A3 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x165;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x557678; continue; }
                pc = 0x5585B9;
                continue;
            }
            0x5585B9 => {
                self.m.w32(ebx.wrapping_add(0x3F0), (1));
                ecx = self.m.r32(esp.wrapping_add(0x754));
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
            0x5585DA => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5585E1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_556d00(&mut r) { self.gen_bt.push(0x5585E1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x5585E1);
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5585E8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_558ee0(&mut r) { self.gen_bt.push(0x5585E8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x5585E8);
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebx.wrapping_add(0x410)); fl_b = esi;
                if fl_a != fl_b { pc = 0x5585F8; continue; }
                pc = 0x5585F2;
                continue;
            }
            0x5585F2 => {
                self.m.w32(ebx.wrapping_add(0x400), (esi));
                pc = 0x5585F8;
                continue;
            }
            0x5585F8 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x4C)); fl_b = esi;
                if fl_a == fl_b { pc = 0x558616; continue; }
                pc = 0x5585FD;
                continue;
            }
            0x5585FD => {
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x1E7;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x558616; continue; }
                pc = 0x55860F;
                continue;
            }
            0x55860F => {
                edx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x558616);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_558e80(&mut r) { self.gen_bt.push(0x558616); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x558616);
                pc = 0x558616;
                continue;
            }
            0x558616 => {
                self.m.w32(ebx.wrapping_add(0x60), (esi));
                self.m.w32(ebx.wrapping_add(0x64), (esi));
                ebx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(ebx.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD962)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x557678; continue; }
                pc = 0x55862F;
                continue;
            }
            0x55862F => {
                self.m.w32(ebx.wrapping_add(0x5EC), (esi));
                ecx = self.m.r32(esp.wrapping_add(0x754));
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
            0x55864C => {
                esi = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(esi);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x558659);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_558fd0(&mut r) { self.gen_bt.push(0x558659); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x558659);
                eax = self.m.r32(ebp.wrapping_add(0x10));
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x557671;
                continue;
            }
            0x558668 => {
                esi = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(esi.wrapping_add(0x548));
                edx = self.m.r32(ecx.wrapping_add(0x1C8));
                fl_a = edx; fl_b = self.m.r32(ebx.wrapping_add(0x38));
                if fl_a != fl_b { pc = 0x5586D7; continue; }
                pc = 0x55867C;
                continue;
            }
            0x55867C => {
                fl_a = self.m.r32(ecx.wrapping_add(0x1DC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5586D7; continue; }
                pc = 0x558685;
                continue;
            }
            0x558685 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55868A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5694f0(&mut r) { self.gen_bt.push(0x55868A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x55868A);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5586D7; continue; }
                pc = 0x55868E;
                continue;
            }
            0x55868E => {
                ecx = self.m.r32(esi.wrapping_add(0x10));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(4));
                edx = esp.wrapping_add(0x1C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x1C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x1C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5586A7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5586A7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x5586A7);
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(0x10));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5586B4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5586B4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x5586B4);
                eax = self.m.r32(esp.wrapping_add(0x18));
                ecx = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(edx.wrapping_add(0x548));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5586D0; continue; }
                pc = 0x5586CD;
                continue;
            }
            0x5586CD => {
                self.m.w32(edx.wrapping_add(0x3C), (ecx));
                pc = 0x5586D0;
                continue;
            }
            0x5586D0 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5586D7; continue; }
                pc = 0x5586D4;
                continue;
            }
            0x5586D4 => {
                self.m.w32(edx.wrapping_add(0x40), (eax));
                pc = 0x5586D7;
                continue;
            }
            0x5586D7 => {
                eax = self.m.r32(ebp.wrapping_add(0x14));
                ecx = self.m.r32(eax.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5586E4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55a0c0(&mut r) { self.gen_bt.push(0x5586E4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x5586E4);
                ecx = self.m.r32(esp.wrapping_add(0x754));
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
            0x5586FB => {
                edx = self.m.r32(ebp.wrapping_add(0x14));
                eax = self.m.r32(edx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x558706);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_556a40(&mut r) { self.gen_bt.push(0x558706); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x558706);
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                esi = self.m.r32(ecx.wrapping_add(0x548));
                eax = self.m.r32(ebx.wrapping_add(0x38));
                fl_a = self.m.r32(esi.wrapping_add(0x1C8)); fl_b = eax;
                if fl_a != fl_b { pc = 0x557678; continue; }
                pc = 0x55871E;
                continue;
            }
            0x55871E => {
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(0xDB08)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x558783; continue; }
                pc = 0x55872A;
                continue;
            }
            0x55872A => {
                edx = (((self.m.r8(edx.wrapping_add(0xD9DC)) as u32) as u8 as i8 as i32) as u32);
                fl_a = edx; fl_b = self.m.r32(ebx.wrapping_add(0x40));
                if fl_a != fl_b { pc = 0x558783; continue; }
                pc = 0x558736;
                continue;
            }
            0x558736 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x98AC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x558783; continue; }
                pc = 0x55873F;
                continue;
            }
            0x55873F => {
                fl_a = self.m.r32(ebx.wrapping_add(0x3C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x558783; continue; }
                pc = 0x558745;
                continue;
            }
            0x558745 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x4C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x558783; continue; }
                pc = 0x55874B;
                continue;
            }
            0x55874B => {
                fl_a = self.m.r32(ebx.wrapping_add(0x44)); fl_b = 0;
                if fl_a != fl_b { pc = 0x558783; continue; }
                pc = 0x558751;
                continue;
            }
            0x558751 => {
                edx = self.m.r32(ebx.wrapping_add(0x48));
                eax = eax.wrapping_mul(0x51C);
                edx = edx.wrapping_mul(0x9C);
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(eax.wrapping_add(0x4128)); fl_b = 0;
                if fl_a != fl_b { pc = 0x558783; continue; }
                pc = 0x55876D;
                continue;
            }
            0x55876D => {
                fl_a = self.m.r32(ebx.wrapping_add(0x80)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55877F; continue; }
                pc = 0x558776;
                continue;
            }
            0x558776 => {
                fl_a = self.m.r32(eax.wrapping_add(0x4090)); fl_b = 0x64;
                if fl_a != fl_b { pc = 0x558783; continue; }
                pc = 0x55877F;
                continue;
            }
            0x55877F => {
                eax = (eax & !0xFF) | ((1) & 0xFF);
                pc = 0x558785;
                continue;
            }
            0x558783 => {
                eax = (eax & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                pc = 0x558785;
                continue;
            }
            0x558785 => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x1D0)) as u32)) & 0xFF); fl_b = (((eax & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x557678; continue; }
                pc = 0x558791;
                continue;
            }
            0x558791 => {
                self.m.w8(esi.wrapping_add(0x1D0), ((eax & 0xFF)) as u8);
                ebx = self.m.r32(ebx.wrapping_add(0x2C));
                fl_a = self.m.r32(ebx.wrapping_add(0x7EF8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x557678; continue; }
                pc = 0x5587A7;
                continue;
            }
            0x5587A7 => {
                eax = self.m.r32(ebx.wrapping_add(0x548));
                self.m.w32(eax.wrapping_add(0x1CC), (1));
                ecx = self.m.r32(esp.wrapping_add(0x754));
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
            0x5587CE => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0xFFFFFFFF;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x557664; continue; }
                pc = 0x5587E1;
                continue;
            }
            0x5587E1 => {
                ecx = self.m.r32(ebx.wrapping_add(0x38));
                eax = self.m.r32(ebp.wrapping_add(0x14));
                fl_a = self.m.r32(eax); fl_b = ecx;
                if fl_a != fl_b { pc = 0x557678; continue; }
                pc = 0x5587EF;
                continue;
            }
            0x5587EF => {
                fl_a = self.m.r32(ebx.wrapping_add(0x44)); fl_b = 0;
                if fl_a != fl_b { pc = 0x557678; continue; }
                pc = 0x5587F9;
                continue;
            }
            0x5587F9 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x3C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x557678; continue; }
                pc = 0x558803;
                continue;
            }
            0x558803 => {
                fl_a = edi; fl_b = 0x26;
                if fl_a != fl_b { pc = 0x558822; continue; }
                pc = 0x558808;
                continue;
            }
            0x558808 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x400)); fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x54), (0));
                if fl_a == fl_b { pc = 0x558822; continue; }
                pc = 0x558818;
                continue;
            }
            0x558818 => {
                self.m.w32(ebx.wrapping_add(0x410), (1));
                pc = 0x558822;
                continue;
            }
            0x558822 => {
                edx = self.m.r32(ebp.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                let addo = self.m.r32(ebx.wrapping_add(0x48));
                ecx = ecx.wrapping_add(self.m.r32(ebx.wrapping_add(0x48)));
                fl_a = ecx; fl_b = addo;
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55883B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562ef0(&mut r) { self.gen_bt.push(0x55883B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x55883B);
                ecx = self.m.r32(esp.wrapping_add(0x754));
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
            0x558852 => {
                ecx = self.m.r32(ebx.wrapping_add(0x3D8));
                edi = self.m.r32(ebx.wrapping_add(0x3D4));
                let addo = 0xCCC;
                { let v = (self.m.r32(ebx.wrapping_add(0x40C)).wrapping_add(0xCCC)); self.m.w32(ebx.wrapping_add(0x40C), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x40C)); fl_b = addo;
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                if fl_a == fl_b { pc = 0x5588C8; continue; }
                pc = 0x55886C;
                continue;
            }
            0x55886C => {
                eax = ecx;
                edx = 0x3333;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                esi = eax;
                esi = (esi >> 16) | (edx.wrapping_shl(16));
                fl_a = esi; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = esi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x400;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x558896; continue; }
                pc = 0x55888C;
                continue;
            }
            0x55888C => {
                let addo = edi;
                esi = esi.wrapping_add(edi);
                fl_a = esi; fl_b = addo;
                self.m.w32(ebx.wrapping_add(0x3D4), (esi));
                pc = 0x5588C8;
                continue;
            }
            0x558896 => {
                eax = ecx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x400;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5588BC; continue; }
                pc = 0x5588A4;
                continue;
            }
            0x5588A4 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                eax = (eax & !0xFF) | ((((fl_a as i32) <= 0) as u32) & 0xFF);
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                eax = eax & 0x800;
                fl_a = eax; fl_b = 0;
                let addo = 0xFFFFFC00;
                eax = eax.wrapping_add(0xFFFFFC00);
                fl_a = eax; fl_b = addo;
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                pc = 0x5588C2;
                continue;
            }
            0x5588BC => {
                eax = self.m.r32(ebx.wrapping_add(0x3D8));
                pc = 0x5588C2;
                continue;
            }
            0x5588C2 => {
                self.m.w32(ebx.wrapping_add(0x3D4), (eax));
                pc = 0x5588C8;
                continue;
            }
            0x5588C8 => {
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(ebp.wrapping_add(0x10));
                eax = self.m.r32(ebp.wrapping_add(0xC));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x557671;
                continue;
            }
            0x5588DD => {
                edx = self.m.r32(ebp.wrapping_add(0x14));
                eax = self.m.r32(ebp.wrapping_add(0x10));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebp.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5588F3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562f30(&mut r) { self.gen_bt.push(0x5588F3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x5588F3);
                edi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5588FA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_557270(&mut r) { self.gen_bt.push(0x5588FA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x5588FA);
                fl_a = self.m.r32(ebx.wrapping_add(0x3DC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x558924; continue; }
                pc = 0x558903;
                continue;
            }
            0x558903 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(eax.wrapping_add(0x7384));
                ecx = self.m.r32(eax.wrapping_add(0x7380));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55891A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547d10(&mut r) { self.gen_bt.push(0x55891A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x55891A);
                self.m.w32(ebx.wrapping_add(0x3DC), (0));
                pc = 0x558924;
                continue;
            }
            0x558924 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x558929);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55aeb0(&mut r) { self.gen_bt.push(0x558929); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x558929);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55892E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55ae50(&mut r) { self.gen_bt.push(0x55892E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x55892E);
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x558935);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_558d40(&mut r) { self.gen_bt.push(0x558935); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x558935);
                ecx = self.m.r32(esp.wrapping_add(0x754));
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
            0x55894C => {
                esi = self.m.r32(ebp.wrapping_add(0x14));
                eax = self.m.r32(esi);
                fl_a = eax; fl_b = self.m.r32(ebx.wrapping_add(0x38));
                if fl_a != fl_b { pc = 0x557678; continue; }
                pc = 0x55895A;
                continue;
            }
            0x55895A => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0xF5;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55897E; continue; }
                pc = 0x55896C;
                continue;
            }
            0x55896C => {
                eax = self.m.r32(ebp.wrapping_add(0x10));
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x2A; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55897E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562f30(&mut r) { self.gen_bt.push(0x55897E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x55897E);
                pc = 0x55897E;
                continue;
            }
            0x55897E => {
                edx = self.m.r32(ebx.wrapping_add(0x38));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                edx = edx.wrapping_mul(0x51C);
                self.m.w32(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4618), (1));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x557668;
                continue;
            }
            0x55899B => {
                eax = self.m.r32(ebp.wrapping_add(0x14));
                ecx = self.m.r32(eax);
                fl_a = ecx; fl_b = self.m.r32(ebx.wrapping_add(0x38));
                if fl_a != fl_b { pc = 0x557678; continue; }
                pc = 0x5589A9;
                continue;
            }
            0x5589A9 => {
                edx = self.m.r32(ebp.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x557671;
                continue;
            }
            0x5589B8 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x3C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x557678; continue; }
                pc = 0x5589C2;
                continue;
            }
            0x5589C2 => {
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(ebp.wrapping_add(0x10));
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebx.wrapping_add(0x38));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                let addo = self.m.r32(ebx.wrapping_add(0x48));
                ecx = ecx.wrapping_add(self.m.r32(ebx.wrapping_add(0x48)));
                fl_a = ecx; fl_b = addo;
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5589E1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562ef0(&mut r) { self.gen_bt.push(0x5589E1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x557310, 0x5589E1);
                ecx = self.m.r32(esp.wrapping_add(0x754));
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
            0x5589F8 => {
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(ecx);
                fl_a = edx; fl_b = self.m.r32(ebx.wrapping_add(0x38));
                if fl_a != fl_b { pc = 0x557678; continue; }
                pc = 0x558A06;
                continue;
            }
            0x558A06 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x3C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x557678; continue; }
                pc = 0x558A10;
                continue;
            }
            0x558A10 => {
                ecx = self.m.r32(esp.wrapping_add(0x754));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebx.wrapping_add(0x434), (1));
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

}
