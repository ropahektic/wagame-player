//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x558bb0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_558bb0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x558BB0, 0);
        let mut pc = 0x558BB0u32;
        loop {
            match pc {
            0x558BB0 => {
                fl_a = self.m.r32(esi.wrapping_add(0x78)); fl_b = 0;
                if fl_a == fl_b { pc = 0x558BDC; continue; }
                pc = 0x558BB6;
                continue;
            }
            0x558BB6 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x14);
                self.m.w32(esi.wrapping_add(0x78), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x558BC8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x558BC8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x558BB0, 0x558BC8);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x558BDC; continue; }
                pc = 0x558BCC;
                continue;
            }
            0x558BCC => {
                edx = self.m.r32(eax);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x61; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x558BDC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x558BDC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x558BB0, 0x558BDC);
                pc = 0x558BDC;
                continue;
            }
            0x558BDC => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x558be0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_558be0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x558BE0, 0);
        let mut pc = 0x558BE0u32;
        loop {
            match pc {
            0x558BE0 => {
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                fl_a = self.m.r32(esi.wrapping_add(0x78)); fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x558CE8; continue; }
                pc = 0x558BF3;
                continue;
            }
            0x558BF3 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x77D4));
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
                fl_a = (((eax & 0xFF) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x558C1A; continue; }
                pc = 0x558C11;
                continue;
            }
            0x558C11 => {
                edx = self.m.r32(esi.wrapping_add(0x50));
                self.m.w32(esp.wrapping_add(0x10), (edx));
                pc = 0x558C22;
                continue;
            }
            0x558C1A => {
                self.m.w32(esp.wrapping_add(0x10), (6));
                pc = 0x558C22;
                continue;
            }
            0x558C22 => {
                eax = self.m.r32(ecx.wrapping_add(0x18));
                { let v = 0x6C7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x558C30);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x558C30); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x558BE0, 0x558C30);
                ecx = self.m.r32(esi.wrapping_add(0x78));
                edi = eax;
                let addo = 0x3E7;
                ecx = ecx.wrapping_add(0x3E7);
                fl_a = ecx; fl_b = addo;
                eax = 0x10624DD3;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ecx = self.m.r32(esi.wrapping_add(0x38));
                fl_c = (((edx as i32) >> (6 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (6 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ecx = ecx.wrapping_mul(0xBB8);
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(edx.wrapping_add(0x24));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(0x762);
                edx = 5;
                ebp = edx;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x669EDC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x558C7D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x558C7D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x558BE0, 0x558C7D);
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x7324));
                edi = self.m.r32(ecx.wrapping_add(0x7328));
                let addo = 0x20;
                esp = esp.wrapping_add(0x20);
                fl_a = esp; fl_b = addo;
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = esp.wrapping_add(0x18);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = esp.wrapping_add(0x20);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x20));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ecx.wrapping_add(0x544));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x558CB2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb070(&mut r) { self.gen_bt.push(0x558CB2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x558BE0, 0x558CB2);
                ecx = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(esp.wrapping_add(0x18));
                esi = self.m.r32(esi.wrapping_add(0x2C));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x524));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x77B0));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                edx = 0x40;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x558CE8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542170(&mut r) { self.gen_bt.push(0x558CE8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x558BE0, 0x558CE8);
                pc = 0x558CE8;
                continue;
            }
            0x558CE8 => {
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

    /// WA 0x558cf0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_558cf0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x558CF0, 0);
        let mut pc = 0x558CF0u32;
        loop {
            match pc {
            0x558CF0 => {
                edx = self.m.r32(ecx.wrapping_add(0x2C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(edx.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xDB08)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x558D3E; continue; }
                pc = 0x558D02;
                continue;
            }
            0x558D02 => {
                eax = (((self.m.r8(eax.wrapping_add(0xD9DC)) as u32) as u8 as i8 as i32) as u32);
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0x40));
                if fl_a == fl_b { pc = 0x558D14; continue; }
                pc = 0x558D0E;
                continue;
            }
            0x558D0E => {
                fl_a = self.m.r32(edx.wrapping_add(0x1C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x558D3E; continue; }
                pc = 0x558D14;
                continue;
            }
            0x558D14 => {
                fl_c = ((esi as u64) >> (32 - 16)) as u32 & 1;
                esi = esi.wrapping_shl(0x10 & 31);
                fl_a = esi; fl_b = 0;
                eax = 0x2AAAAAAB;
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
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
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 0x13333;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x5C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x558D3E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546e20(&mut r) { self.gen_bt.push(0x558D3E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x558CF0, 0x558D3E);
                pc = 0x558D3E;
                continue;
            }
            0x558D3E => {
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

    /// WA 0x558d40 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_558d40(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x558D40, 0);
        let mut pc = 0x558D40u32;
        loop {
            match pc {
            0x558D40 => {
                eax = self.m.r32(esi.wrapping_add(0x78));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x558DDC; continue; }
                pc = 0x558D4B;
                continue;
            }
            0x558D4B => {
                ecx = eax.wrapping_sub(0x14);
                fl_a = ecx & ecx; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x78), (ecx));
                if (fl_a as i32) > 0 { pc = 0x558D85; continue; }
                pc = 0x558D55;
                continue;
            }
            0x558D55 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                ecx = esi;
                self.m.w32(esi.wrapping_add(0x78), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x558D65);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_558cf0(&mut r) { self.gen_bt.push(0x558D65); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x558D40, 0x558D65);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x14);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x558D70);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x558D70); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x558D40, 0x558D70);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x558DDC; continue; }
                pc = 0x558D74;
                continue;
            }
            0x558D74 => {
                edx = self.m.r32(eax);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x61; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x558D84);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x558D84); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x558D40, 0x558D84);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x558D85 => {
                fl_a = ecx; fl_b = 0xBB8;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x558DD6; continue; }
                pc = 0x558D8D;
                continue;
            }
            0x558D8D => {
                edx = self.m.r32(esi.wrapping_add(0x7C));
                eax = 0x10624DD3;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (6 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (6 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = edx;
                fl_c = (edi >> (31 - 1)) & 1;
                edi = (edi >> (0x1F & 31));
                fl_a = edi; fl_b = 0;
                let addo = edx;
                edi = edi.wrapping_add(edx);
                fl_a = edi; fl_b = addo;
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
                fl_a = edi; fl_b = eax;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == fl_b { pc = 0x558DD6; continue; }
                pc = 0x558DB8;
                continue;
            }
            0x558DB8 => {
                let addo = 0x3E7;
                ecx = ecx.wrapping_add(0x3E7);
                fl_a = ecx; fl_b = addo;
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
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x558DD6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_558cf0(&mut r) { self.gen_bt.push(0x558DD6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x558D40, 0x558DD6);
                pc = 0x558DD6;
                continue;
            }
            0x558DD6 => {
                ecx = self.m.r32(esi.wrapping_add(0x78));
                self.m.w32(esi.wrapping_add(0x7C), (ecx));
                pc = 0x558DDC;
                continue;
            }
            0x558DDC => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x558de0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_558de0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x558DE0, 0);
        let mut pc = 0x558DE0u32;
        loop {
            match pc {
            0x558DE0 => {
                fl_a = self.m.r32(esp.wrapping_add(4)); fl_b = 0x7D5;
                if fl_a == fl_b { pc = 0x558DEF; continue; }
                pc = 0x558DEA;
                continue;
            }
            0x558DEA => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x558DEF => {
                edx = self.m.r32(ecx.wrapping_add(0x44));
                eax = self.m.r32(esp.wrapping_add(0xC));
                self.m.w32(eax, (edx));
                edx = self.m.r32(ecx.wrapping_add(0x3C));
                self.m.w32(eax.wrapping_add(4), (edx));
                edx = self.m.r32(ecx.wrapping_add(0x6C));
                self.m.w32(eax.wrapping_add(8), (edx));
                edx = self.m.r32(ecx.wrapping_add(0x80));
                self.m.w32(eax.wrapping_add(0xC), (edx));
                edx = self.m.r32(ecx.wrapping_add(0x60));
                self.m.w32(eax.wrapping_add(0x10), (edx));
                ecx = self.m.r32(ecx.wrapping_add(0x4C));
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                eax = 1;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x558e30 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_558e30(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x558E30, 0);
        let mut pc = 0x558E30u32;
        loop {
            match pc {
            0x558E30 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(eax.wrapping_add(0x38));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(eax.wrapping_add(0x48));
                eax = self.m.r32(ebp.wrapping_add(8));
                ebx = 1;
                ecx = ebx.wrapping_add(0x13);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x558E50);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9330(&mut r) { self.gen_bt.push(0x558E50); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x558E30, 0x558E50);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x558E69; continue; }
                pc = 0x558E54;
                continue;
            }
            0x558E54 => {
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                self.m.w32(eax, (0x33));
                self.m.w32(eax.wrapping_add(4), (esi));
                self.m.w32(eax.wrapping_add(8), (edi));
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                self.m.w32(eax.wrapping_add(0x10), (ebx));
                pc = 0x558E69;
                continue;
            }
            0x558E69 => {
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

    /// WA 0x558e80 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_558e80(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x558E80, 0);
        let mut pc = 0x558E80u32;
        loop {
            match pc {
            0x558E80 => {
                eax = self.m.r32(edx.wrapping_add(0x2C));
                self.m.w32(edx.wrapping_add(0x4C), (0));
                eax = self.m.r32(eax.wrapping_add(0x548));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x558E9E; continue; }
                pc = 0x558E94;
                continue;
            }
            0x558E94 => {
                self.m.w32(eax.wrapping_add(0x1CC), (1));
                pc = 0x558E9E;
                continue;
            }
            0x558E9E => {
                ecx = self.m.r32(edx.wrapping_add(0x38));
                eax = self.m.r32(edx.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x51C);
                ecx = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x462C));
                let addo = 0x4628;
                eax = eax.wrapping_add(0x4628);
                fl_a = eax; fl_b = addo;
                ecx = ecx.wrapping_mul(0x8E);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(edx.wrapping_add(0x60));
                let addo = esi;
                ecx = ecx.wrapping_add(esi);
                fl_a = ecx; fl_b = addo;
                eax = eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x1EB4);
                ecx = self.m.r32(eax);
                fl_a = ecx & ecx; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if (fl_a as i32) <= 0 { pc = 0x558ED5; continue; }
                pc = 0x558ED0;
                continue;
            }
            0x558ED0 => {
                let addo = 0xFFFFFFFF;
                ecx = ecx.wrapping_add(0xFFFFFFFF);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax, (ecx));
                pc = 0x558ED5;
                continue;
            }
            0x558ED5 => {
                self.m.w32(edx.wrapping_add(0x60), (0));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x558ee0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_558ee0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x558EE0, 0);
        let mut pc = 0x558EE0u32;
        loop {
            match pc {
            0x558EE0 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax.wrapping_add(0x3B0), (ecx));
                self.m.w32(eax.wrapping_add(0x3B4), (ecx));
                self.m.w32(eax.wrapping_add(0x3B8), (ecx));
                self.m.w32(eax.wrapping_add(0x3BC), (ecx));
                self.m.w32(eax.wrapping_add(0x3C0), (ecx));
                self.m.w32(eax.wrapping_add(0x3C4), (ecx));
                self.m.w32(eax.wrapping_add(0x3C8), (ecx));
                self.m.w32(eax.wrapping_add(0x3CC), (ecx));
                self.m.w32(eax.wrapping_add(0x424), (ecx));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x558f20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_558f20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x558F20, 0);
        let mut pc = 0x558F20u32;
        loop {
            match pc {
            0x558F20 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(eax.wrapping_add(0x3FC));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebx; fl_b = edi;
                self.m.w32(eax.wrapping_add(0x414), (edi));
                self.m.w32(eax.wrapping_add(0x41C), (edi));
                self.m.w32(eax.wrapping_add(0x428), (edi));
                self.m.w32(eax.wrapping_add(0x434), (edi));
                self.m.w32(eax.wrapping_add(0x3B0), (edi));
                self.m.w32(eax.wrapping_add(0x3B4), (edi));
                self.m.w32(eax.wrapping_add(0x3B8), (edi));
                self.m.w32(eax.wrapping_add(0x3BC), (edi));
                self.m.w32(eax.wrapping_add(0x3C0), (edi));
                self.m.w32(eax.wrapping_add(0x3C4), (edi));
                self.m.w32(eax.wrapping_add(0x3C8), (edi));
                self.m.w32(eax.wrapping_add(0x3CC), (edi));
                self.m.w32(eax.wrapping_add(0x424), (edi));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x558FC6; continue; }
                pc = 0x558F7C;
                continue;
            }
            0x558F7C => {
                eax = self.m.r32(eax.wrapping_add(0x2C));
                edx = (((self.m.r16(eax.wrapping_add(0x777A)) as u32) as u16 as i16 as i32) as u32);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx; fl_b = edi;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x558FB9; continue; }
                pc = 0x558F8E;
                continue;
            }
            0x558F8E => {
                esi = eax.wrapping_add(0x775A);
                pc = 0x558F94;
                continue;
            }
            0x558F94 => {
                ebp = (((self.m.r16(esi) as u32) as u16 as i16 as i32) as u32);
                fl_a = ebp; fl_b = ebx;
                if fl_a == fl_b { pc = 0x558FB5; continue; }
                pc = 0x558F9B;
                continue;
            }
            0x558F9B => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 2;
                esi = esi.wrapping_add(2);
                fl_a = esi; fl_b = addo;
                fl_a = ecx; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x558F94; continue; }
                pc = 0x558FA5;
                continue;
            }
            0x558FA5 => {
                ecx = self.m.r32(eax);
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x558FB0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x558FB0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x558F20, 0x558FB0);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x558FB5 => {
                fl_a = ecx; fl_b = edi;
                if fl_a == fl_b { pc = 0x558FC4; continue; }
                pc = 0x558FB9;
                continue;
            }
            0x558FB9 => {
                ecx = self.m.r32(eax);
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x558FC4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x558FC4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x558F20, 0x558FC4);
                pc = 0x558FC4;
                continue;
            }
            0x558FC4 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x558FC6;
                continue;
            }
            0x558FC6 => {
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

    /// WA 0x558fd0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_558fd0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x558FD0, 0);
        let mut pc = 0x558FD0u32;
        loop {
            match pc {
            0x558FD0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x7EF8)); fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x559078; continue; }
                pc = 0x558FEA;
                continue;
            }
            0x558FEA => {
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = (((self.m.r8(ecx.wrapping_add(0xD9DC)) as u32) as u8 as i8 as i32) as u32);
                fl_a = edx; fl_b = self.m.r32(esi.wrapping_add(0x40));
                if fl_a != fl_b { pc = 0x559078; continue; }
                pc = 0x558FF9;
                continue;
            }
            0x558FF9 => {
                fl_a = self.m.r32(eax.wrapping_add(0x98AC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x559078; continue; }
                pc = 0x559002;
                continue;
            }
            0x559002 => {
                fl_a = self.m.r32(esi.wrapping_add(0x3C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x559078; continue; }
                pc = 0x559008;
                continue;
            }
            0x559008 => {
                fl_a = self.m.r32(esi.wrapping_add(0x6C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x559014; continue; }
                pc = 0x55900E;
                continue;
            }
            0x55900E => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x559014);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55a4e0(&mut r) { self.gen_bt.push(0x559014); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x558FD0, 0x559014);
                pc = 0x559014;
                continue;
            }
            0x559014 => {
                fl_a = self.m.r32(esi.wrapping_add(0x44)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55906F; continue; }
                pc = 0x55901A;
                continue;
            }
            0x55901A => {
                fl_a = self.m.r32(esi.wrapping_add(0x70)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55903C; continue; }
                pc = 0x559020;
                continue;
            }
            0x559020 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x1E7;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55903C; continue; }
                pc = 0x559032;
                continue;
            }
            0x559032 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55903C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55a710(&mut r) { self.gen_bt.push(0x55903C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x558FD0, 0x55903C);
                pc = 0x55903C;
                continue;
            }
            0x55903C => {
                fl_a = self.m.r32(esi.wrapping_add(0x44)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55906F; continue; }
                pc = 0x559042;
                continue;
            }
            0x559042 => {
                fl_a = self.m.r32(esi.wrapping_add(0x70)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55906F; continue; }
                pc = 0x559048;
                continue;
            }
            0x559048 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55904F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_559080(&mut r) { self.gen_bt.push(0x55904F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x558FD0, 0x55904F);
                ecx = ebx;
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x559058);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_559380(&mut r) { self.gen_bt.push(0x559058); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x558FD0, 0x559058);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x559060);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5597a0(&mut r) { self.gen_bt.push(0x559060); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x558FD0, 0x559060);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x559068);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55a680(&mut r) { self.gen_bt.push(0x559068); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x558FD0, 0x559068);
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
            0x55906F => {
                ecx = ebx;
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x559078);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_559380(&mut r) { self.gen_bt.push(0x559078); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x558FD0, 0x559078);
                pc = 0x559078;
                continue;
            }
            0x559078 => {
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
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x559080 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_559080(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x559080, 0);
        let mut pc = 0x559080u32;
        loop {
            match pc {
            0x559080 => {
                fl_a = esp; fl_b = 0x414;
                esp = esp.wrapping_sub(0x414);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x41C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x424));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(esi);
                ecx = self.m.r32(eax.wrapping_add(4));
                fl_a = self.m.r32(ecx); fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x559211; continue; }
                pc = 0x5590A9;
                continue;
            }
            0x5590A9 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x80)); fl_b = 0;
                if fl_a == fl_b { pc = 0x559211; continue; }
                pc = 0x5590B6;
                continue;
            }
            0x5590B6 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x4C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x559211; continue; }
                pc = 0x5590C0;
                continue;
            }
            0x5590C0 => {
                ecx = self.m.r32(ebx.wrapping_add(0x38));
                edx = self.m.r32(ebx.wrapping_add(0x48));
                eax = ecx;
                edx = edx.wrapping_mul(0x9C);
                eax = eax.wrapping_mul(0x51C);
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                let addo = esi;
                edx = edx.wrapping_add(esi);
                fl_a = edx; fl_b = addo;
                fl_a = self.m.r32(edx.wrapping_add(0x4128)); fl_b = 0;
                if fl_a != fl_b { pc = 0x559211; continue; }
                pc = 0x5590E5;
                continue;
            }
            0x5590E5 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x74)); fl_b = 0;
                if fl_a != fl_b { pc = 0x559211; continue; }
                pc = 0x5590EF;
                continue;
            }
            0x5590EF => {
                eax = self.m.r32(eax.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x462C));
                eax = eax.wrapping_mul(0x238);
                fl_a = self.m.r32(eax.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x66DC)); fl_b = 0;
                eax = eax.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x4628);
                if fl_a == fl_b { pc = 0x55912A; continue; }
                pc = 0x55910D;
                continue;
            }
            0x55910D => {
                fl_a = self.m.r32(esi.wrapping_add(0x7234)); fl_b = 0;
                if fl_a == fl_b { pc = 0x559297; continue; }
                pc = 0x55911A;
                continue;
            }
            0x55911A => {
                fl_a = self.m.r32(esi.wrapping_add(0x7250)); fl_b = 0x1E4;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x559297; continue; }
                pc = 0x55912A;
                continue;
            }
            0x55912A => {
                fl_a = self.m.r32(eax.wrapping_add(0x1F98)); fl_b = 0;
                if fl_a == fl_b { pc = 0x559297; continue; }
                pc = 0x559137;
                continue;
            }
            0x559137 => {
                eax = self.m.r32(edx.wrapping_add(0x4090));
                fl_a = eax; fl_b = 0x64;
                if fl_a != fl_b { pc = 0x5591C8; continue; }
                pc = 0x559146;
                continue;
            }
            0x559146 => {
                eax = esp.wrapping_add(0x10);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x53F2E0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esp.wrapping_add(0x1C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x559159);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f790(&mut r) { self.gen_bt.push(0x559159); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x559080, 0x559159);
                ecx = self.m.r32(ebx.wrapping_add(0x38));
                esi = self.m.r32(esp.wrapping_add(0x14));
                edi = self.m.r32(esp.wrapping_add(0x10));
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                fl_c = (((esi as i32) >> (16 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (0x10 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                fl_c = (((edi as i32) >> (16 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (0x10 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                { let v = 0x11; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0xC;
                eax = ebp;
                self.m.w32(esp.wrapping_add(0x24), (esi));
                self.m.w32(esp.wrapping_add(0x28), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x559189);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x559189); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x559080, 0x559189);
                eax = self.m.r32(ebx.wrapping_add(0x38));
                ecx = self.m.r32(ebx.wrapping_add(0x48));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                eax = 1;
                edx = esp.wrapping_add(0x18);
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x28), (eax));
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                ecx = eax.wrapping_add(0x13);
                { let v = 0x32; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                self.m.w16(esp.wrapping_add(0x28), ((esi & 0xFFFF)) as u16);
                self.m.w16(esp.wrapping_add(0x2A), ((edi & 0xFFFF)) as u16);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5591BF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x5591BF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x559080, 0x5591BF);
                eax = self.m.r32(ebx.wrapping_add(0x38));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                pc = 0x5591FE;
                continue;
            }
            0x5591C8 => {
                let addo = 0xFFFFFF9B;
                eax = eax.wrapping_add(0xFFFFFF9B);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x26;
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                if fl_a > fl_b { pc = 0x559211; continue; }
                pc = 0x5591D4;
                continue;
            }
            0x5591D4 => {
                edx = (self.m.r8(eax.wrapping_add(0x5592B0)) as u32);
                pc = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x5592A4));
                continue;
            }
            0x5591E2 => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x7E40)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x5591F4; continue; }
                pc = 0x5591EB;
                continue;
            }
            0x5591EB => {
                eax = esp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x24; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x559205;
                continue;
            }
            0x5591F4 => {
                { let v = 0x39; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5591FE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_558e30(&mut r) { self.gen_bt.push(0x5591FE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x559080, 0x5591FE);
                pc = 0x5591FE;
                continue;
            }
            0x5591FE => {
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x26; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x559205;
                continue;
            }
            0x559205 => {
                ecx = 4;
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x559211);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x559211); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x559080, 0x559211);
                pc = 0x559211;
                continue;
            }
            0x559211 => {
                eax = self.m.r32(ebx.wrapping_add(0x428));
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                if fl_a == 0 { pc = 0x559297; continue; }
                pc = 0x55921F;
                continue;
            }
            0x55921F => {
                esi = self.m.r32(ebx.wrapping_add(0x38));
                edi = self.m.r32(ebx.wrapping_add(0x48));
                ecx = 0x14;
                eax = ebp;
                self.m.w32(esp.wrapping_add(0x24), (1));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x559239);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9330(&mut r) { self.gen_bt.push(0x559239); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x559080, 0x559239);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x559257; continue; }
                pc = 0x55923D;
                continue;
            }
            0x55923D => {
                edx = self.m.r32(esp.wrapping_add(0x10));
                ecx = self.m.r32(esp.wrapping_add(0x24));
                self.m.w32(eax, (0x33));
                self.m.w32(eax.wrapping_add(4), (esi));
                self.m.w32(eax.wrapping_add(8), (edi));
                self.m.w32(eax.wrapping_add(0xC), (edx));
                self.m.w32(eax.wrapping_add(0x10), (ecx));
                pc = 0x559257;
                continue;
            }
            0x559257 => {
                edx = self.m.r32(ebx.wrapping_add(0x430));
                esi = self.m.r32(ebx.wrapping_add(0x38));
                edi = self.m.r32(ebx.wrapping_add(0x42C));
                ecx = 0x10;
                eax = ebp;
                self.m.w32(esp.wrapping_add(0x20), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x559276);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9330(&mut r) { self.gen_bt.push(0x559276); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x559080, 0x559276);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55928D; continue; }
                pc = 0x55927A;
                continue;
            }
            0x55927A => {
                ecx = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(eax, (0x11));
                self.m.w32(eax.wrapping_add(4), (esi));
                self.m.w32(eax.wrapping_add(8), (edi));
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                pc = 0x55928D;
                continue;
            }
            0x55928D => {
                self.m.w32(ebx.wrapping_add(0x428), (0));
                pc = 0x559297;
                continue;
            }
            0x559297 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x414;
                esp = esp.wrapping_add(0x414);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5592e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5592e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5592E0, 0);
        let mut pc = 0x5592E0u32;
        loop {
            match pc {
            0x5592E0 => {
                eax = self.m.r32(esi.wrapping_add(0x38));
                ecx = self.m.r32(esi.wrapping_add(0x48));
                eax = eax.wrapping_mul(0x51C);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x9C);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                fl_a = self.m.r32(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x4128)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55937A; continue; }
                pc = 0x559304;
                continue;
            }
            0x559304 => {
                fl_a = self.m.r32(esi.wrapping_add(0x80)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55937A; continue; }
                pc = 0x55930D;
                continue;
            }
            0x55930D => {
                fl_a = self.m.r32(esi.wrapping_add(0x60)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55937A; continue; }
                pc = 0x559313;
                continue;
            }
            0x559313 => {
                fl_a = self.m.r32(esi.wrapping_add(0x3D0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55937A; continue; }
                pc = 0x55931C;
                continue;
            }
            0x55931C => {
                fl_a = self.m.r32(esi.wrapping_add(0x3B8)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55932E; continue; }
                pc = 0x559325;
                continue;
            }
            0x559325 => {
                fl_a = self.m.r32(esi.wrapping_add(0x3BC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55937A; continue; }
                pc = 0x55932E;
                continue;
            }
            0x55932E => {
                eax = edx;
                ecx = self.m.r32(eax.wrapping_add(0x10));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(4));
                eax = esp;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x10);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x559348);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x559348); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5592E0, 0x559348);
                fl_a = (((self.m.r8(esp) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x55937A; continue; }
                pc = 0x55934E;
                continue;
            }
            0x55934E => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x10));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(8));
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55935D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55935D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5592E0, 0x55935D);
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(0x10));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55936A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55936A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5592E0, 0x55936A);
                ecx = self.m.r32(esi.wrapping_add(0x60));
                edx = self.m.r32(esp.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55937A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_558e30(&mut r) { self.gen_bt.push(0x55937A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5592E0, 0x55937A);
                pc = 0x55937A;
                continue;
            }
            0x55937A => {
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

    /// WA 0x559380 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_559380(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x559380, 0);
        let mut pc = 0x559380u32;
        loop {
            match pc {
            0x559380 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x55938B; continue; }
                pc = 0x559385;
                continue;
            }
            0x559385 => {
                self.m.w32(eax.wrapping_add(0x43C), (ecx));
                pc = 0x55938B;
                continue;
            }
            0x55938B => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5593A3; continue; }
                pc = 0x55938F;
                continue;
            }
            0x55938F => {
                ecx = eax.wrapping_add(0x30);
                eax = self.m.r32(eax.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x548));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5593A1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_569870(&mut r) { self.gen_bt.push(0x5593A1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x559380, 0x5593A1);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5593A3 => {
                eax = self.m.r32(eax.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x548));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5593B4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_569870(&mut r) { self.gen_bt.push(0x5593B4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x559380, 0x5593B4);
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

    /// WA 0x5593c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5593c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5593C0, 0);
        let mut pc = 0x5593C0u32;
        loop {
            match pc {
            0x5593C0 => {
                fl_a = esp; fl_b = 0x3C4;
                esp = esp.wrapping_sub(0x3C4);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(eax.wrapping_add(0x14));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x3D4));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(eax.wrapping_add(0x18));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x3D8));
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x77C0));
                eax = self.m.r32(eax.wrapping_add(0x77C4));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x1C), (esi));
                self.m.w32(esp.wrapping_add(0x28), (edx));
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                self.m.w32(esp.wrapping_add(0x24), (edx));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55974F; continue; }
                pc = 0x55940B;
                continue;
            }
            0x55940B => {
                fl_a = eax; fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55974F; continue; }
                pc = 0x559413;
                continue;
            }
            0x559413 => {
                ecx = self.m.r32(ebp);
                edi = self.m.r32(edi.wrapping_add(0x2C));
                eax = ebx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x30), (eax));
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = esi;
                esi = self.m.r32(edi.wrapping_add(0x24));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(esp.wrapping_add(0x3E0));
                edx = (((self.m.r16(edx.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                self.m.w32(esp.wrapping_add(0x38), (eax));
                eax = self.m.r32(esi.wrapping_add(0xD778));
                fl_a = eax; fl_b = 0x2A;
                self.m.w32(esp.wrapping_add(0x20), (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x559464; continue; }
                pc = 0x559453;
                continue;
            }
            0x559453 => {
                fl_a = self.m.r32(edi.wrapping_add(0x777C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x559464; continue; }
                pc = 0x55945C;
                continue;
            }
            0x55945C => {
                self.m.w32(esp.wrapping_add(0x24), (0x10));
                pc = 0x559464;
                continue;
            }
            0x559464 => {
                eax = (eax & !0xFF) | (((self.m.r8(esi.wrapping_add(0xD98C)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esp.wrapping_add(0x13), ((eax & 0xFF)) as u8);
                if fl_a == 0 { pc = 0x559499; continue; }
                pc = 0x559472;
                continue;
            }
            0x559472 => {
                fl_a = self.m.r32(edi.wrapping_add(0x777C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x559499; continue; }
                pc = 0x55947B;
                continue;
            }
            0x55947B => {
                fl_a = (((self.m.r8(esi.wrapping_add(0xD94B)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                eax = 8;
                self.m.w32(esp.wrapping_add(0x24), (eax));
                if fl_a == fl_b { pc = 0x559499; continue; }
                pc = 0x55948D;
                continue;
            }
            0x55948D => {
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = eax;
                { let v = (self.m.r32(esp.wrapping_add(0x18)).wrapping_sub(eax)); self.m.w32(esp.wrapping_add(0x18), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = eax;
                { let v = (self.m.r32(esp.wrapping_add(0x14)).wrapping_sub(eax)); self.m.w32(esp.wrapping_add(0x14), v); }
                self.m.w32(esp.wrapping_add(0x28), (eax));
                pc = 0x559499;
                continue;
            }
            0x559499 => {
                fl_a = self.m.r32(esp.wrapping_add(0x20)); fl_b = 0xFC;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5594B3; continue; }
                pc = 0x5594A3;
                continue;
            }
            0x5594A3 => {
                edi = self.m.r32(edi.wrapping_add(0x5E0));
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5594B3; continue; }
                pc = 0x5594AF;
                continue;
            }
            0x5594AF => {
                self.m.w32(esp.wrapping_add(0x14), (edi));
                pc = 0x5594B3;
                continue;
            }
            0x5594B3 => {
                eax = self.m.r32(esp.wrapping_add(0x28));
                fl_a = ecx; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5594C6; continue; }
                pc = 0x5594BB;
                continue;
            }
            0x5594BB => {
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(ebp);
                eax = eax.wrapping_add(self.m.r32(ebp));
                fl_a = eax; fl_b = addo;
                self.m.w32(ebp, (eax));
                pc = 0x5594C6;
                continue;
            }
            0x5594C6 => {
                eax = self.m.r32(esp.wrapping_add(0x24));
                fl_a = edx; fl_b = eax;
                esi = self.m.r32(esp.wrapping_add(0x3E0));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5594DC; continue; }
                pc = 0x5594D5;
                continue;
            }
            0x5594D5 => {
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                let addo = eax;
                { let v = (self.m.r32(esi).wrapping_add(eax)); self.m.w32(esi, v); }
                fl_a = self.m.r32(esi); fl_b = addo;
                pc = 0x5594DC;
                continue;
            }
            0x5594DC => {
                eax = ecx.wrapping_add(ebx.wrapping_mul(1));
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x18));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5594F3; continue; }
                pc = 0x5594E5;
                continue;
            }
            0x5594E5 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                let addo = eax;
                { let v = (self.m.r32(ebp).wrapping_add(eax)); self.m.w32(ebp, v); }
                fl_a = self.m.r32(ebp); fl_b = addo;
                pc = 0x5594F3;
                continue;
            }
            0x5594F3 => {
                edi = self.m.r32(esp.wrapping_add(0x1C));
                eax = self.m.r32(esp.wrapping_add(0x14));
                ecx = edx.wrapping_add(edi.wrapping_mul(1));
                fl_a = ecx; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55950B; continue; }
                pc = 0x559502;
                continue;
            }
            0x559502 => {
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                let addo = eax;
                { let v = (self.m.r32(esi).wrapping_add(eax)); self.m.w32(esi, v); }
                fl_a = self.m.r32(esi); fl_b = addo;
                pc = 0x55950B;
                continue;
            }
            0x55950B => {
                fl_a = (((self.m.r8(esp.wrapping_add(0x13)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x55978A; continue; }
                pc = 0x559516;
                continue;
            }
            0x559516 => {
                esi = self.m.r32(esp.wrapping_add(0x3D8));
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                fl_a = (((self.m.r16(eax.wrapping_add(0xD950)) as u32)) & 0xFFFF); fl_b = ((0) & 0xFFFF);
                if fl_a == fl_b { pc = 0x55978A; continue; }
                pc = 0x559531;
                continue;
            }
            0x559531 => {
                ecx = self.m.r32(esi.wrapping_add(0x38));
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                let addo = self.m.r32(esi.wrapping_add(0x48));
                ecx = ecx.wrapping_add(self.m.r32(esi.wrapping_add(0x48)));
                fl_a = ecx; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 2;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x559545);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x559545); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5593C0, 0x559545);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55978A; continue; }
                pc = 0x55954D;
                continue;
            }
            0x55954D => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(0xC));
                ecx = esp.wrapping_add(0x40);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x559565);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x559565); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5593C0, 0x559565);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55978A; continue; }
                pc = 0x55956D;
                continue;
            }
            0x55956D => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x1F;
                self.m.w32(esp.wrapping_add(0x3C), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x559588; continue; }
                pc = 0x559580;
                continue;
            }
            0x559580 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                pc = 0x55959E;
                continue;
            }
            0x559588 => {
                eax = ebx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                eax = edi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                pc = 0x55959E;
                continue;
            }
            0x55959E => {
                edx = self.m.r32(esp.wrapping_add(0x3E0));
                ebx = self.m.r32(esp.wrapping_add(0x40));
                ecx = (((self.m.r16(ebp.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                edi = self.m.r32(esp.wrapping_add(0x1C));
                self.m.w32(esp.wrapping_add(0x20), (eax));
                eax = self.m.r32(esp.wrapping_add(0x44));
                esi = self.m.r32(esp.wrapping_add(0x20));
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                eax = (((self.m.r16(edx.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                let addo = eax;
                esi = esi.wrapping_add(eax);
                fl_a = esi; fl_b = addo;
                fl_c = (((ebx as i32) >> (16 - 1)) as u32) & 1;
                ebx = (((ebx as i32) >> (0x10 & 31)) as u32);
                fl_a = ebx; fl_b = 0;
                eax = esi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = edi; fl_b = ebx;
                edi = edi.wrapping_sub(ebx);
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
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
                edx = self.m.r32(esp.wrapping_add(0x3C));
                edx = (self.m.r16(edx.wrapping_add(0xD950)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = edx;
                self.m.w32(esp.wrapping_add(0x34), (ebx));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5596A8; continue; }
                pc = 0x5595FC;
                continue;
            }
            0x5595FC => {
                pc = 0x559604;
                continue;
            }
            0x559600 => {
                ebx = self.m.r32(esp.wrapping_add(0x34));
                pc = 0x559604;
                continue;
            }
            0x559604 => {
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x559611; continue; }
                pc = 0x559608;
                continue;
            }
            0x559608 => {
                let addo = 0x10000;
                { let v = (self.m.r32(ebp).wrapping_add(0x10000)); self.m.w32(ebp, v); }
                fl_a = self.m.r32(ebp); fl_b = addo;
                pc = 0x55961A;
                continue;
            }
            0x559611 => {
                if (fl_a as i32) <= 0 { pc = 0x55961A; continue; }
                pc = 0x559613;
                continue;
            }
            0x559613 => {
                let addo = 0xFFFF0000;
                { let v = (self.m.r32(ebp).wrapping_add(0xFFFF0000)); self.m.w32(ebp, v); }
                fl_a = self.m.r32(ebp); fl_b = addo;
                pc = 0x55961A;
                continue;
            }
            0x55961A => {
                eax = (((self.m.r16(ebp.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                edi = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = edi; fl_b = ebx;
                edi = edi.wrapping_sub(ebx);
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                eax = edi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebx = eax;
                ebx = ebx ^ edx;
                fl_a = ebx; fl_b = 0;
                fl_a = ebx; fl_b = edx;
                ebx = ebx.wrapping_sub(edx);
                edx = self.m.r32(esp.wrapping_add(0x3D8));
                eax = self.m.r32(edx.wrapping_add(0x2C));
                edx = self.m.r32(eax.wrapping_add(0x24));
                eax = (self.m.r16(edx.wrapping_add(0xD950)) as u32);
                let addo = ebx;
                ecx = ecx.wrapping_add(ebx);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5596A8; continue; }
                pc = 0x559649;
                continue;
            }
            0x559649 => {
                fl_a = esi & esi; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x55965C; continue; }
                pc = 0x55964D;
                continue;
            }
            0x55964D => {
                eax = self.m.r32(esp.wrapping_add(0x3E0));
                let addo = 0x10000;
                { let v = (self.m.r32(eax).wrapping_add(0x10000)); self.m.w32(eax, v); }
                fl_a = self.m.r32(eax); fl_b = addo;
                pc = 0x55966B;
                continue;
            }
            0x55965C => {
                if (fl_a as i32) <= 0 { pc = 0x55966B; continue; }
                pc = 0x55965E;
                continue;
            }
            0x55965E => {
                eax = self.m.r32(esp.wrapping_add(0x3E0));
                let addo = 0xFFFF0000;
                { let v = (self.m.r32(eax).wrapping_add(0xFFFF0000)); self.m.w32(eax, v); }
                fl_a = self.m.r32(eax); fl_b = addo;
                pc = 0x55966B;
                continue;
            }
            0x55966B => {
                ecx = self.m.r32(esp.wrapping_add(0x3E0));
                edx = (((self.m.r16(ecx.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                esi = self.m.r32(esp.wrapping_add(0x20));
                fl_a = esi; fl_b = self.m.r32(esp.wrapping_add(0x2C));
                esi = esi.wrapping_sub(self.m.r32(esp.wrapping_add(0x2C)));
                let addo = edx;
                esi = esi.wrapping_add(edx);
                fl_a = esi; fl_b = addo;
                eax = esi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = eax;
                eax = self.m.r32(esp.wrapping_add(0x3D8));
                ecx = ecx ^ edx;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                edx = self.m.r32(eax.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                edx = (self.m.r16(eax.wrapping_add(0xD950)) as u32);
                eax = ecx.wrapping_add(ebx.wrapping_mul(1));
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x559600; continue; }
                pc = 0x5596A8;
                continue;
            }
            0x5596A8 => {
                edx = self.m.r32(esp.wrapping_add(0x30));
                eax = self.m.r32(esp.wrapping_add(0x28));
                ecx = self.m.r32(ebp);
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x5596CB; continue; }
                pc = 0x5596BE;
                continue;
            }
            0x5596BE => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                if (fl_a.wrapping_sub(fl_b) as i32) >= 0 { pc = 0x5596F0; continue; }
                pc = 0x5596CB;
                continue;
            }
            0x5596CB => {
                esi = self.m.r32(esp.wrapping_add(0x3E0));
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                self.m.w32(ebp, (ecx));
                ecx = self.m.r32(esi);
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x44));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5596EA; continue; }
                pc = 0x5596E4;
                continue;
            }
            0x5596E4 => {
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi, (eax));
                pc = 0x5596F7;
                continue;
            }
            0x5596EA => {
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                self.m.w32(esi, (ecx));
                pc = 0x5596F7;
                continue;
            }
            0x5596F0 => {
                esi = self.m.r32(esp.wrapping_add(0x3E0));
                pc = 0x5596F7;
                continue;
            }
            0x5596F7 => {
                edx = self.m.r32(esp.wrapping_add(0x38));
                eax = self.m.r32(esp.wrapping_add(0x24));
                ecx = self.m.r32(esi);
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x559719; continue; }
                pc = 0x55970C;
                continue;
            }
            0x55970C => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                if (fl_a.wrapping_sub(fl_b) as i32) >= 0 { pc = 0x55978A; continue; }
                pc = 0x559719;
                continue;
            }
            0x559719 => {
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                self.m.w32(esi, (ecx));
                ecx = self.m.r32(ebp);
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x40));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x55973D; continue; }
                pc = 0x55972B;
                continue;
            }
            0x55972B => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp, (eax));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x3C4;
                esp = esp.wrapping_add(0x3C4);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x55973D => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp, (ecx));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x3C4;
                esp = esp.wrapping_add(0x3C4);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x55974F => {
                esi = self.m.r32(ebp);
                fl_a = esi; fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x55975B; continue; }
                pc = 0x559756;
                continue;
            }
            0x559756 => {
                self.m.w32(ebp, (edx));
                pc = 0x559765;
                continue;
            }
            0x55975B => {
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                fl_a = esi; fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x559765; continue; }
                pc = 0x559762;
                continue;
            }
            0x559762 => {
                self.m.w32(ebp, (ecx));
                pc = 0x559765;
                continue;
            }
            0x559765 => {
                esi = self.m.r32(esp.wrapping_add(0x3E0));
                ecx = self.m.r32(esi);
                fl_a = ecx; fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x559781; continue; }
                pc = 0x559772;
                continue;
            }
            0x559772 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi, (edx));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x3C4;
                esp = esp.wrapping_add(0x3C4);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x559781 => {
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                fl_a = ecx; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55978A; continue; }
                pc = 0x559788;
                continue;
            }
            0x559788 => {
                self.m.w32(esi, (eax));
                pc = 0x55978A;
                continue;
            }
            0x55978A => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x3C4;
                esp = esp.wrapping_add(0x3C4);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5597a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5597a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5597A0, 0);
        let mut pc = 0x5597A0u32;
        loop {
            match pc {
            0x5597A0 => {
                fl_a = esp; fl_b = 0x7B8;
                esp = esp.wrapping_sub(0x7B8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x7C0));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                ecx = self.m.r32(edi.wrapping_add(0x48));
                eax = self.m.r32(edi.wrapping_add(0x38));
                ecx = ecx.wrapping_mul(0x9C);
                edx = self.m.r32(edi.wrapping_add(0x2C));
                eax = eax.wrapping_mul(0x51C);
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4128)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55A0AE; continue; }
                pc = 0x5597D8;
                continue;
            }
            0x5597D8 => {
                ecx = self.m.r32(edi.wrapping_add(0x3F8));
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x55A0AE; continue; }
                pc = 0x5597E6;
                continue;
            }
            0x5597E6 => {
                esi = (((self.m.r16(edx.wrapping_add(0x7716)) as u32) as u16 as i16 as i32) as u32);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x55A0AE; continue; }
                pc = 0x5597F7;
                continue;
            }
            0x5597F7 => {
                let addo = 0x76F6;
                edx = edx.wrapping_add(0x76F6);
                fl_a = edx; fl_b = addo;
                pc = 0x559800;
                continue;
            }
            0x559800 => {
                ebp = (((self.m.r16(edx) as u32) as u16 as i16 as i32) as u32);
                fl_a = ebp; fl_b = ecx;
                if fl_a == fl_b { pc = 0x55981E; continue; }
                pc = 0x559807;
                continue;
            }
            0x559807 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 2;
                edx = edx.wrapping_add(2);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = esi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x559800; continue; }
                pc = 0x559811;
                continue;
            }
            0x559811 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x7B8;
                esp = esp.wrapping_add(0x7B8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x55981E => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x55A0AE; continue; }
                pc = 0x559826;
                continue;
            }
            0x559826 => {
                fl_a = self.m.r32(edi.wrapping_add(0x3D0)); fl_b = eax;
                if fl_a != fl_b { pc = 0x559843; continue; }
                pc = 0x55982E;
                continue;
            }
            0x55982E => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x559836);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5592e0(&mut r) { self.gen_bt.push(0x559836); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5597A0, 0x559836);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x7B8;
                esp = esp.wrapping_add(0x7B8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x559843 => {
                fl_a = self.m.r32(edi.wrapping_add(0x3FC)); fl_b = 0;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55A0AE; continue; }
                pc = 0x559850;
                continue;
            }
            0x559850 => {
                fl_a = self.m.r32(edi.wrapping_add(0x3F4)); fl_b = 0;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55A0AE; continue; }
                pc = 0x55985D;
                continue;
            }
            0x55985D => {
                ecx = self.m.r32(edi.wrapping_add(0x38));
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                let addo = self.m.r32(edi.wrapping_add(0x48));
                ecx = ecx.wrapping_add(self.m.r32(edi.wrapping_add(0x48)));
                fl_a = ecx; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 2;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x559871);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x559871); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5597A0, 0x559871);
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(0xC));
                ecx = esp.wrapping_add(0x430);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55988C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55988C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5597A0, 0x55988C);
                fl_a = self.m.r32(esp.wrapping_add(0x448)); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5598A8; continue; }
                pc = 0x559896;
                continue;
            }
            0x559896 => {
                fl_a = self.m.r32(esp.wrapping_add(0x444)); fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (1));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5598B0; continue; }
                pc = 0x5598A8;
                continue;
            }
            0x5598A8 => {
                self.m.w32(esp.wrapping_add(0x14), (0));
                pc = 0x5598B0;
                continue;
            }
            0x5598B0 => {
                ebp = self.m.r32(edi.wrapping_add(0x2C));
                esi = self.m.r32(edi.wrapping_add(0x3FC));
                edx = ebp.wrapping_add(0x7718);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5598C4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_525fd0(&mut r) { self.gen_bt.push(0x5598C4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5597A0, 0x5598C4);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x559A80; continue; }
                pc = 0x5598CC;
                continue;
            }
            0x5598CC => {
                fl_a = self.m.r32(edi.wrapping_add(0x424)); fl_b = eax;
                if fl_a == fl_b { pc = 0x559961; continue; }
                pc = 0x5598D8;
                continue;
            }
            0x5598D8 => {
                ecx = self.m.r32(edi.wrapping_add(0x48));
                eax = self.m.r32(edi.wrapping_add(0x38));
                edx = ecx;
                edx = edx.wrapping_mul(0x9C);
                esi = eax;
                esi = esi.wrapping_mul(0x51C);
                let addo = ebp;
                edx = edx.wrapping_add(ebp);
                fl_a = edx; fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x4090)); fl_b = 0x64;
                if fl_a != fl_b { pc = 0x559961; continue; }
                pc = 0x5598FA;
                continue;
            }
            0x5598FA => {
                edx = 1;
                self.m.w32(esp.wrapping_add(0x34), (edx));
                self.m.w32(esp.wrapping_add(0x38), (edx));
                self.m.w32(esp.wrapping_add(0x28), (eax));
                eax = (eax & !0xFFFF) | (((self.m.r16(ebp.wrapping_add(0x7382)) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0x2C), (ecx));
                ecx = (ecx & !0xFFFF) | (((self.m.r16(ebp.wrapping_add(0x7386)) as u32)) & 0xFFFF);
                edx = esp.wrapping_add(0x28);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w16(esp.wrapping_add(0x34), ((eax & 0xFFFF)) as u16);
                self.m.w16(esp.wrapping_add(0x36), ((ecx & 0xFFFF)) as u16);
                { let v = 0x32; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x14;
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55993A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x55993A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5597A0, 0x55993A);
                eax = self.m.r32(edi.wrapping_add(0x38));
                ecx = esp.wrapping_add(0x28);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                { let v = 0x26; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 4;
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x559954);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x559954); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5597A0, 0x559954);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x7B8;
                esp = esp.wrapping_add(0x7B8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x559961 => {
                fl_a = self.m.r32(edi.wrapping_add(0x3BC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5599C0; continue; }
                pc = 0x55996A;
                continue;
            }
            0x55996A => {
                ebp = self.m.r32(ebp);
                edx = self.m.r32(ebp);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 0x1F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x559979);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x559979); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5597A0, 0x559979);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x559991; continue; }
                pc = 0x55997D;
                continue;
            }
            0x55997D => {
                edx = esp.wrapping_add(0x28);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x30), (0xFFFFFFFF));
                { let v = 0x13; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x559A6D;
                continue;
            }
            0x559991 => {
                fl_a = self.m.r32(edi.wrapping_add(0x3BC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5599C0; continue; }
                pc = 0x55999A;
                continue;
            }
            0x55999A => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(eax);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 0x20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5599A8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5599A8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5597A0, 0x5599A8);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5599C0; continue; }
                pc = 0x5599AC;
                continue;
            }
            0x5599AC => {
                edx = esp.wrapping_add(0x28);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x30), (1));
                { let v = 0x13; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x559A6D;
                continue;
            }
            0x5599C0 => {
                eax = self.m.r32(edi.wrapping_add(0x60));
                fl_a = eax; fl_b = 0x22;
                if fl_a == fl_b { pc = 0x5599D1; continue; }
                pc = 0x5599C8;
                continue;
            }
            0x5599C8 => {
                fl_a = eax; fl_b = 0x24;
                if fl_a != fl_b { pc = 0x559A80; continue; }
                pc = 0x5599D1;
                continue;
            }
            0x5599D1 => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(eax);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(8));
                { let v = 0x21; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5599DF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5599DF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5597A0, 0x5599DF);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x559A2B; continue; }
                pc = 0x5599E3;
                continue;
            }
            0x5599E3 => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(edi.wrapping_add(0x3F0)).wrapping_add(0xFFFFFFFF)); self.m.w32(edi.wrapping_add(0x3F0), v); }
                fl_a = self.m.r32(edi.wrapping_add(0x3F0)); fl_b = addo;
                eax = self.m.r32(edi.wrapping_add(0x3F0));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = ecx;
                ecx = (ecx & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x559A07; continue; }
                pc = 0x5599FD;
                continue;
            }
            0x5599FD => {
                self.m.w32(edi.wrapping_add(0x3F0), (0x12));
                pc = 0x559A07;
                continue;
            }
            0x559A07 => {
                eax = self.m.r32(edi.wrapping_add(0x3F0));
                edx = self.m.r32(edi.wrapping_add(0x38));
                ecx = esp.wrapping_add(0x28);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x30), (eax));
                { let v = 0x12; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 8;
                eax = ebx;
                self.m.w32(esp.wrapping_add(0x30), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x559A2B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x559A2B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5597A0, 0x559A2B);
                pc = 0x559A2B;
                continue;
            }
            0x559A2B => {
                edx = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(edx);
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(8));
                { let v = 0x22; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x559A39);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x559A39); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5597A0, 0x559A39);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x559A80; continue; }
                pc = 0x559A3D;
                continue;
            }
            0x559A3D => {
                let addo = 1;
                { let v = (self.m.r32(edi.wrapping_add(0x3F0)).wrapping_add(1)); self.m.w32(edi.wrapping_add(0x3F0), v); }
                fl_a = self.m.r32(edi.wrapping_add(0x3F0)); fl_b = addo;
                fl_a = self.m.r32(edi.wrapping_add(0x3F0)); fl_b = 0x13;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x559A5C; continue; }
                pc = 0x559A4D;
                continue;
            }
            0x559A4D => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = eax;
                eax = (eax & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                self.m.w32(edi.wrapping_add(0x3F0), (eax));
                pc = 0x559A5C;
                continue;
            }
            0x559A5C => {
                edx = self.m.r32(edi.wrapping_add(0x3F0));
                eax = esp.wrapping_add(0x28);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x30), (edx));
                { let v = 0x12; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x559A6D;
                continue;
            }
            0x559A6D => {
                ecx = self.m.r32(edi.wrapping_add(0x38));
                self.m.w32(esp.wrapping_add(0x30), (ecx));
                ecx = 8;
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x559A80);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x559A80); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5597A0, 0x559A80);
                pc = 0x559A80;
                continue;
            }
            0x559A80 => {
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(0x10));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(4));
                eax = esp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x24);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x559A9C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x559A9C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5597A0, 0x559A9C);
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x10));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x559AA9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x559AA9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5597A0, 0x559AA9);
                ebp = self.m.r32(edi.wrapping_add(0x2C));
                esi = self.m.r32(edi.wrapping_add(0x3F4));
                edx = ebp.wrapping_add(0x7650);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x559ABD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_525fd0(&mut r) { self.gen_bt.push(0x559ABD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5597A0, 0x559ABD);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x55A0AE; continue; }
                pc = 0x559AC5;
                continue;
            }
            0x559AC5 => {
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(8));
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x559AD1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x559AD1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5597A0, 0x559AD1);
                fl_a = (((self.m.r8(esp.wrapping_add(0x20)) as u32) & 4) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x559AF6; continue; }
                pc = 0x559AD8;
                continue;
            }
            0x559AD8 => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                eax = self.m.r32(esp.wrapping_add(0x18));
                edx = ecx.wrapping_mul(4);
                ecx = eax.wrapping_mul(4);
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                pc = 0x559AF6;
                continue;
            }
            0x559AF6 => {
                edx = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(edx);
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(4));
                { let v = 0x6F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x559B04);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x559B04); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5597A0, 0x559B04);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x559B26; continue; }
                pc = 0x559B08;
                continue;
            }
            0x559B08 => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                edx = self.m.r32(esp.wrapping_add(0x18));
                ecx = eax.wrapping_mul(4);
                eax = edx.wrapping_mul(4);
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                pc = 0x559B26;
                continue;
            }
            0x559B26 => {
                fl_a = (((self.m.r8(esp.wrapping_add(0x20)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x559EF9; continue; }
                pc = 0x559B31;
                continue;
            }
            0x559B31 => {
                ecx = self.m.r32(edi.wrapping_add(0x38));
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                let addo = self.m.r32(edi.wrapping_add(0x48));
                ecx = ecx.wrapping_add(self.m.r32(edi.wrapping_add(0x48)));
                fl_a = ecx; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 2;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x559B45);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x559B45); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5597A0, 0x559B45);
                esi = eax;
                eax = self.m.r32(esi.wrapping_add(0x44));
                self.m.w32(esp.wrapping_add(0x24), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x559B53);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_516930(&mut r) { self.gen_bt.push(0x559B53); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5597A0, 0x559B53);
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = self.m.r32(edi.wrapping_add(0x60));
                fl_a = eax; fl_b = 0x22;
                eax = eax.wrapping_sub(0x22);
                if fl_a == fl_b { pc = 0x559BB8; continue; }
                pc = 0x559B5F;
                continue;
            }
            0x559B5F => {
                fl_a = eax; fl_b = 2;
                eax = eax.wrapping_sub(2);
                if fl_a == fl_b { pc = 0x559BB8; continue; }
                pc = 0x559B64;
                continue;
            }
            0x559B64 => {
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                if fl_a != fl_b { pc = 0x559DEE; continue; }
                pc = 0x559B6D;
                continue;
            }
            0x559B6D => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax.wrapping_add(0x7384);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x7380;
                eax = eax.wrapping_add(0x7380);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x559B84);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51f510(&mut r) { self.gen_bt.push(0x559B84); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5597A0, 0x559B84);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x559DEE; continue; }
                pc = 0x559B8C;
                continue;
            }
            0x559B8C => {
                edx = self.m.r32(edi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                eax = self.m.r32(eax.wrapping_add(0xD778));
                fl_a = eax; fl_b = 2;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x559DEE; continue; }
                pc = 0x559BA1;
                continue;
            }
            0x559BA1 => {
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = ebp;
                if fl_a != fl_b { pc = 0x559D68; continue; }
                pc = 0x559BAD;
                continue;
            }
            0x559BAD => {
                fl_a = eax; fl_b = 0xFFFFFFFF;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x559DF0; continue; }
                pc = 0x559BB6;
                continue;
            }
            0x559BB6 => {
                pc = 0x559BFB;
                continue;
            }
            0x559BB8 => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0xFFFFFFFF;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x559DEE; continue; }
                pc = 0x559BCB;
                continue;
            }
            0x559BCB => {
                edx = (((self.m.r16(eax.wrapping_add(0x7386)) as u32) as u16 as i16 as i32) as u32);
                eax = (((self.m.r16(eax.wrapping_add(0x7382)) as u32) as u16 as i16 as i32) as u32);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi.wrapping_add(0x3F0));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x559BE7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51f350(&mut r) { self.gen_bt.push(0x559BE7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5597A0, 0x559BE7);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x559DEE; continue; }
                pc = 0x559BEF;
                continue;
            }
            0x559BEF => {
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = ebp;
                if fl_a != fl_b { pc = 0x559D68; continue; }
                pc = 0x559BFB;
                continue;
            }
            0x559BFB => {
                eax = self.m.r32(esp.wrapping_add(0x24));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x559C04);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_516950(&mut r) { self.gen_bt.push(0x559C04); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5597A0, 0x559C04);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x559D68; continue; }
                pc = 0x559C0C;
                continue;
            }
            0x559C0C => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x12A)) as u32)) & 0xFF); fl_b = (((eax & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x559D3F; continue; }
                pc = 0x559C18;
                continue;
            }
            0x559C18 => {
                edx = self.m.r32(edi.wrapping_add(0x38));
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = edx;
                ecx = ecx.wrapping_mul(0x51C);
                ecx = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x462C));
                let addo = 0x4628;
                eax = eax.wrapping_add(0x4628);
                fl_a = eax; fl_b = addo;
                ecx = ecx.wrapping_mul(0x238);
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(ecx.wrapping_add(0x206C)); fl_b = ebp;
                if fl_a == fl_b { pc = 0x559C5E; continue; }
                pc = 0x559C42;
                continue;
            }
            0x559C42 => {
                fl_a = self.m.r32(eax.wrapping_add(0x2C0C)); fl_b = ebp;
                if fl_a == fl_b { pc = 0x559D3F; continue; }
                pc = 0x559C4E;
                continue;
            }
            0x559C4E => {
                fl_a = self.m.r32(eax.wrapping_add(0x2C28)); fl_b = 0x1E4;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x559D3F; continue; }
                pc = 0x559C5E;
                continue;
            }
            0x559C5E => {
                fl_a = self.m.r32(ecx.wrapping_add(0x1F50)); fl_b = ebp;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x559D3F; continue; }
                pc = 0x559C6A;
                continue;
            }
            0x559C6A => {
                eax = esp.wrapping_add(0x28);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x2C), (edx));
                edx = self.m.r32(edi.wrapping_add(0x48));
                esi = 0x27;
                { let v = 0x33; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi.wrapping_sub(0x17);
                eax = ebx;
                self.m.w32(esp.wrapping_add(0x34), (edx));
                self.m.w32(esp.wrapping_add(0x38), (esi));
                self.m.w32(esp.wrapping_add(0x3C), (ebp));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x559C93);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x559C93); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5597A0, 0x559C93);
                ecx = self.m.r32(edi.wrapping_add(0x38));
                edx = esp.wrapping_add(0x28);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x2C), (ecx));
                { let v = 0x25; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi.wrapping_sub(0x23);
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x559CAB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x559CAB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5597A0, 0x559CAB);
                eax = esp.wrapping_add(0x28);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x26; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi.wrapping_sub(0x23);
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x559CBC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x559CBC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5597A0, 0x559CBC);
                ecx = self.m.r32(edi.wrapping_add(0x38));
                edx = self.m.r32(edi.wrapping_add(0x48));
                eax = esp.wrapping_add(0x28);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x2C), (ecx));
                { let v = 0x33; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi.wrapping_sub(0x17);
                eax = ebx;
                self.m.w32(esp.wrapping_add(0x34), (edx));
                self.m.w32(esp.wrapping_add(0x38), (esi));
                self.m.w32(esp.wrapping_add(0x3C), (ebp));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x559CE3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x559CE3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5597A0, 0x559CE3);
                ecx = self.m.r32(edi.wrapping_add(0x38));
                edx = esp.wrapping_add(0x28);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x2C), (ecx));
                { let v = 0x26; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi.wrapping_sub(0x23);
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x559CFB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x559CFB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5597A0, 0x559CFB);
                eax = esp.wrapping_add(0x28);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x24; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi.wrapping_sub(0x23);
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x559D0C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x559D0C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5597A0, 0x559D0C);
                ecx = self.m.r32(edi.wrapping_add(0x60));
                eax = self.m.r32(edi.wrapping_add(0x2C));
                self.m.w32(edi.wrapping_add(0x428), (ecx));
                edx = (((self.m.r16(eax.wrapping_add(0x7382)) as u32) as u16 as i16 as i32) as u32);
                self.m.w32(edi.wrapping_add(0x42C), (edx));
                eax = (((self.m.r16(eax.wrapping_add(0x7386)) as u32) as u16 as i16 as i32) as u32);
                self.m.w32(edi.wrapping_add(0x430), (eax));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x7B8;
                esp = esp.wrapping_add(0x7B8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x559D3F => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x7384));
                edx = self.m.r32(eax.wrapping_add(0x7380));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x78; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x559D5B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546db0(&mut r) { self.gen_bt.push(0x559D5B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5597A0, 0x559D5B);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x7B8;
                esp = esp.wrapping_add(0x7B8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x559D68 => {
                eax = self.m.r32(edi.wrapping_add(0x38));
                ecx = self.m.r32(edi.wrapping_add(0x48));
                edx = esp.wrapping_add(0x28);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                self.m.w32(esp.wrapping_add(0x30), (ecx));
                { let v = 0x33; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x10;
                eax = ebx;
                self.m.w32(esp.wrapping_add(0x38), (0x39));
                self.m.w32(esp.wrapping_add(0x3C), (ebp));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x559D95);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x559D95); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5597A0, 0x559D95);
                eax = self.m.r32(edi.wrapping_add(0x38));
                ecx = esp.wrapping_add(0x28);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                { let v = 0x26; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 4;
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x559DAF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x559DAF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5597A0, 0x559DAF);
                edx = self.m.r32(edi.wrapping_add(0x60));
                eax = esp.wrapping_add(0x28);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x33; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x10;
                eax = ebx;
                self.m.w32(esp.wrapping_add(0x38), (edx));
                self.m.w32(esp.wrapping_add(0x3C), (ebp));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x559DCD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x559DCD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5597A0, 0x559DCD);
                ecx = self.m.r32(edi.wrapping_add(0x38));
                edi = self.m.r32(edi.wrapping_add(0x2C));
                edx = (((self.m.r16(edi.wrapping_add(0x7382)) as u32) as u16 as i16 as i32) as u32);
                eax = (((self.m.r16(edi.wrapping_add(0x7386)) as u32) as u16 as i16 as i32) as u32);
                self.m.w32(esp.wrapping_add(0x28), (ecx));
                self.m.w32(esp.wrapping_add(0x2C), (edx));
                pc = 0x55A097;
                continue;
            }
            0x559DEE => {
                ebp = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x559DF0;
                continue;
            }
            0x559DF0 => {
                eax = self.m.r32(edi.wrapping_add(0x48));
                edx = self.m.r32(edi.wrapping_add(0x38));
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = (ecx & !0xFFFF) | (((self.m.r16(eax.wrapping_add(0x7382)) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0x28), (edx));
                edx = (edx & !0xFFFF) | (((self.m.r16(eax.wrapping_add(0x7386)) as u32)) & 0xFFFF);
                eax = self.m.r32(edi.wrapping_add(0x3EC));
                self.m.w16(esp.wrapping_add(0x30), ((ecx & 0xFFFF)) as u16);
                ecx = self.m.r32(edi.wrapping_add(0x3F0));
                self.m.w16(esp.wrapping_add(0x32), ((edx & 0xFFFF)) as u16);
                edx = esp.wrapping_add(0x28);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x38), (eax));
                self.m.w32(esp.wrapping_add(0x3C), (ecx));
                { let v = 0x32; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x14;
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x559E40);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x559E40); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5597A0, 0x559E40);
                eax = self.m.r32(edi.wrapping_add(0x60));
                fl_a = eax; fl_b = 0x22;
                eax = eax.wrapping_sub(0x22);
                if fl_a == fl_b { pc = 0x559E6E; continue; }
                pc = 0x559E48;
                continue;
            }
            0x559E48 => {
                fl_a = eax; fl_b = 2;
                eax = eax.wrapping_sub(2);
                if fl_a == fl_b { pc = 0x559E6E; continue; }
                pc = 0x559E4D;
                continue;
            }
            0x559E4D => {
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                if fl_a == fl_b { pc = 0x559E6E; continue; }
                pc = 0x559E52;
                continue;
            }
            0x559E52 => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x7384));
                edx = self.m.r32(eax.wrapping_add(0x7380));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x77; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x559E6E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546db0(&mut r) { self.gen_bt.push(0x559E6E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5597A0, 0x559E6E);
                pc = 0x559E6E;
                continue;
            }
            0x559E6E => {
                fl_a = self.m.r32(edi.wrapping_add(0x3C8)); fl_b = ebp;
                if fl_a == fl_b { pc = 0x55A0AE; continue; }
                pc = 0x559E7A;
                continue;
            }
            0x559E7A => {
                ecx = self.m.r32(esp.wrapping_add(0x24));
                fl_a = ecx; fl_b = 0x73;
                if fl_a != fl_b { pc = 0x559EBE; continue; }
                pc = 0x559E83;
                continue;
            }
            0x559E83 => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD964)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x559EC3; continue; }
                pc = 0x559E92;
                continue;
            }
            0x559E92 => {
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x181;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x559EC3; continue; }
                pc = 0x559E9E;
                continue;
            }
            0x559E9E => {
                ecx = esp.wrapping_add(0x28);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x24; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 4;
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x559EB1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x559EB1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5597A0, 0x559EB1);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x7B8;
                esp = esp.wrapping_add(0x7B8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x559EBE => {
                fl_a = ecx; fl_b = 0x67;
                if fl_a == fl_b { pc = 0x559ED2; continue; }
                pc = 0x559EC3;
                continue;
            }
            0x559EC3 => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = ebp;
                if fl_a != fl_b { pc = 0x559ED2; continue; }
                pc = 0x559EC9;
                continue;
            }
            0x559EC9 => {
                fl_a = ecx; fl_b = 0x64;
                if fl_a != fl_b { pc = 0x55A0AE; continue; }
                pc = 0x559ED2;
                continue;
            }
            0x559ED2 => {
                edx = self.m.r32(edi.wrapping_add(0x38));
                eax = esp.wrapping_add(0x28);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x26; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 4;
                eax = ebx;
                self.m.w32(esp.wrapping_add(0x30), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x559EEC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x559EEC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5597A0, 0x559EEC);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x7B8;
                esp = esp.wrapping_add(0x7B8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x559EF9 => {
                esi = self.m.r32(edi.wrapping_add(0x2C));
                edx = self.m.r32(esp.wrapping_add(0x1C));
                ecx = self.m.r32(esi.wrapping_add(0x7380));
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x559F0E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5758b0(&mut r) { self.gen_bt.push(0x559F0E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5597A0, 0x559F0E);
                self.m.w32(esi.wrapping_add(0x7380), (eax));
                esi = self.m.r32(edi.wrapping_add(0x2C));
                edx = self.m.r32(esp.wrapping_add(0x18));
                ecx = self.m.r32(esi.wrapping_add(0x7384));
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x559F29);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5758b0(&mut r) { self.gen_bt.push(0x559F29); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5597A0, 0x559F29);
                self.m.w32(esi.wrapping_add(0x7384), (eax));
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x1F;
                ecx = self.m.r32(eax.wrapping_add(0x779C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x559F83; continue; }
                pc = 0x559F44;
                continue;
            }
            0x559F44 => {
                let addo = 0xFFFC0000;
                ecx = ecx.wrapping_add(0xFFFC0000);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(eax.wrapping_add(0x7380)); fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x559F58; continue; }
                pc = 0x559F52;
                continue;
            }
            0x559F52 => {
                self.m.w32(eax.wrapping_add(0x7380), (ecx));
                pc = 0x559F58;
                continue;
            }
            0x559F58 => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x77A0));
                let addo = 0x3FFFF;
                ecx = ecx.wrapping_add(0x3FFFF);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(eax.wrapping_add(0x7380)); fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x559F75; continue; }
                pc = 0x559F6F;
                continue;
            }
            0x559F6F => {
                self.m.w32(eax.wrapping_add(0x7380), (ecx));
                pc = 0x559F75;
                continue;
            }
            0x559F75 => {
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x5E0));
                fl_a = eax; fl_b = 2;
                eax = eax.wrapping_sub(2);
                pc = 0x559FBA;
                continue;
            }
            0x559F83 => {
                fl_a = self.m.r32(eax.wrapping_add(0x7380)); fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x559F91; continue; }
                pc = 0x559F8B;
                continue;
            }
            0x559F8B => {
                self.m.w32(eax.wrapping_add(0x7380), (ecx));
                pc = 0x559F91;
                continue;
            }
            0x559F91 => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x77A0));
                let addo = 0xFFF80000;
                ecx = ecx.wrapping_add(0xFFF80000);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(eax.wrapping_add(0x7380)); fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x559FAE; continue; }
                pc = 0x559FA8;
                continue;
            }
            0x559FA8 => {
                self.m.w32(eax.wrapping_add(0x7380), (ecx));
                pc = 0x559FAE;
                continue;
            }
            0x559FAE => {
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x5E0));
                fl_a = eax; fl_b = 0x18;
                eax = eax.wrapping_sub(0x18);
                pc = 0x559FBA;
                continue;
            }
            0x559FBA => {
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0x7384)); fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x559FCB; continue; }
                pc = 0x559FC5;
                continue;
            }
            0x559FC5 => {
                self.m.w32(ecx.wrapping_add(0x7384), (eax));
                pc = 0x559FCB;
                continue;
            }
            0x559FCB => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x777C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x559FEC; continue; }
                pc = 0x559FD7;
                continue;
            }
            0x559FD7 => {
                fl_a = self.m.r32(eax.wrapping_add(0x7384)); fl_b = 0;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x559FFF; continue; }
                pc = 0x559FE0;
                continue;
            }
            0x559FE0 => {
                self.m.w32(eax.wrapping_add(0x7384), (0));
                pc = 0x559FFF;
                continue;
            }
            0x559FEC => {
                ecx = 0xFF000000;
                fl_a = self.m.r32(eax.wrapping_add(0x7384)); fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x559FFF; continue; }
                pc = 0x559FF9;
                continue;
            }
            0x559FF9 => {
                self.m.w32(eax.wrapping_add(0x7384), (ecx));
                pc = 0x559FFF;
                continue;
            }
            0x559FFF => {
                eax = self.m.r32(edi.wrapping_add(0x60));
                fl_a = eax; fl_b = 0x22;
                if fl_a == fl_b { pc = 0x55A00C; continue; }
                pc = 0x55A007;
                continue;
            }
            0x55A007 => {
                fl_a = eax; fl_b = 0x24;
                if fl_a != fl_b { pc = 0x55A030; continue; }
                pc = 0x55A00C;
                continue;
            }
            0x55A00C => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                edx = self.m.r32(edi.wrapping_add(0x3F0));
                ecx = eax.wrapping_add(0x7384);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax.wrapping_add(0x7380);
                eax = self.m.r32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x384));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55A030);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5593c0(&mut r) { self.gen_bt.push(0x55A030); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5597A0, 0x55A030);
                pc = 0x55A030;
                continue;
            }
            0x55A030 => {
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55A05D; continue; }
                pc = 0x55A037;
                continue;
            }
            0x55A037 => {
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55A05D; continue; }
                pc = 0x55A03E;
                continue;
            }
            0x55A03E => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                edx = self.m.r32(eax.wrapping_add(0x7380));
                fl_a = edx; fl_b = self.m.r32(eax.wrapping_add(0x7388));
                if fl_a != fl_b { pc = 0x55A05D; continue; }
                pc = 0x55A04F;
                continue;
            }
            0x55A04F => {
                ecx = self.m.r32(eax.wrapping_add(0x7384));
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0x738C));
                if fl_a == fl_b { pc = 0x55A0AE; continue; }
                pc = 0x55A05D;
                continue;
            }
            0x55A05D => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x7380));
                edx = self.m.r32(edi.wrapping_add(0x38));
                self.m.w32(eax.wrapping_add(0x7388), (ecx));
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x7384));
                self.m.w32(esp.wrapping_add(0x28), (edx));
                edx = (((self.m.r16(eax.wrapping_add(0x738A)) as u32) as u16 as i16 as i32) as u32);
                self.m.w32(eax.wrapping_add(0x738C), (ecx));
                self.m.w32(esp.wrapping_add(0x2C), (edx));
                edx = self.m.r32(edi.wrapping_add(0x2C));
                eax = (((self.m.r16(edx.wrapping_add(0x738E)) as u32) as u16 as i16 as i32) as u32);
                pc = 0x55A097;
                continue;
            }
            0x55A097 => {
                ecx = esp.wrapping_add(0x28);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x34), (eax));
                ecx = 0xC;
                { let v = 0x11; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55A0AE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x55A0AE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5597A0, 0x55A0AE);
                pc = 0x55A0AE;
                continue;
            }
            0x55A0AE => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x7B8;
                esp = esp.wrapping_add(0x7B8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x55a0c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55a0c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55A0C0, 0);
        let mut pc = 0x55A0C0u32;
        loop {
            match pc {
            0x55A0C0 => {
                fl_a = esp; fl_b = 0x3A4;
                esp = esp.wrapping_sub(0x3A4);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x3AC));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = (((self.m.r8(ecx.wrapping_add(0xD9DC)) as u32) as u8 as i8 as i32) as u32);
                fl_a = edx; fl_b = self.m.r32(ebx.wrapping_add(0x40));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x55A4D3; continue; }
                pc = 0x55A0E7;
                continue;
            }
            0x55A0E7 => {
                fl_a = self.m.r32(eax.wrapping_add(0x98AC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55A4D3; continue; }
                pc = 0x55A0F4;
                continue;
            }
            0x55A0F4 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x3C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55A4D3; continue; }
                pc = 0x55A0FE;
                continue;
            }
            0x55A0FE => {
                fl_a = self.m.r32(ebx.wrapping_add(0x44)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55A4D3; continue; }
                pc = 0x55A108;
                continue;
            }
            0x55A108 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x70)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55A4D3; continue; }
                pc = 0x55A112;
                continue;
            }
            0x55A112 => {
                edi = self.m.r32(ebx.wrapping_add(0x38));
                ebp = self.m.r32(ebx.wrapping_add(0x48));
                ecx = edi;
                ecx = ecx.wrapping_mul(0x51C);
                edx = ebp;
                edx = edx.wrapping_mul(0x9C);
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4128)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55A4D3; continue; }
                pc = 0x55A138;
                continue;
            }
            0x55A138 => {
                esi = self.m.r32(ebx.wrapping_add(0x3F8));
                fl_a = esi & esi; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x55A4D3; continue; }
                pc = 0x55A146;
                continue;
            }
            0x55A146 => {
                edx = eax.wrapping_add(0x76B4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55A151);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_525fd0(&mut r) { self.gen_bt.push(0x55A151); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A0C0, 0x55A151);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x55A4D3; continue; }
                pc = 0x55A159;
                continue;
            }
            0x55A159 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x3D0)); fl_b = eax;
                if fl_a == fl_b { pc = 0x55A4D3; continue; }
                pc = 0x55A165;
                continue;
            }
            0x55A165 => {
                esi = self.m.r32(ebx.wrapping_add(0x3F4));
                fl_a = esi & esi; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x55A4D3; continue; }
                pc = 0x55A173;
                continue;
            }
            0x55A173 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                edx = eax.wrapping_add(0x7650);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55A181);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_525fd0(&mut r) { self.gen_bt.push(0x55A181); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A0C0, 0x55A181);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x55A4D3; continue; }
                pc = 0x55A189;
                continue;
            }
            0x55A189 => {
                ecx = edi;
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                let addo = ebp;
                ecx = ecx.wrapping_add(ebp);
                fl_a = ecx; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = eax.wrapping_add(2);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55A199);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x55A199); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A0C0, 0x55A199);
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(0xC));
                ecx = esp.wrapping_add(0x1C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55A1B1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55A1B1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A0C0, 0x55A1B1);
                fl_a = self.m.r32(esp.wrapping_add(0x34)); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55A1C6; continue; }
                pc = 0x55A1B8;
                continue;
            }
            0x55A1B8 => {
                fl_a = self.m.r32(esp.wrapping_add(0x30)); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55A1C6; continue; }
                pc = 0x55A1BF;
                continue;
            }
            0x55A1BF => {
                ebp = 1;
                pc = 0x55A1C8;
                continue;
            }
            0x55A1C6 => {
                ebp = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x55A1C8;
                continue;
            }
            0x55A1C8 => {
                edi = self.m.r32(ebx.wrapping_add(0x2C));
                esi = self.m.r32(ebx.wrapping_add(0x3FC));
                edx = edi.wrapping_add(0x7718);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55A1DC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_525fd0(&mut r) { self.gen_bt.push(0x55A1DC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A0C0, 0x55A1DC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x55A2C2; continue; }
                pc = 0x55A1E4;
                continue;
            }
            0x55A1E4 => {
                fl_a = self.m.r32(esp.wrapping_add(0x3BC)); fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55A2C2; continue; }
                pc = 0x55A1F1;
                continue;
            }
            0x55A1F1 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x3BC)); fl_b = eax;
                if fl_a == fl_b { pc = 0x55A252; continue; }
                pc = 0x55A1F9;
                continue;
            }
            0x55A1F9 => {
                ecx = self.m.r32(edi);
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 0x1F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55A204);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55A204); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A0C0, 0x55A204);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55A221; continue; }
                pc = 0x55A208;
                continue;
            }
            0x55A208 => {
                self.m.w32(ebx.wrapping_add(0x3EC), (0xFFFFFFFF));
                self.m.w32(ebx.wrapping_add(0x3D8), (0xFFFFE000));
                pc = 0x55A2C2;
                continue;
            }
            0x55A221 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x3BC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55A252; continue; }
                pc = 0x55A22A;
                continue;
            }
            0x55A22A => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 0x20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55A238);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55A238); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A0C0, 0x55A238);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55A252; continue; }
                pc = 0x55A23C;
                continue;
            }
            0x55A23C => {
                self.m.w32(ebx.wrapping_add(0x3EC), (1));
                self.m.w32(ebx.wrapping_add(0x3D8), (0x2000));
                pc = 0x55A2C2;
                continue;
            }
            0x55A252 => {
                eax = self.m.r32(ebx.wrapping_add(0x60));
                fl_a = eax; fl_b = 0x22;
                if fl_a == fl_b { pc = 0x55A25F; continue; }
                pc = 0x55A25A;
                continue;
            }
            0x55A25A => {
                fl_a = eax; fl_b = 0x24;
                if fl_a != fl_b { pc = 0x55A2C2; continue; }
                pc = 0x55A25F;
                continue;
            }
            0x55A25F => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(ecx);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(8));
                { let v = 0x21; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55A26D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55A26D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A0C0, 0x55A26D);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55A293; continue; }
                pc = 0x55A271;
                continue;
            }
            0x55A271 => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(ebx.wrapping_add(0x3F0)).wrapping_add(0xFFFFFFFF)); self.m.w32(ebx.wrapping_add(0x3F0), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x3F0)); fl_b = addo;
                eax = self.m.r32(ebx.wrapping_add(0x3F0));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebp & ebp; fl_b = 0;
                ecx = (ecx & !0xFF) | (((fl_a == 0) as u32) & 0xFF);
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x55A293; continue; }
                pc = 0x55A289;
                continue;
            }
            0x55A289 => {
                self.m.w32(ebx.wrapping_add(0x3F0), (0x12));
                pc = 0x55A293;
                continue;
            }
            0x55A293 => {
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(edx);
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(8));
                { let v = 0x22; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55A2A1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55A2A1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A0C0, 0x55A2A1);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55A2C2; continue; }
                pc = 0x55A2A5;
                continue;
            }
            0x55A2A5 => {
                let addo = 1;
                { let v = (self.m.r32(ebx.wrapping_add(0x3F0)).wrapping_add(1)); self.m.w32(ebx.wrapping_add(0x3F0), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x3F0)); fl_b = addo;
                fl_a = self.m.r32(ebx.wrapping_add(0x3F0)); fl_b = 0x13;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55A2C2; continue; }
                pc = 0x55A2B5;
                continue;
            }
            0x55A2B5 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebp & ebp; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a == 0) as u32) & 0xFF);
                self.m.w32(ebx.wrapping_add(0x3F0), (eax));
                pc = 0x55A2C2;
                continue;
            }
            0x55A2C2 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(0x10));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(4));
                eax = esp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x14);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55A2DE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55A2DE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A0C0, 0x55A2DE);
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x10));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55A2EB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55A2EB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A0C0, 0x55A2EB);
                fl_a = (((self.m.r8(esp.wrapping_add(0x18)) as u32) & 4) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x55A310; continue; }
                pc = 0x55A2F2;
                continue;
            }
            0x55A2F2 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                eax = self.m.r32(esp.wrapping_add(0x10));
                edx = ecx.wrapping_mul(4);
                ecx = eax.wrapping_mul(4);
                self.m.w32(esp.wrapping_add(0x14), (edx));
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                pc = 0x55A310;
                continue;
            }
            0x55A310 => {
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(edx);
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(4));
                { let v = 0x6F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55A31E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55A31E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A0C0, 0x55A31E);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55A340; continue; }
                pc = 0x55A322;
                continue;
            }
            0x55A322 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(esp.wrapping_add(0x10));
                ecx = eax.wrapping_mul(4);
                eax = edx.wrapping_mul(4);
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                pc = 0x55A340;
                continue;
            }
            0x55A340 => {
                esi = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(esi.wrapping_add(0x7380));
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55A355);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5758b0(&mut r) { self.gen_bt.push(0x55A355); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A0C0, 0x55A355);
                self.m.w32(esi.wrapping_add(0x7380), (eax));
                esi = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(esp.wrapping_add(0x10));
                ecx = self.m.r32(esi.wrapping_add(0x7384));
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55A370);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5758b0(&mut r) { self.gen_bt.push(0x55A370); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A0C0, 0x55A370);
                self.m.w32(esi.wrapping_add(0x7384), (eax));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x779C));
                let addo = 0xFFFC0000;
                ecx = ecx.wrapping_add(0xFFFC0000);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(eax.wrapping_add(0x7380)); fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x55A393; continue; }
                pc = 0x55A38D;
                continue;
            }
            0x55A38D => {
                self.m.w32(eax.wrapping_add(0x7380), (ecx));
                pc = 0x55A393;
                continue;
            }
            0x55A393 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x77A0));
                let addo = 0x3FFFF;
                ecx = ecx.wrapping_add(0x3FFFF);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(eax.wrapping_add(0x7380)); fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55A3B0; continue; }
                pc = 0x55A3AA;
                continue;
            }
            0x55A3AA => {
                self.m.w32(eax.wrapping_add(0x7380), (ecx));
                pc = 0x55A3B0;
                continue;
            }
            0x55A3B0 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x5E0));
                fl_a = eax; fl_b = 2;
                eax = eax.wrapping_sub(2);
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0x7384)); fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55A3CD; continue; }
                pc = 0x55A3C7;
                continue;
            }
            0x55A3C7 => {
                self.m.w32(ecx.wrapping_add(0x7384), (eax));
                pc = 0x55A3CD;
                continue;
            }
            0x55A3CD => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x777C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55A3EE; continue; }
                pc = 0x55A3D9;
                continue;
            }
            0x55A3D9 => {
                fl_a = self.m.r32(eax.wrapping_add(0x7384)); fl_b = 0;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x55A401; continue; }
                pc = 0x55A3E2;
                continue;
            }
            0x55A3E2 => {
                self.m.w32(eax.wrapping_add(0x7384), (0));
                pc = 0x55A401;
                continue;
            }
            0x55A3EE => {
                ecx = 0xFF000000;
                fl_a = self.m.r32(eax.wrapping_add(0x7384)); fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x55A401; continue; }
                pc = 0x55A3FB;
                continue;
            }
            0x55A3FB => {
                self.m.w32(eax.wrapping_add(0x7384), (ecx));
                pc = 0x55A401;
                continue;
            }
            0x55A401 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x3BC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55A439; continue; }
                pc = 0x55A40A;
                continue;
            }
            0x55A40A => {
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
                pc = 0x55A439;
                continue;
            }
            0x55A439 => {
                eax = self.m.r32(ebx.wrapping_add(0x60));
                fl_a = eax; fl_b = 0x22;
                if fl_a == fl_b { pc = 0x55A446; continue; }
                pc = 0x55A441;
                continue;
            }
            0x55A441 => {
                fl_a = eax; fl_b = 0x24;
                if fl_a != fl_b { pc = 0x55A46A; continue; }
                pc = 0x55A446;
                continue;
            }
            0x55A446 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(ebx.wrapping_add(0x3F0));
                edx = eax.wrapping_add(0x7384);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = eax.wrapping_add(0x7380);
                eax = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x384));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55A46A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5593c0(&mut r) { self.gen_bt.push(0x55A46A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A0C0, 0x55A46A);
                pc = 0x55A46A;
                continue;
            }
            0x55A46A => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 0x6E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55A478);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55A478); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A0C0, 0x55A478);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x55A4BD; continue; }
                pc = 0x55A47C;
                continue;
            }
            0x55A47C => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = eax;
                if fl_a != fl_b { pc = 0x55A488; continue; }
                pc = 0x55A482;
                continue;
            }
            0x55A482 => {
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = eax;
                if fl_a == fl_b { pc = 0x55A4BD; continue; }
                pc = 0x55A488;
                continue;
            }
            0x55A488 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x7384));
                edx = self.m.r32(ecx.wrapping_add(0x7380));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ecx.wrapping_add(0x77B0));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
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
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55A4BD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542f70(&mut r) { self.gen_bt.push(0x55A4BD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A0C0, 0x55A4BD);
                pc = 0x55A4BD;
                continue;
            }
            0x55A4BD => {
                fl_a = self.m.r32(esp.wrapping_add(0x3BC)); fl_b = 0;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55A4D3; continue; }
                pc = 0x55A4C7;
                continue;
            }
            0x55A4C7 => {
                ecx = self.m.r32(ebx.wrapping_add(0x3D8));
                self.m.w32(ebx.wrapping_add(0x3D4), (ecx));
                pc = 0x55A4D3;
                continue;
            }
            0x55A4D3 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x3A4;
                esp = esp.wrapping_add(0x3A4);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x55a4e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55a4e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55A4E0, 0);
        let mut pc = 0x55A4E0u32;
        loop {
            match pc {
            0x55A4E0 => {
                fl_a = esp; fl_b = 0x7A4;
                esp = esp.wrapping_sub(0x7A4);
                ecx = self.m.r32(esi.wrapping_add(0x3FC));
                fl_a = ecx & ecx; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(ebp);
                self.m.w32(esp.wrapping_add(8), (eax));
                eax = self.m.r32(esi.wrapping_add(0x38));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x10), (eax));
                if (fl_a as i32) < 0 { pc = 0x55A66C; continue; }
                pc = 0x55A508;
                continue;
            }
            0x55A508 => {
                edi = (((self.m.r16(ebp.wrapping_add(0x777A)) as u32) as u16 as i16 as i32) as u32);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x55A66C; continue; }
                pc = 0x55A519;
                continue;
            }
            0x55A519 => {
                edx = ebp.wrapping_add(0x775A);
                pc = 0x55A520;
                continue;
            }
            0x55A520 => {
                ebx = (((self.m.r16(edx) as u32) as u16 as i16 as i32) as u32);
                fl_a = ebx; fl_b = ecx;
                if fl_a == fl_b { pc = 0x55A53D; continue; }
                pc = 0x55A527;
                continue;
            }
            0x55A527 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 2;
                edx = edx.wrapping_add(2);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55A520; continue; }
                pc = 0x55A531;
                continue;
            }
            0x55A531 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x7A4;
                esp = esp.wrapping_add(0x7A4);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x55A53D => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = ebx;
                if fl_a != fl_b { pc = 0x55A66C; continue; }
                pc = 0x55A547;
                continue;
            }
            0x55A547 => {
                ecx = self.m.r32(esi.wrapping_add(0x38));
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                let addo = self.m.r32(esi.wrapping_add(0x48));
                ecx = ecx.wrapping_add(self.m.r32(esi.wrapping_add(0x48)));
                fl_a = ecx; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebx.wrapping_add(2);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55A559);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x55A559); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A4E0, 0x55A559);
                edi = eax;
                fl_a = edi; fl_b = ebx;
                if fl_a != fl_b { pc = 0x55A57A; continue; }
                pc = 0x55A55F;
                continue;
            }
            0x55A55F => {
                ebp = self.m.r32(ebp.wrapping_add(0x24));
                fl_a = (((self.m.r8(ebp.wrapping_add(0xD9A3)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x55A57A; continue; }
                pc = 0x55A56A;
                continue;
            }
            0x55A56A => {
                fl_a = self.m.r32(ebp.wrapping_add(0xD778)); fl_b = 0x1E7;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55A66C; continue; }
                pc = 0x55A57A;
                continue;
            }
            0x55A57A => {
                edx = self.m.r32(edi);
                edx = self.m.r32(edx.wrapping_add(0xC));
                eax = esp.wrapping_add(0x418);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55A595);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55A595); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A4E0, 0x55A595);
                edi = self.m.r32(edi.wrapping_add(0x44));
                fl_a = edi; fl_b = 0x78;
                if fl_a == fl_b { pc = 0x55A5B5; continue; }
                pc = 0x55A59D;
                continue;
            }
            0x55A59D => {
                fl_a = edi; fl_b = 0x7A;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55A5A7; continue; }
                pc = 0x55A5A2;
                continue;
            }
            0x55A5A2 => {
                fl_a = edi; fl_b = 0x7D;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55A5B5; continue; }
                pc = 0x55A5A7;
                continue;
            }
            0x55A5A7 => {
                fl_a = self.m.r32(esp.wrapping_add(0x434)); fl_b = ebx;
                ebp = 2;
                if fl_a == fl_b { pc = 0x55A5BA; continue; }
                pc = 0x55A5B5;
                continue;
            }
            0x55A5B5 => {
                ebp = 3;
                pc = 0x55A5BA;
                continue;
            }
            0x55A5BA => {
                fl_a = self.m.r32(esi.wrapping_add(0x74)); fl_b = ebx;
                edi = self.m.r32(esp.wrapping_add(0xC));
                if fl_a == fl_b { pc = 0x55A613; continue; }
                pc = 0x55A5C3;
                continue;
            }
            0x55A5C3 => {
                fl_a = self.m.r32(esi.wrapping_add(0x414)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x55A5E5; continue; }
                pc = 0x55A5CB;
                continue;
            }
            0x55A5CB => {
                ecx = self.m.r32(esi.wrapping_add(0x418));
                eax = self.m.r32(edi);
                edx = self.m.r32(eax.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55A5DB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55A5DB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A4E0, 0x55A5DB);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x55A5E5; continue; }
                pc = 0x55A5DF;
                continue;
            }
            0x55A5DF => {
                self.m.w32(esi.wrapping_add(0x414), (ebx));
                pc = 0x55A5E5;
                continue;
            }
            0x55A5E5 => {
                eax = self.m.r32(edi);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55A5EF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55A5EF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A4E0, 0x55A5EF);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x55A5FB; continue; }
                pc = 0x55A5F3;
                continue;
            }
            0x55A5F3 => {
                fl_a = self.m.r32(esi.wrapping_add(0x434)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x55A613; continue; }
                pc = 0x55A5FB;
                continue;
            }
            0x55A5FB => {
                eax = esp.wrapping_add(0x10);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x7B8));
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 4;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55A613);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x55A613); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A4E0, 0x55A613);
                pc = 0x55A613;
                continue;
            }
            0x55A613 => {
                fl_a = self.m.r32(esi.wrapping_add(0x70)); fl_b = ebx;
                self.m.w32(esi.wrapping_add(0x434), (ebx));
                if fl_a == fl_b { pc = 0x55A66C; continue; }
                pc = 0x55A61E;
                continue;
            }
            0x55A61E => {
                edx = self.m.r32(edi);
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55A629);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55A629); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A4E0, 0x55A629);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55A645; continue; }
                pc = 0x55A62D;
                continue;
            }
            0x55A62D => {
                eax = self.m.r32(esp.wrapping_add(0x7B4));
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x2D; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 4;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55A645);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x55A645); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A4E0, 0x55A645);
                pc = 0x55A645;
                continue;
            }
            0x55A645 => {
                edx = self.m.r32(edi);
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55A650);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55A650); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A4E0, 0x55A650);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55A66C; continue; }
                pc = 0x55A654;
                continue;
            }
            0x55A654 => {
                eax = self.m.r32(esp.wrapping_add(0x7B4));
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x2E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 4;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55A66C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x55A66C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A4E0, 0x55A66C);
                pc = 0x55A66C;
                continue;
            }
            0x55A66C => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x7A4;
                esp = esp.wrapping_add(0x7A4);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x55a680 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55a680(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55A680, 0);
        let mut pc = 0x55A680u32;
        loop {
            match pc {
            0x55A680 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                ebx = self.m.r32(edi.wrapping_add(0x3FC));
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x55A701; continue; }
                pc = 0x55A690;
                continue;
            }
            0x55A690 => {
                esi = self.m.r32(edi.wrapping_add(0x2C));
                ecx = (((self.m.r16(esi.wrapping_add(0x777A)) as u32) as u16 as i16 as i32) as u32);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x55A701; continue; }
                pc = 0x55A6A0;
                continue;
            }
            0x55A6A0 => {
                edx = esi.wrapping_add(0x775A);
                pc = 0x55A6A6;
                continue;
            }
            0x55A6A6 => {
                ebp = (((self.m.r16(edx) as u32) as u16 as i16 as i32) as u32);
                fl_a = ebp; fl_b = ebx;
                if fl_a == fl_b { pc = 0x55A6BE; continue; }
                pc = 0x55A6AD;
                continue;
            }
            0x55A6AD => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 2;
                edx = edx.wrapping_add(2);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55A6A6; continue; }
                pc = 0x55A6B7;
                continue;
            }
            0x55A6B7 => {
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
            0x55A6BE => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x55A701; continue; }
                pc = 0x55A6C2;
                continue;
            }
            0x55A6C2 => {
                eax = self.m.r32(edi.wrapping_add(0x38));
                ecx = self.m.r32(edi.wrapping_add(0x48));
                eax = eax.wrapping_mul(0x51C);
                ecx = ecx.wrapping_mul(0x9C);
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4090)); fl_b = 0x64;
                if fl_a == fl_b { pc = 0x55A701; continue; }
                pc = 0x55A6E0;
                continue;
            }
            0x55A6E0 => {
                fl_a = self.m.r32(edi.wrapping_add(0x80)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55A6F5; continue; }
                pc = 0x55A6E9;
                continue;
            }
            0x55A6E9 => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55A6F5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55abc0(&mut r) { self.gen_bt.push(0x55A6F5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A680, 0x55A6F5);
                pc = 0x55A6F5;
                continue;
            }
            0x55A6F5 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55A701);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55a710(&mut r) { self.gen_bt.push(0x55A701); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A680, 0x55A701);
                pc = 0x55A701;
                continue;
            }
            0x55A701 => {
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

    /// WA 0x55a710 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55a710(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55A710, 0);
        let mut pc = 0x55A710u32;
        loop {
            match pc {
            0x55A710 => {
                fl_a = esp; fl_b = 0x420;
                esp = esp.wrapping_sub(0x420);
                eax = self.m.r32(edi.wrapping_add(0x38));
                edx = self.m.r32(edi.wrapping_add(0x48));
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                edx = edx.wrapping_mul(0x9C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = eax;
                eax = eax.wrapping_mul(0x51C);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                eax = self.m.r32(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4090));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ecx);
                ecx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0xFFFFFFFF;
                self.m.w32(esp.wrapping_add(0x20), (ebp));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55A77C; continue; }
                pc = 0x55A74F;
                continue;
            }
            0x55A74F => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 0xC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55A75A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55A75A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A710, 0x55A75A);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55A77C; continue; }
                pc = 0x55A75E;
                continue;
            }
            0x55A75E => {
                eax = self.m.r32(esp.wrapping_add(0x430));
                ecx = 8;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55A76F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9330(&mut r) { self.gen_bt.push(0x55A76F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A710, 0x55A76F);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55A77C; continue; }
                pc = 0x55A773;
                continue;
            }
            0x55A773 => {
                self.m.w32(eax, (0x1A));
                self.m.w32(eax.wrapping_add(4), (ebp));
                pc = 0x55A77C;
                continue;
            }
            0x55A77C => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x548));
                fl_a = self.m.r32(ecx.wrapping_add(0x1DC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55AAB2; continue; }
                pc = 0x55A792;
                continue;
            }
            0x55A792 => {
                fl_a = self.m.r32(edi.wrapping_add(0x3D0)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55A7AE; continue; }
                pc = 0x55A79B;
                continue;
            }
            0x55A79B => {
                edx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x1E3;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55AAB2; continue; }
                pc = 0x55A7AE;
                continue;
            }
            0x55A7AE => {
                fl_a = self.m.r32(eax.wrapping_add(0x5EC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55A7FC; continue; }
                pc = 0x55A7B7;
                continue;
            }
            0x55A7B7 => {
                ecx = self.m.r32(edi.wrapping_add(0x38));
                edx = self.m.r32(edi.wrapping_add(0x48));
                ecx = ecx.wrapping_mul(0x51C);
                edx = edx.wrapping_mul(0x9C);
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4128)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55A7FC; continue; }
                pc = 0x55A7D5;
                continue;
            }
            0x55A7D5 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55A7E0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55A7E0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A710, 0x55A7E0);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55A7FC; continue; }
                pc = 0x55A7E4;
                continue;
            }
            0x55A7E4 => {
                eax = esp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x434));
                { let v = 0x43; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 4;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55A7FC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x55A7FC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A710, 0x55A7FC);
                pc = 0x55A7FC;
                continue;
            }
            0x55A7FC => {
                fl_a = (((self.m.r8(esp.wrapping_add(0x434)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x55AAB2; continue; }
                pc = 0x55A80A;
                continue;
            }
            0x55A80A => {
                fl_a = self.m.r32(edi.wrapping_add(0x3D0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55AAB2; continue; }
                pc = 0x55A817;
                continue;
            }
            0x55A817 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                ebp = 0;
                fl_a = 0; fl_b = 0;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55A824);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55A824); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A710, 0x55A824);
                edx = self.m.r32(esi);
                ebx = eax;
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 9; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55A831);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55A831); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A710, 0x55A831);
                edx = self.m.r32(esi);
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55A840);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55A840); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A710, 0x55A840);
                edx = self.m.r32(esi);
                self.m.w32(esp.wrapping_add(0x18), (eax));
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55A84F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55A84F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A710, 0x55A84F);
                self.m.w32(esp.wrapping_add(0x10), (eax));
                eax = self.m.r32(esp.wrapping_add(0x14));
                fl_a = eax; fl_b = 0x66;
                if fl_a != fl_b { pc = 0x55A898; continue; }
                pc = 0x55A85C;
                continue;
            }
            0x55A85C => {
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(0xD971)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if (fl_a as u8 as i8) <= (fl_b as u8 as i8) { pc = 0x55A8AF; continue; }
                pc = 0x55A86B;
                continue;
            }
            0x55A86B => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a != 0 { pc = 0x55A884; continue; }
                pc = 0x55A86F;
                continue;
            }
            0x55A86F => {
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = ebp;
                if fl_a != fl_b { pc = 0x55A884; continue; }
                pc = 0x55A875;
                continue;
            }
            0x55A875 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(4));
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55A880);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55A880); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A710, 0x55A880);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55A8A9; continue; }
                pc = 0x55A884;
                continue;
            }
            0x55A884 => {
                fl_a = self.m.r32(edi.wrapping_add(0x41C)); fl_b = ebp;
                if fl_a != fl_b { pc = 0x55A8AF; continue; }
                pc = 0x55A88C;
                continue;
            }
            0x55A88C => {
                self.m.w32(edi.wrapping_add(0x41C), (2));
                pc = 0x55A8AF;
                continue;
            }
            0x55A898 => {
                fl_a = eax; fl_b = 0x65;
                if fl_a == fl_b { pc = 0x55A8AF; continue; }
                pc = 0x55A89D;
                continue;
            }
            0x55A89D => {
                fl_a = eax; fl_b = 0x8B;
                if fl_a == fl_b { pc = 0x55A8AF; continue; }
                pc = 0x55A8A4;
                continue;
            }
            0x55A8A4 => {
                fl_a = eax; fl_b = 0x67;
                if fl_a == fl_b { pc = 0x55A8AF; continue; }
                pc = 0x55A8A9;
                continue;
            }
            0x55A8A9 => {
                self.m.w32(edi.wrapping_add(0x41C), (ebp));
                pc = 0x55A8AF;
                continue;
            }
            0x55A8AF => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x10));
                if fl_a != fl_b { pc = 0x55A8BF; continue; }
                pc = 0x55A8B9;
                continue;
            }
            0x55A8B9 => {
                self.m.w32(edi.wrapping_add(0x41C), (ebp));
                pc = 0x55A8BF;
                continue;
            }
            0x55A8BF => {
                fl_a = self.m.r32(edi.wrapping_add(0x41C)); fl_b = ebp;
                if fl_a != fl_b { pc = 0x55A90B; continue; }
                pc = 0x55A8C7;
                continue;
            }
            0x55A8C7 => {
                fl_a = ebx & ebx; fl_b = 0;
                ebx = self.m.r32(esp.wrapping_add(0x430));
                if fl_a == 0 { pc = 0x55A8EA; continue; }
                pc = 0x55A8D2;
                continue;
            }
            0x55A8D2 => {
                ecx = esp.wrapping_add(0x20);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 4;
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55A8E5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x55A8E5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A710, 0x55A8E5);
                ebp = 1;
                pc = 0x55A8EA;
                continue;
            }
            0x55A8EA => {
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55A912; continue; }
                pc = 0x55A8F1;
                continue;
            }
            0x55A8F1 => {
                edx = esp.wrapping_add(0x20);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x21; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 4;
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55A904);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x55A904); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A710, 0x55A904);
                ebp = 1;
                pc = 0x55A912;
                continue;
            }
            0x55A90B => {
                ebx = self.m.r32(esp.wrapping_add(0x430));
                pc = 0x55A912;
                continue;
            }
            0x55A912 => {
                fl_a = self.m.r32(edi.wrapping_add(0x41C)); fl_b = 2;
                if fl_a != fl_b { pc = 0x55A97C; continue; }
                pc = 0x55A91B;
                continue;
            }
            0x55A91B => {
                self.m.w32(edi.wrapping_add(0x41C), (1));
                pc = 0x55A925;
                continue;
            }
            0x55A925 => {
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x55A95A; continue; }
                pc = 0x55A929;
                continue;
            }
            0x55A929 => {
                edx = self.m.r32(edi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x1D;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55A95A; continue; }
                pc = 0x55A938;
                continue;
            }
            0x55A938 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 0xB; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55A943);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55A943); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A710, 0x55A943);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55A95A; continue; }
                pc = 0x55A947;
                continue;
            }
            0x55A947 => {
                ecx = esp.wrapping_add(0x20);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x62; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 4;
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55A95A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x55A95A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A710, 0x55A95A);
                pc = 0x55A95A;
                continue;
            }
            0x55A95A => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                fl_a = eax; fl_b = 0x78;
                if fl_a == fl_b { pc = 0x55A96D; continue; }
                pc = 0x55A963;
                continue;
            }
            0x55A963 => {
                fl_a = eax; fl_b = 0x7A;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55A9BA; continue; }
                pc = 0x55A968;
                continue;
            }
            0x55A968 => {
                fl_a = eax; fl_b = 0x7D;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x55A9BA; continue; }
                pc = 0x55A96D;
                continue;
            }
            0x55A96D => {
                ebp = 3;
                self.m.w32(esp.wrapping_add(0x10), (2));
                pc = 0x55A9C7;
                continue;
            }
            0x55A97C => {
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55A99B; continue; }
                pc = 0x55A983;
                continue;
            }
            0x55A983 => {
                eax = esp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 4;
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55A996);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x55A996); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A710, 0x55A996);
                ebp = 1;
                pc = 0x55A99B;
                continue;
            }
            0x55A99B => {
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55A925; continue; }
                pc = 0x55A9A2;
                continue;
            }
            0x55A9A2 => {
                ecx = esp.wrapping_add(0x20);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 4;
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55A9B5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x55A9B5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A710, 0x55A9B5);
                pc = 0x55A929;
                continue;
            }
            0x55A9BA => {
                ebp = 2;
                self.m.w32(esp.wrapping_add(0x10), (4));
                pc = 0x55A9C7;
                continue;
            }
            0x55A9C7 => {
                fl_a = self.m.r32(edi.wrapping_add(0x414)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55AA2D; continue; }
                pc = 0x55A9D0;
                continue;
            }
            0x55A9D0 => {
                eax = self.m.r32(edi.wrapping_add(0x418));
                fl_a = ebp; fl_b = eax;
                if fl_a != fl_b { pc = 0x55A9E8; continue; }
                pc = 0x55A9DA;
                continue;
            }
            0x55A9DA => {
                edx = self.m.r32(esi);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x10));
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55A9E4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55A9E4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A710, 0x55A9E4);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x55AA2D; continue; }
                pc = 0x55A9E8;
                continue;
            }
            0x55A9E8 => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 0x68;
                if fl_a != fl_b { pc = 0x55AA23; continue; }
                pc = 0x55A9EF;
                continue;
            }
            0x55A9EF => {
                ecx = self.m.r32(edi.wrapping_add(0x38));
                edx = self.m.r32(edi.wrapping_add(0x48));
                ecx = ecx.wrapping_mul(0x51C);
                eax = self.m.r32(edi.wrapping_add(0x2C));
                edx = edx.wrapping_mul(0x9C);
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4128)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55AA23; continue; }
                pc = 0x55AA10;
                continue;
            }
            0x55AA10 => {
                ecx = esp.wrapping_add(0x20);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x27; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 4;
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55AA23);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x55AA23); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A710, 0x55AA23);
                pc = 0x55AA23;
                continue;
            }
            0x55AA23 => {
                self.m.w32(edi.wrapping_add(0x414), (0));
                pc = 0x55AA2D;
                continue;
            }
            0x55AA2D => {
                fl_a = self.m.r32(edi.wrapping_add(0x60)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55AA3A; continue; }
                pc = 0x55AA33;
                continue;
            }
            0x55AA33 => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 0x73;
                if fl_a != fl_b { pc = 0x55AA6B; continue; }
                pc = 0x55AA3A;
                continue;
            }
            0x55AA3A => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55AA44);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55AA44); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A710, 0x55AA44);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55AA6B; continue; }
                pc = 0x55AA48;
                continue;
            }
            0x55AA48 => {
                ecx = esp.wrapping_add(0x20);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x26; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 4;
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55AA5B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x55AA5B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A710, 0x55AA5B);
                self.m.w32(edi.wrapping_add(0x414), (1));
                self.m.w32(edi.wrapping_add(0x418), (ebp));
                pc = 0x55AA6B;
                continue;
            }
            0x55AA6B => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55AA76);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55AA76); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A710, 0x55AA76);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55AA8D; continue; }
                pc = 0x55AA7A;
                continue;
            }
            0x55AA7A => {
                ecx = esp.wrapping_add(0x20);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x25; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 4;
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55AA8D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x55AA8D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A710, 0x55AA8D);
                pc = 0x55AA8D;
                continue;
            }
            0x55AA8D => {
                edx = self.m.r32(esi);
                eax = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(edx.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55AA9B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55AA9B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A710, 0x55AA9B);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55AAB2; continue; }
                pc = 0x55AA9F;
                continue;
            }
            0x55AA9F => {
                eax = esp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x24; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 4;
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55AAB2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x55AAB2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55A710, 0x55AAB2);
                pc = 0x55AAB2;
                continue;
            }
            0x55AAB2 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x420;
                esp = esp.wrapping_add(0x420);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x55aac0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55aac0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55AAC0, 0);
        let mut pc = 0x55AAC0u32;
        loop {
            match pc {
            0x55AAC0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(eax, (0));
                eax = self.m.r32(ecx.wrapping_add(0x38));
                eax = eax.wrapping_mul(0x51C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ecx.wrapping_add(0x2C));
                ebx = self.m.r32(eax.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x462C));
                ebp = eax.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x4628);
                ebx = ebx.wrapping_mul(0x8E);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 1;
                self.m.w32(esp.wrapping_add(0x10), (ebx));
                pc = 0x55AB04;
                continue;
            }
            0x55AB00 => {
                ebx = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x55AB04;
                continue;
            }
            0x55AB04 => {
                let addo = edx;
                ebx = ebx.wrapping_add(edx);
                fl_a = ebx; fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0x65F8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55AB2E; continue; }
                pc = 0x55AB10;
                continue;
            }
            0x55AB10 => {
                fl_a = self.m.r32(esi.wrapping_add(0x7234)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55ABA5; continue; }
                pc = 0x55AB1D;
                continue;
            }
            0x55AB1D => {
                fl_a = self.m.r32(esi.wrapping_add(0x7250)); fl_b = 0x1E4;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55AB2E; continue; }
                pc = 0x55AB29;
                continue;
            }
            0x55AB29 => {
                fl_a = edx; fl_b = 0x28;
                if fl_a != fl_b { pc = 0x55ABA5; continue; }
                pc = 0x55AB2E;
                continue;
            }
            0x55AB2E => {
                fl_a = self.m.r32(esi.wrapping_add(0x7250)); fl_b = 0xFFFFFFFE;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55AB67; continue; }
                pc = 0x55AB37;
                continue;
            }
            0x55AB37 => {
                fl_a = edx; fl_b = 0x3B;
                if fl_a != fl_b { pc = 0x55AB67; continue; }
                pc = 0x55AB3C;
                continue;
            }
            0x55AB3C => {
                ecx = self.m.r32(ebp.wrapping_sub(4));
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = 1;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55ABA5; continue; }
                pc = 0x55AB46;
                continue;
            }
            0x55AB46 => {
                eax = ebp.wrapping_sub(0x4A0);
                pc = 0x55AB50;
                continue;
            }
            0x55AB50 => {
                fl_a = self.m.r32(eax); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55AB58; continue; }
                pc = 0x55AB55;
                continue;
            }
            0x55AB55 => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                pc = 0x55AB58;
                continue;
            }
            0x55AB58 => {
                let addo = 0x9C;
                eax = eax.wrapping_add(0x9C);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x55AB50; continue; }
                pc = 0x55AB62;
                continue;
            }
            0x55AB62 => {
                fl_a = edi; fl_b = 1;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55ABA5; continue; }
                pc = 0x55AB67;
                continue;
            }
            0x55AB67 => {
                fl_a = self.m.r32(esi.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0x64DC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55ABA5; continue; }
                pc = 0x55AB71;
                continue;
            }
            0x55AB71 => {
                eax = self.m.r32(esi.wrapping_add(0x510));
                edi = self.m.r32(esp.wrapping_add(0x18));
                ecx = edx;
                ecx = ecx.wrapping_mul(0x1D0);
                fl_a = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(8)); fl_b = edi;
                if fl_a != fl_b { pc = 0x55ABA5; continue; }
                pc = 0x55AB89;
                continue;
            }
            0x55AB89 => {
                fl_a = edx; fl_b = 0x43;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55AB93; continue; }
                pc = 0x55AB8E;
                continue;
            }
            0x55AB8E => {
                fl_a = edx; fl_b = 0x46;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55ABA5; continue; }
                pc = 0x55AB93;
                continue;
            }
            0x55AB93 => {
                ecx = self.m.r32(esp.wrapping_add(0x20));
                eax = self.m.r32(ecx);
                edi = self.m.r32(esp.wrapping_add(0x1C));
                self.m.w32(edi.wrapping_add(eax.wrapping_mul(4)), (edx));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx, (eax));
                pc = 0x55ABA5;
                continue;
            }
            0x55ABA5 => {
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = 0x47;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55AB00; continue; }
                pc = 0x55ABB1;
                continue;
            }
            0x55ABB1 => {
                ecx = self.m.r32(esp.wrapping_add(0x20));
                eax = self.m.r32(ecx);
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
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x55abc0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55abc0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55ABC0, 0);
        let mut pc = 0x55ABC0u32;
        loop {
            match pc {
            0x55ABC0 => {
                fl_a = esp; fl_b = 0x530;
                esp = esp.wrapping_sub(0x530);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                fl_a = self.m.r32(edi.wrapping_add(0x4C)); fl_b = 0;
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ebx = self.m.r32(eax);
                self.m.w32(esp.wrapping_add(0x14), (ebx));
                if fl_a != fl_b { pc = 0x55AE3C; continue; }
                pc = 0x55ABDF;
                continue;
            }
            0x55ABDF => {
                ecx = self.m.r32(edi.wrapping_add(0x38));
                edx = self.m.r32(edi.wrapping_add(0x48));
                ecx = ecx.wrapping_mul(0x51C);
                edx = edx.wrapping_mul(0x9C);
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4128)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55AE3C; continue; }
                pc = 0x55AC01;
                continue;
            }
            0x55AC01 => {
                fl_a = self.m.r32(edi.wrapping_add(0x70)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55AE3C; continue; }
                pc = 0x55AC0B;
                continue;
            }
            0x55AC0B => {
                fl_a = self.m.r32(edi.wrapping_add(0x74)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55AE3C; continue; }
                pc = 0x55AC15;
                continue;
            }
            0x55AC15 => {
                ebp = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x55AC17;
                continue;
            }
            0x55AC17 => {
                eax = self.m.r32(ebx);
                edx = self.m.r32(eax.wrapping_add(0xC));
                ecx = ebp.wrapping_add(0x42);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55AC24);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55AC24); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55ABC0, 0x55AC24);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55AC7B; continue; }
                pc = 0x55AC28;
                continue;
            }
            0x55AC28 => {
                eax = esp.wrapping_add(0x10);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x1C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55AC3A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55aac0(&mut r) { self.gen_bt.push(0x55AC3A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55ABC0, 0x55AC3A);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55AC7B; continue; }
                pc = 0x55AC3E;
                continue;
            }
            0x55AC3E => {
                esi = self.m.r32(esp.wrapping_add(0x10));
                edx = 0;
                fl_a = 0; fl_b = 0;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x55AC67; continue; }
                pc = 0x55AC4A;
                continue;
            }
            0x55AC4A => {
                ebx = self.m.r32(edi.wrapping_add(0x60));
                pc = 0x55AC50;
                continue;
            }
            0x55AC50 => {
                fl_a = self.m.r32(esp.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x18)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x55AC5C; continue; }
                pc = 0x55AC56;
                continue;
            }
            0x55AC56 => {
                eax = ecx.wrapping_add(1);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = esi as i32 as i64; if d == 0 { return Err(Gap::Insn(0x55AC5A)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                pc = 0x55AC5C;
                continue;
            }
            0x55AC5C => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = esi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55AC50; continue; }
                pc = 0x55AC63;
                continue;
            }
            0x55AC63 => {
                ebx = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x55AC67;
                continue;
            }
            0x55AC67 => {
                edx = self.m.r32(esp.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x18));
                eax = self.m.r32(esp.wrapping_add(0x544));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55AC7B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_558e30(&mut r) { self.gen_bt.push(0x55AC7B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55ABC0, 0x55AC7B);
                pc = 0x55AC7B;
                continue;
            }
            0x55AC7B => {
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = ebp; fl_b = 0xD;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55AC17; continue; }
                pc = 0x55AC83;
                continue;
            }
            0x55AC83 => {
                fl_a = self.m.r32(edi.wrapping_add(0x3B0)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55AD16; continue; }
                pc = 0x55AC90;
                continue;
            }
            0x55AC90 => {
                edx = self.m.r32(edi.wrapping_add(0x2C));
                edx = self.m.r32(edx.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(0xD9D0)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                ebx = self.m.r32(edi.wrapping_add(0x38));
                ebp = self.m.r32(edi.wrapping_add(0x48));
                ecx = 1;
                eax = ecx.wrapping_add(4);
                if fl_a == fl_b { pc = 0x55ACBB; continue; }
                pc = 0x55ACAD;
                continue;
            }
            0x55ACAD => {
                fl_a = (((self.m.r8(edx.wrapping_add(0xD9B1)) as u32)) & 0xFF); fl_b = ((0x1B) & 0xFF);
                eax = ecx.wrapping_add(8);
                if (fl_a as u8 as i8) < (fl_b as u8 as i8) { pc = 0x55ACBB; continue; }
                pc = 0x55ACB9;
                continue;
            }
            0x55ACB9 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x55ACBB;
                continue;
            }
            0x55ACBB => {
                fl_a = ecx; fl_b = eax;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x55ADA2; continue; }
                pc = 0x55ACC3;
                continue;
            }
            0x55ACC3 => {
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                esi = ecx.wrapping_sub(1);
                self.m.w32(esp.wrapping_add(0x10), (eax));
                pc = 0x55ACD0;
                continue;
            }
            0x55ACD0 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0xC));
                edx = esi.wrapping_add(0x38);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55ACDF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55ACDF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55ABC0, 0x55ACDF);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55AD07; continue; }
                pc = 0x55ACE3;
                continue;
            }
            0x55ACE3 => {
                eax = self.m.r32(esp.wrapping_add(0x544));
                ecx = 0x10;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55ACF4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9330(&mut r) { self.gen_bt.push(0x55ACF4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55ABC0, 0x55ACF4);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55AD07; continue; }
                pc = 0x55ACF8;
                continue;
            }
            0x55ACF8 => {
                self.m.w32(eax, (0x2F));
                self.m.w32(eax.wrapping_add(4), (ebx));
                self.m.w32(eax.wrapping_add(8), (ebp));
                self.m.w32(eax.wrapping_add(0xC), (esi));
                pc = 0x55AD07;
                continue;
            }
            0x55AD07 => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x10), v); }
                if fl_a != fl_b { pc = 0x55ACD0; continue; }
                pc = 0x55AD11;
                continue;
            }
            0x55AD11 => {
                pc = 0x55ADA2;
                continue;
            }
            0x55AD16 => {
                fl_a = self.m.r32(edi.wrapping_add(0x3C4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55ADA2; continue; }
                pc = 0x55AD23;
                continue;
            }
            0x55AD23 => {
                ecx = self.m.r32(edi.wrapping_add(0x38));
                edx = self.m.r32(edi.wrapping_add(0x48));
                self.m.w32(esp.wrapping_add(0x138), (ecx));
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD9D0)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                self.m.w32(esp.wrapping_add(0x13C), (edx));
                eax = 5;
                if fl_a == fl_b { pc = 0x55AD5A; continue; }
                pc = 0x55AD4B;
                continue;
            }
            0x55AD4B => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD9B1)) as u32)) & 0xFF); fl_b = ((0x1B) & 0xFF);
                eax = (eax & !0xFF) | ((((fl_a as u8 as i8) >= (fl_b as u8 as i8)) as u32) & 0xFF);
                let addo = 9;
                eax = eax.wrapping_add(9);
                fl_a = eax; fl_b = addo;
                pc = 0x55AD5A;
                continue;
            }
            0x55AD5A => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x55ADA2; continue; }
                pc = 0x55AD5E;
                continue;
            }
            0x55AD5E => {
                esi = 1;
                ebx = eax;
                pc = 0x55AD65;
                continue;
            }
            0x55AD65 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0xC));
                eax = esi.wrapping_add(0x37);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55AD74);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55AD74); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55ABC0, 0x55AD74);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55AD9A; continue; }
                pc = 0x55AD78;
                continue;
            }
            0x55AD78 => {
                eax = esp.wrapping_add(0x138);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x548));
                { let v = 0x30; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0xC;
                self.m.w32(esp.wrapping_add(0x148), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55AD9A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x55AD9A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55ABC0, 0x55AD9A);
                pc = 0x55AD9A;
                continue;
            }
            0x55AD9A => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = ebx; fl_b = 1;
                ebx = ebx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x55AD65; continue; }
                pc = 0x55ADA2;
                continue;
            }
            0x55ADA2 => {
                fl_a = self.m.r32(edi.wrapping_add(0x3B4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55AE3C; continue; }
                pc = 0x55ADAF;
                continue;
            }
            0x55ADAF => {
                esi = self.m.r32(esp.wrapping_add(0x14));
                ebx = self.m.r32(edi.wrapping_add(0x38));
                edx = self.m.r32(esi);
                edi = self.m.r32(edi.wrapping_add(0x48));
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 0x4F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                self.m.w32(esp.wrapping_add(0x13C), (ebx));
                self.m.w32(esp.wrapping_add(0x140), (edi));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55ADD2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55ADD2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55ABC0, 0x55ADD2);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55AE07; continue; }
                pc = 0x55ADD6;
                continue;
            }
            0x55ADD6 => {
                eax = self.m.r32(esp.wrapping_add(0x544));
                esi = 0;
                fl_a = 0; fl_b = 0;
                ecx = esi.wrapping_add(0x10);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55ADE7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9330(&mut r) { self.gen_bt.push(0x55ADE7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55ABC0, 0x55ADE7);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55AE3C; continue; }
                pc = 0x55ADEB;
                continue;
            }
            0x55ADEB => {
                self.m.w32(eax, (0x31));
                self.m.w32(eax.wrapping_add(4), (ebx));
                self.m.w32(eax.wrapping_add(8), (edi));
                self.m.w32(eax.wrapping_add(0xC), (esi));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x530;
                esp = esp.wrapping_add(0x530);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x55AE07 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 0x50; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55AE12);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55AE12); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55ABC0, 0x55AE12);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55AE3C; continue; }
                pc = 0x55AE16;
                continue;
            }
            0x55AE16 => {
                eax = self.m.r32(esp.wrapping_add(0x544));
                ecx = esp.wrapping_add(0x138);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x31; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0xC;
                self.m.w32(esp.wrapping_add(0x148), (1));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55AE3C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x55AE3C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55ABC0, 0x55AE3C);
                pc = 0x55AE3C;
                continue;
            }
            0x55AE3C => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x530;
                esp = esp.wrapping_add(0x530);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// 0x55AE50 (EDI = team): headful replay request
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55ae50(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55AE50, 0);
        let mut pc = 0x55AE50u32;
        loop {
            match pc {
            0x55AE50 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = self.m.r32(ebx.wrapping_add(0x7EF8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55AEA4; continue; }
                pc = 0x55AE5D;
                continue;
            }
            0x55AE5D => {
                fl_a = self.m.r32(edi.wrapping_add(0x3C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55AEA4; continue; }
                pc = 0x55AE63;
                continue;
            }
            0x55AE63 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(edi.wrapping_add(0x3FC));
                fl_a = esi & esi; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x55AEA3; continue; }
                pc = 0x55AE6E;
                continue;
            }
            0x55AE6E => {
                edx = ebx.wrapping_add(0x7718);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55AE79);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_525fd0(&mut r) { self.gen_bt.push(0x55AE79); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55AE50, 0x55AE79);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x55AEA3; continue; }
                pc = 0x55AE7D;
                continue;
            }
            0x55AE7D => {
                fl_a = self.m.r32(ebx.wrapping_add(0x72E8)); fl_b = eax;
                if fl_a != fl_b { pc = 0x55AEA3; continue; }
                pc = 0x55AE85;
                continue;
            }
            0x55AE85 => {
                eax = ebx;
                ecx = self.m.r32(eax);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 0x2F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55AE92);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55AE92); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55AE50, 0x55AE92);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55AEA3; continue; }
                pc = 0x55AE96;
                continue;
            }
            0x55AE96 => {
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                self.m.w32(ecx.wrapping_add(0x72E8), (1));
                pc = 0x55AEA3;
                continue;
            }
            0x55AEA3 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x55AEA4;
                continue;
            }
            0x55AEA4 => {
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

    /// 0x55AEB0 (EDI = team): headful worm focus
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55aeb0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55AEB0, 0);
        let mut pc = 0x55AEB0u32;
        loop {
            match pc {
            0x55AEB0 => {
                fl_a = esp; fl_b = 0x7B0;
                esp = esp.wrapping_sub(0x7B0);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = self.m.r32(ebp.wrapping_add(0x7EF8)); fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x55B04E; continue; }
                pc = 0x55AEC9;
                continue;
            }
            0x55AEC9 => {
                fl_a = self.m.r32(edi.wrapping_add(0x3C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55B04E; continue; }
                pc = 0x55AED3;
                continue;
            }
            0x55AED3 => {
                esi = self.m.r32(edi.wrapping_add(0x3FC));
                fl_a = esi & esi; fl_b = 0;
                eax = self.m.r32(ebp.wrapping_add(0x7E9C));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                ebx = (ebx & !0xFF) | ((1) & 0xFF);
                if (fl_a as i32) < 0 { pc = 0x55AEFE; continue; }
                pc = 0x55AEE9;
                continue;
            }
            0x55AEE9 => {
                edx = ebp.wrapping_add(0x7718);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55AEF4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_525fd0(&mut r) { self.gen_bt.push(0x55AEF4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55AEB0, 0x55AEF4);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x55AEFE; continue; }
                pc = 0x55AEF8;
                continue;
            }
            0x55AEF8 => {
                self.m.w8(esp.wrapping_add(0x13), ((ebx & 0xFF)) as u8);
                pc = 0x55AF24;
                continue;
            }
            0x55AEFE => {
                eax = self.m.r32(edi.wrapping_add(0x38));
                fl_a = self.m.r32(ebp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x7E6C)); fl_b = 0;
                self.m.w8(esp.wrapping_add(0x13), (0) as u8);
                if fl_a != fl_b { pc = 0x55AF24; continue; }
                pc = 0x55AF10;
                continue;
            }
            0x55AF10 => {
                eax = eax.wrapping_mul(0x51C);
                fl_a = (((self.m.r8(eax.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(0x4628)) as u32) & 8) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x55B04E; continue; }
                pc = 0x55AF24;
                continue;
            }
            0x55AF24 => {
                ecx = self.m.r32(edi.wrapping_add(0x38));
                edx = self.m.r32(edi.wrapping_add(0x48));
                ecx = ecx.wrapping_mul(0x51C);
                edx = edx.wrapping_mul(0x9C);
                let addo = ebp;
                ecx = ecx.wrapping_add(ebp);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4090)); fl_b = 0x64;
                if fl_a == fl_b { pc = 0x55B04E; continue; }
                pc = 0x55AF46;
                continue;
            }
            0x55AF46 => {
                fl_a = self.m.r32(edi.wrapping_add(0x3D0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55AF60; continue; }
                pc = 0x55AF4F;
                continue;
            }
            0x55AF4F => {
                fl_a = self.m.r32(edi.wrapping_add(0x70)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55AF60; continue; }
                pc = 0x55AF55;
                continue;
            }
            0x55AF55 => {
                fl_a = self.m.r32(edi.wrapping_add(0x420)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55AF60; continue; }
                pc = 0x55AF5E;
                continue;
            }
            0x55AF5E => {
                ebx = (ebx & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                pc = 0x55AF60;
                continue;
            }
            0x55AF60 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((ebx & 0xFF) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x55AF77; continue; }
                pc = 0x55AF66;
                continue;
            }
            0x55AF66 => {
                eax = ebp;
                ecx = self.m.r32(eax);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 0xE; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55AF73);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55AF73); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55AEB0, 0x55AF73);
                esi = eax;
                pc = 0x55AF81;
                continue;
            }
            0x55AF77 => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = esi;
                if fl_a == fl_b { pc = 0x55B04E; continue; }
                pc = 0x55AF81;
                continue;
            }
            0x55AF81 => {
                ecx = self.m.r32(edi.wrapping_add(0x38));
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                let addo = self.m.r32(edi.wrapping_add(0x48));
                ecx = ecx.wrapping_add(self.m.r32(edi.wrapping_add(0x48)));
                fl_a = ecx; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 2;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55AF95);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x55AF95); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55AEB0, 0x55AF95);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55B04E; continue; }
                pc = 0x55AF9D;
                continue;
            }
            0x55AF9D => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(0xC));
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55AFB5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55AFB5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55AEB0, 0x55AFB5);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55B04E; continue; }
                pc = 0x55AFBD;
                continue;
            }
            0x55AFBD => {
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = 0xD8F00000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55B04E; continue; }
                pc = 0x55AFCB;
                continue;
            }
            0x55AFCB => {
                fl_a = (((ebx & 0xFF) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x55AFD3; continue; }
                pc = 0x55AFCF;
                continue;
            }
            0x55AFCF => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x55B013; continue; }
                pc = 0x55AFD3;
                continue;
            }
            0x55AFD3 => {
                eax = esp.wrapping_add(0x3B0);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                eax = edi;
                self.m.w32(esp.wrapping_add(0x3C4), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55AFF9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562ef0(&mut r) { self.gen_bt.push(0x55AFF9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55AEB0, 0x55AFF9);
                edx = 0xE;
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B005);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547d80(&mut r) { self.gen_bt.push(0x55B005); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55AEB0, 0x55B005);
                edx = self.m.r32(esp.wrapping_add(0x1C));
                ecx = self.m.r32(esp.wrapping_add(0x18));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B013);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547e70(&mut r) { self.gen_bt.push(0x55B013); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55AEB0, 0x55B013);
                pc = 0x55B013;
                continue;
            }
            0x55B013 => {
                fl_a = (((self.m.r8(esp.wrapping_add(0x13)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x55B04E; continue; }
                pc = 0x55B01A;
                continue;
            }
            0x55B01A => {
                fl_a = (((ebx & 0xFF) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x55B022; continue; }
                pc = 0x55B01E;
                continue;
            }
            0x55B01E => {
                eax = esi;
                pc = 0x55B02B;
                continue;
            }
            0x55B022 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = eax;
                eax = (eax & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                pc = 0x55B02B;
                continue;
            }
            0x55B02B => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55B04E; continue; }
                pc = 0x55B02F;
                continue;
            }
            0x55B02F => {
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                edx = self.m.r32(esp.wrapping_add(0x18));
                self.m.w32(ecx.wrapping_add(0x7380), (edx));
                eax = self.m.r32(esp.wrapping_add(0x1C));
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                let addo = 0xFFE00000;
                eax = eax.wrapping_add(0xFFE00000);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x7384), (eax));
                pc = 0x55B04E;
                continue;
            }
            0x55B04E => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x7B0;
                esp = esp.wrapping_add(0x7B0);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x55b060 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55b060(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55B060, 0);
        let mut pc = 0x55B060u32;
        loop {
            match pc {
            0x55B060 => {
                eax = (eax & !0xFF) | ((1) & 0xFF);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x55b070 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55b070(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55B070, 0);
        let mut pc = 0x55B070u32;
        loop {
            match pc {
            0x55B070 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ecx.wrapping_add(8));
                edx = self.m.r32(ecx.wrapping_sub(4));
                eax = eax.wrapping_mul(0x51C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x4628;
                edx = edx.wrapping_add(0x4628);
                fl_a = edx; fl_b = addo;
                ebx = self.m.r32(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(4));
                ebp = eax.wrapping_add(edx.wrapping_mul(1));
                ebx = ebx.wrapping_mul(0x8E);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 1;
                self.m.w32(esp.wrapping_add(0x10), (ebx));
                pc = 0x55B0A4;
                continue;
            }
            0x55B0A0 => {
                ebx = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x55B0A4;
                continue;
            }
            0x55B0A4 => {
                let addo = edi;
                ebx = ebx.wrapping_add(edi);
                fl_a = ebx; fl_b = addo;
                fl_a = self.m.r32(edx.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0x1FD0)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55B0CA; continue; }
                pc = 0x55B0B0;
                continue;
            }
            0x55B0B0 => {
                fl_a = self.m.r32(edx.wrapping_add(0x2C0C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55B109; continue; }
                pc = 0x55B0B9;
                continue;
            }
            0x55B0B9 => {
                fl_a = self.m.r32(edx.wrapping_add(0x2C28)); fl_b = 0x1E4;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55B0CA; continue; }
                pc = 0x55B0C5;
                continue;
            }
            0x55B0C5 => {
                fl_a = edi; fl_b = 0x28;
                if fl_a != fl_b { pc = 0x55B109; continue; }
                pc = 0x55B0CA;
                continue;
            }
            0x55B0CA => {
                fl_a = self.m.r32(edx.wrapping_add(0x2C28)); fl_b = 0xFFFFFFFE;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55B0FF; continue; }
                pc = 0x55B0D3;
                continue;
            }
            0x55B0D3 => {
                fl_a = edi; fl_b = 0x3B;
                if fl_a != fl_b { pc = 0x55B0FF; continue; }
                pc = 0x55B0D8;
                continue;
            }
            0x55B0D8 => {
                ecx = self.m.r32(ebp.wrapping_sub(4));
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = 1;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55B109; continue; }
                pc = 0x55B0E2;
                continue;
            }
            0x55B0E2 => {
                eax = ebp.wrapping_sub(0x4A0);
                pc = 0x55B0E8;
                continue;
            }
            0x55B0E8 => {
                fl_a = self.m.r32(eax); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55B0F0; continue; }
                pc = 0x55B0ED;
                continue;
            }
            0x55B0ED => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                pc = 0x55B0F0;
                continue;
            }
            0x55B0F0 => {
                let addo = 0x9C;
                eax = eax.wrapping_add(0x9C);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x55B0E8; continue; }
                pc = 0x55B0FA;
                continue;
            }
            0x55B0FA => {
                fl_a = esi; fl_b = 1;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55B109; continue; }
                pc = 0x55B0FF;
                continue;
            }
            0x55B0FF => {
                fl_a = self.m.r32(edx.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0x1EB4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55B119; continue; }
                pc = 0x55B109;
                continue;
            }
            0x55B109 => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = 0x47;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55B0A0; continue; }
                pc = 0x55B111;
                continue;
            }
            0x55B111 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | ((1) & 0xFF);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x55B119 => {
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
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x55b130 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55b130(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55B130, 0);
        let mut pc = 0x55B130u32;
        loop {
            match pc {
            0x55B130 => {
                edx = self.m.r32(ecx.wrapping_sub(4));
                eax = self.m.r32(edx.wrapping_add(0x24));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(eax.wrapping_add(0xD778));
                fl_a = esi; fl_b = 0x33;
                esi = esi.wrapping_sub(0x33);
                fl_a = esi; fl_b = 1;
                if fl_a < fl_b { pc = 0x55B180; continue; }
                pc = 0x55B145;
                continue;
            }
            0x55B145 => {
                fl_a = (((self.m.r8(eax.wrapping_add(0xD971)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if (fl_a as u8 as i8) > (fl_b as u8 as i8) { pc = 0x55B180; continue; }
                pc = 0x55B14E;
                continue;
            }
            0x55B14E => {
                eax = self.m.r32(ecx.wrapping_add(0x18));
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x55B17C; continue; }
                pc = 0x55B155;
                continue;
            }
            0x55B155 => {
                esi = self.m.r32(ecx.wrapping_add(8));
                eax = eax.wrapping_mul(0x9C);
                esi = esi.wrapping_mul(0x51C);
                let addo = edx;
                esi = esi.wrapping_add(edx);
                fl_a = esi; fl_b = addo;
                fl_a = self.m.r32(eax.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x4128)); fl_b = 0;
                if fl_a != fl_b { pc = 0x55B17C; continue; }
                pc = 0x55B170;
                continue;
            }
            0x55B170 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x50)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55B17C; continue; }
                pc = 0x55B176;
                continue;
            }
            0x55B176 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x1C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55B180; continue; }
                pc = 0x55B17C;
                continue;
            }
            0x55B17C => {
                eax = (eax & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x55B180 => {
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

    /// WA 0x55b190 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55b190(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55B190, 0);
        let mut pc = 0x55B190u32;
        loop {
            match pc {
            0x55B190 => {
                eax = self.m.r32(ecx.wrapping_sub(4));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(eax);
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B1A1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55B1A1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B190, 0x55B1A1);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x55B210; continue; }
                pc = 0x55B1A5;
                continue;
            }
            0x55B1A5 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B1B0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55B1B0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B190, 0x55B1B0);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x55B210; continue; }
                pc = 0x55B1B4;
                continue;
            }
            0x55B1B4 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B1BF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55B1BF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B190, 0x55B1BF);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x55B210; continue; }
                pc = 0x55B1C3;
                continue;
            }
            0x55B1C3 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B1CE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55B1CE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B190, 0x55B1CE);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x55B210; continue; }
                pc = 0x55B1D2;
                continue;
            }
            0x55B1D2 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B1DD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55B1DD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B190, 0x55B1DD);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x55B210; continue; }
                pc = 0x55B1E1;
                continue;
            }
            0x55B1E1 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 9; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B1EC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55B1EC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B190, 0x55B1EC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x55B210; continue; }
                pc = 0x55B1F0;
                continue;
            }
            0x55B1F0 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B1FB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55B1FB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B190, 0x55B1FB);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x55B210; continue; }
                pc = 0x55B1FF;
                continue;
            }
            0x55B1FF => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B20A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55B20A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B190, 0x55B20A);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x55B210; continue; }
                pc = 0x55B20E;
                continue;
            }
            0x55B20E => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x55B210 => {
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

    /// WA 0x55b220 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55b220(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55B220, 0);
        let mut pc = 0x55B220u32;
        loop {
            match pc {
            0x55B220 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi.wrapping_add(0x40C));
                fl_a = eax & eax; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x55B271; continue; }
                pc = 0x55B236;
                continue;
            }
            0x55B236 => {
                edi = self.m.r32(esi.wrapping_add(8));
                ebx = self.m.r32(esi.wrapping_add(0x18));
                ecx = 0x14;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B246);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9330(&mut r) { self.gen_bt.push(0x55B246); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B220, 0x55B246);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55B264; continue; }
                pc = 0x55B24A;
                continue;
            }
            0x55B24A => {
                ecx = self.m.r32(ebp.wrapping_add(8));
                self.m.w32(eax, (0x33));
                self.m.w32(eax.wrapping_add(4), (edi));
                self.m.w32(eax.wrapping_add(8), (ebx));
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                ecx = 1;
                self.m.w32(eax.wrapping_add(0x10), (ecx));
                pc = 0x55B264;
                continue;
            }
            0x55B264 => {
                eax = self.m.r32(esi.wrapping_sub(4));
                self.m.w32(eax.wrapping_add(0x7EA4), (1));
                pc = 0x55B271;
                continue;
            }
            0x55B271 => {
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

    /// WorldRootEntity::Constructor 0x55B280 (ECX = world; this, GameInfo): the entity tree
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55b280(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55B280, 0);
        let mut pc = 0x55B280u32;
        loop {
            match pc {
            0x55B280 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x613408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x1C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B2AB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_550e70(&mut r) { self.gen_bt.push(0x55B2AB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B280, 0x55B2AB);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                self.m.w32(esi, (0x669F70));
                self.m.w32(esi.wrapping_add(0x30), (0x669C44));
                self.m.w32(esi.wrapping_add(0x20), (6));
                eax = (self.m.r8(ebp.wrapping_add(0x44C)) as u32);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0xE8), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B2D8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55c920(&mut r) { self.gen_bt.push(0x55B2D8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B280, 0x55B2D8);
                eax = edi.wrapping_add(0x4628);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B2E3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5228d0(&mut r) { self.gen_bt.push(0x55B2E3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B280, 0x55B2E3);
                self.m.w32(esi.wrapping_add(0x108), (eax));
                self.m.w32(edi.wrapping_add(0x7234), (eax));
                eax = 1;
                self.m.w32(esi.wrapping_add(0x140), (eax));
                self.m.w32(esi.wrapping_add(0x14C), (eax));
                self.m.w32(esi.wrapping_add(0x12C), (ebx));
                self.m.w32(esi.wrapping_add(0x130), (ebx));
                self.m.w32(esi.wrapping_add(0x134), (ebx));
                self.m.w32(esi.wrapping_add(0x138), (ebx));
                self.m.w32(esi.wrapping_add(0x13C), (ebx));
                self.m.w32(esi.wrapping_add(0x1DC), (ebx));
                self.m.w32(esi.wrapping_add(0x1E0), (ebx));
                self.m.w32(esi.wrapping_add(0x144), (ebx));
                self.m.w32(esi.wrapping_add(0x148), (ebx));
                self.m.w32(esi.wrapping_add(0x150), (ebx));
                self.m.w32(esi.wrapping_add(0x168), (ebx));
                self.m.w32(esi.wrapping_add(0x170), (ebx));
                self.m.w32(esi.wrapping_add(0x174), (ebx));
                self.m.w32(esi.wrapping_add(0x178), (ebx));
                self.m.w32(esi.wrapping_add(0x18C), (ebx));
                self.m.w32(esi.wrapping_add(0x188), (ebx));
                self.m.w32(esi.wrapping_add(0x2D4), (ebx));
                self.m.w32(esi.wrapping_add(0x2D8), (ebx));
                self.m.w32(esi.wrapping_add(0x154), (ebx));
                self.m.w32(esi.wrapping_add(0x158), (ebx));
                self.m.w32(esi.wrapping_add(0x15C), (ebx));
                self.m.w32(esi.wrapping_add(0x164), (ebx));
                self.m.w32(esi.wrapping_add(0x1A0), (ebx));
                self.m.w32(esi.wrapping_add(0x160), (ebx));
                self.m.w32(esi.wrapping_add(0x1F4), (ebx));
                self.m.w32(esi.wrapping_add(0xDC), (ebx));
                self.m.w32(esi.wrapping_add(0xE0), (ebx));
                eax = (self.m.r16(edi.wrapping_add(0x45EC)) as u32);
                edx = 0;
                fl_a = 0; fl_b = 0;
                ecx = 0x2328;
                { let n = ((edx as u64) << 32) | eax as u64; let d = ecx as u64; if d == 0 { return Err(Gap::Insn(0x55B3B0)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                ecx = 1;
                self.m.w32(esi.wrapping_add(0x1D0), (ebx));
                self.m.w32(esi.wrapping_add(0x19C), (ecx));
                self.m.w32(esi.wrapping_add(0x1A4), (ebx));
                self.m.w32(esi.wrapping_add(0x1A8), (ebx));
                self.m.w32(esi.wrapping_add(0x1AC), (ebx));
                self.m.w32(esi.wrapping_add(0x1B0), (ebx));
                self.m.w32(esi.wrapping_add(0x1B4), (ebx));
                self.m.w32(esi.wrapping_add(0x1B8), (ebx));
                self.m.w32(esi.wrapping_add(0x1BC), (ebx));
                self.m.w32(esi.wrapping_add(0x1C0), (ebx));
                self.m.w32(esi.wrapping_add(0x1C4), (ebx));
                self.m.w32(esi.wrapping_add(0x1C8), (ebx));
                self.m.w32(esi.wrapping_add(0x1CC), (ebx));
                self.m.w32(esi.wrapping_add(0x1D4), (ebx));
                self.m.w32(esi.wrapping_add(0x1D8), (ebx));
                edx = !edx;
                self.m.w32(esi.wrapping_add(0xE4), (edx));
                edx = self.m.r32(edi.wrapping_add(0x24));
                eax = (self.m.r16(edx.wrapping_add(0xD930)) as u32);
                eax = eax.wrapping_mul(0x3E8);
                fl_a = eax; fl_b = ebx;
                self.m.w32(esi.wrapping_add(0x184), (eax));
                if fl_a != fl_b { pc = 0x55B444; continue; }
                pc = 0x55B433;
                continue;
            }
            0x55B433 => {
                eax = self.m.r32(edi.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD941)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x55B444; continue; }
                pc = 0x55B43E;
                continue;
            }
            0x55B43E => {
                self.m.w32(esi.wrapping_add(0x154), (ecx));
                pc = 0x55B444;
                continue;
            }
            0x55B444 => {
                self.m.w32(esi.wrapping_add(0x190), (ebx));
                self.m.w32(esi.wrapping_add(0x194), (ebx));
                self.m.w32(esi.wrapping_add(0x198), (ebx));
                self.m.w32(esi.wrapping_add(0x1F8), (ebx));
                self.m.w32(esi.wrapping_add(0x1FC), (ebx));
                self.m.w32(esi.wrapping_add(0x200), (ebx));
                self.m.w32(esi.wrapping_add(0x204), (ebx));
                self.m.w32(esi.wrapping_add(0x208), (ecx));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(0x5EC), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B480);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55b850(&mut r) { self.gen_bt.push(0x55B480); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B280, 0x55B480);
                eax = (eax & !0xFF) | (((self.m.r8(ebp.wrapping_add(0xDAA4)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x55B4CB; continue; }
                pc = 0x55B48A;
                continue;
            }
            0x55B48A => {
                ecx = self.m.r32(edi.wrapping_add(0x14));
                fl_a = ecx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x55B4CB; continue; }
                pc = 0x55B491;
                continue;
            }
            0x55B491 => {
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x10));
                eax = (eax & 0xFF);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0xDA64;
                ebp = ebp.wrapping_add(0xDA64);
                fl_a = ebp; fl_b = addo;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B4A3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55B4A3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B280, 0x55B4A3);
                eax = self.m.r32(edi.wrapping_add(0x24));
                edx = self.m.r32(eax.wrapping_add(0xDAA8));
                ecx = self.m.r32(edi.wrapping_add(0x14));
                ebx = self.m.r32(ecx);
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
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
                edx = self.m.r32(ebx.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B4CB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55B4CB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B280, 0x55B4CB);
                pc = 0x55B4CB;
                continue;
            }
            0x55B4CB => {
                self.m.w32(esi.wrapping_add(0x2DC), (4));
                eax = self.m.r32(edi.wrapping_add(0x24));
                ecx = self.m.r32(eax.wrapping_add(0xEF3C));
                edi = ecx.wrapping_sub(1);
                fl_a = edi; fl_b = 0x63;
                if fl_a > fl_b { pc = 0x55B4FE; continue; }
                pc = 0x55B4E6;
                continue;
            }
            0x55B4E6 => {
                eax = 0x64;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x55B4EC)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = edx & edx; fl_b = 0;
                if fl_a != 0 { pc = 0x55B4FE; continue; }
                pc = 0x55B4F2;
                continue;
            }
            0x55B4F2 => {
                self.m.w32(esi.wrapping_add(0x2DC), (2));
                pc = 0x55B51C;
                continue;
            }
            0x55B4FE => {
                fl_a = edi; fl_b = 0x3E7;
                if fl_a > fl_b { pc = 0x55B51C; continue; }
                pc = 0x55B506;
                continue;
            }
            0x55B506 => {
                eax = 0x3E8;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x55B50C)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = edx & edx; fl_b = 0;
                if fl_a != 0 { pc = 0x55B51C; continue; }
                pc = 0x55B512;
                continue;
            }
            0x55B512 => {
                self.m.w32(esi.wrapping_add(0x2DC), (3));
                pc = 0x55B51C;
                continue;
            }
            0x55B51C => {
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
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x55b540 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55b540(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55B540, 0);
        let mut pc = 0x55B540u32;
        loop {
            match pc {
            0x55B540 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B548);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55b620(&mut r) { self.gen_bt.push(0x55B548); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B540, 0x55B548);
                fl_a = (((self.m.r8(esp.wrapping_add(8)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x55B558; continue; }
                pc = 0x55B54F;
                continue;
            }
            0x55B54F => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B555);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x55B555); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B540, 0x55B555);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x55B558;
                continue;
            }
            0x55B558 => {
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

    /// WA 0x55b560 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55b560(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55B560, 0);
        let mut pc = 0x55B560u32;
        loop {
            match pc {
            0x55B560 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x613408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x18));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B584);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5510b0(&mut r) { self.gen_bt.push(0x55B584); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B560, 0x55B584);
                self.m.w32(esp.wrapping_add(0x14), (0));
                self.m.w32(esi, (0x669F70));
                self.m.w32(esi.wrapping_add(0x30), (0x669C44));
                eax = self.m.r32(edi.wrapping_add(0xC));
                ecx = self.m.r32(edi);
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                { let v = 0x138; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esi.wrapping_add(0xDC);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(0xC), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B5BB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x55B5BB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B560, 0x55B5BB);
                let addo = 0x138;
                { let v = (self.m.r32(edi.wrapping_add(0xC)).wrapping_add(0x138)); self.m.w32(edi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(edi.wrapping_add(0xC)); fl_b = addo;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B5CB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55b850(&mut r) { self.gen_bt.push(0x55B5CB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B560, 0x55B5CB);
                ecx = self.m.r32(esp.wrapping_add(0xC));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
                esi = self.m.r32(esp);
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

    /// WA 0x55b5e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55b5e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55B5E0, 0);
        let mut pc = 0x55B5E0u32;
        loop {
            match pc {
            0x55B5E0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B5EE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_551190(&mut r) { self.gen_bt.push(0x55B5EE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B5E0, 0x55B5EE);
                eax = self.m.r32(esi);
                ecx = self.m.r32(esi.wrapping_add(0xC));
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)), (6) as u8);
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0xC));
                let addo = 0xDC;
                edi = edi.wrapping_add(0xDC);
                fl_a = edi; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x138;
                self.m.w32(esi.wrapping_add(8), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B612);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x55B612); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B5E0, 0x55B612);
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

    /// WA 0x55b620 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55b620(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55B620, 0);
        let mut pc = 0x55B620u32;
        loop {
            match pc {
            0x55B620 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B658; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ecx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(8), (ebx));
                self.m.w32(ebx, (0x669F70));
                self.m.w32(ebx.wrapping_add(0x30), (0x669C44));
                self.m.w32(esp.wrapping_add(0x14), (0));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x7EF8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x55B810; continue; }
                pc = 0x55B663;
                continue;
            }
            0x55B663 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebx.wrapping_add(0x214));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x55B697; continue; }
                pc = 0x55B66E;
                continue;
            }
            0x55B66E => {
                ecx = self.m.r32(esi.wrapping_add(0xC));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x55B67E; continue; }
                pc = 0x55B675;
                continue;
            }
            0x55B675 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B67E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55B67E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B620, 0x55B67E);
                pc = 0x55B67E;
                continue;
            }
            0x55B67E => {
                ecx = self.m.r32(esi.wrapping_add(0x10));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x55B68E; continue; }
                pc = 0x55B685;
                continue;
            }
            0x55B685 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B68E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55B68E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B620, 0x55B68E);
                pc = 0x55B68E;
                continue;
            }
            0x55B68E => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B694);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x55B694); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B620, 0x55B694);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x55B697;
                continue;
            }
            0x55B697 => {
                esi = self.m.r32(ebx.wrapping_add(0x218));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x55B6CA; continue; }
                pc = 0x55B6A1;
                continue;
            }
            0x55B6A1 => {
                ecx = self.m.r32(esi.wrapping_add(0xC));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x55B6B1; continue; }
                pc = 0x55B6A8;
                continue;
            }
            0x55B6A8 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B6B1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55B6B1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B620, 0x55B6B1);
                pc = 0x55B6B1;
                continue;
            }
            0x55B6B1 => {
                ecx = self.m.r32(esi.wrapping_add(0x10));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x55B6C1; continue; }
                pc = 0x55B6B8;
                continue;
            }
            0x55B6B8 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B6C1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55B6C1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B620, 0x55B6C1);
                pc = 0x55B6C1;
                continue;
            }
            0x55B6C1 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B6C7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x55B6C7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B620, 0x55B6C7);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x55B6CA;
                continue;
            }
            0x55B6CA => {
                esi = self.m.r32(ebx.wrapping_add(0x21C));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x55B6FD; continue; }
                pc = 0x55B6D4;
                continue;
            }
            0x55B6D4 => {
                ecx = self.m.r32(esi.wrapping_add(0xC));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x55B6E4; continue; }
                pc = 0x55B6DB;
                continue;
            }
            0x55B6DB => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B6E4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55B6E4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B620, 0x55B6E4);
                pc = 0x55B6E4;
                continue;
            }
            0x55B6E4 => {
                ecx = self.m.r32(esi.wrapping_add(0x10));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x55B6F4; continue; }
                pc = 0x55B6EB;
                continue;
            }
            0x55B6EB => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B6F4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55B6F4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B620, 0x55B6F4);
                pc = 0x55B6F4;
                continue;
            }
            0x55B6F4 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B6FA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x55B6FA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B620, 0x55B6FA);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x55B6FD;
                continue;
            }
            0x55B6FD => {
                esi = self.m.r32(ebx.wrapping_add(0x220));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x55B730; continue; }
                pc = 0x55B707;
                continue;
            }
            0x55B707 => {
                ecx = self.m.r32(esi.wrapping_add(0xC));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x55B717; continue; }
                pc = 0x55B70E;
                continue;
            }
            0x55B70E => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B717);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55B717); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B620, 0x55B717);
                pc = 0x55B717;
                continue;
            }
            0x55B717 => {
                ecx = self.m.r32(esi.wrapping_add(0x10));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x55B727; continue; }
                pc = 0x55B71E;
                continue;
            }
            0x55B71E => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B727);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55B727); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B620, 0x55B727);
                pc = 0x55B727;
                continue;
            }
            0x55B727 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B72D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x55B72D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B620, 0x55B72D);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x55B730;
                continue;
            }
            0x55B730 => {
                esi = self.m.r32(ebx.wrapping_add(0x224));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x55B763; continue; }
                pc = 0x55B73A;
                continue;
            }
            0x55B73A => {
                ecx = self.m.r32(esi.wrapping_add(0xC));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x55B74A; continue; }
                pc = 0x55B741;
                continue;
            }
            0x55B741 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B74A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55B74A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B620, 0x55B74A);
                pc = 0x55B74A;
                continue;
            }
            0x55B74A => {
                ecx = self.m.r32(esi.wrapping_add(0x10));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x55B75A; continue; }
                pc = 0x55B751;
                continue;
            }
            0x55B751 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B75A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55B75A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B620, 0x55B75A);
                pc = 0x55B75A;
                continue;
            }
            0x55B75A => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B760);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x55B760); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B620, 0x55B760);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x55B763;
                continue;
            }
            0x55B763 => {
                ecx = self.m.r32(ebx.wrapping_add(0x234));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x55B776; continue; }
                pc = 0x55B76D;
                continue;
            }
            0x55B76D => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B776);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55B776); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B620, 0x55B776);
                pc = 0x55B776;
                continue;
            }
            0x55B776 => {
                esi = self.m.r32(ebx.wrapping_add(0x228));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x55B7A9; continue; }
                pc = 0x55B780;
                continue;
            }
            0x55B780 => {
                ecx = self.m.r32(esi.wrapping_add(0xC));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x55B790; continue; }
                pc = 0x55B787;
                continue;
            }
            0x55B787 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B790);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55B790); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B620, 0x55B790);
                pc = 0x55B790;
                continue;
            }
            0x55B790 => {
                ecx = self.m.r32(esi.wrapping_add(0x10));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x55B7A0; continue; }
                pc = 0x55B797;
                continue;
            }
            0x55B797 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B7A0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55B7A0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B620, 0x55B7A0);
                pc = 0x55B7A0;
                continue;
            }
            0x55B7A0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B7A6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x55B7A6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B620, 0x55B7A6);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x55B7A9;
                continue;
            }
            0x55B7A9 => {
                esi = self.m.r32(ebx.wrapping_add(0x22C));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x55B7DC; continue; }
                pc = 0x55B7B3;
                continue;
            }
            0x55B7B3 => {
                ecx = self.m.r32(esi.wrapping_add(0xC));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x55B7C3; continue; }
                pc = 0x55B7BA;
                continue;
            }
            0x55B7BA => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B7C3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55B7C3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B620, 0x55B7C3);
                pc = 0x55B7C3;
                continue;
            }
            0x55B7C3 => {
                ecx = self.m.r32(esi.wrapping_add(0x10));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x55B7D3; continue; }
                pc = 0x55B7CA;
                continue;
            }
            0x55B7CA => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B7D3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55B7D3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B620, 0x55B7D3);
                pc = 0x55B7D3;
                continue;
            }
            0x55B7D3 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B7D9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x55B7D9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B620, 0x55B7D9);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x55B7DC;
                continue;
            }
            0x55B7DC => {
                esi = self.m.r32(ebx.wrapping_add(0x230));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x55B80F; continue; }
                pc = 0x55B7E6;
                continue;
            }
            0x55B7E6 => {
                ecx = self.m.r32(esi.wrapping_add(0xC));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x55B7F6; continue; }
                pc = 0x55B7ED;
                continue;
            }
            0x55B7ED => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B7F6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55B7F6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B620, 0x55B7F6);
                pc = 0x55B7F6;
                continue;
            }
            0x55B7F6 => {
                ecx = self.m.r32(esi.wrapping_add(0x10));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x55B806; continue; }
                pc = 0x55B7FD;
                continue;
            }
            0x55B7FD => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B806);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55B806); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B620, 0x55B806);
                pc = 0x55B806;
                continue;
            }
            0x55B806 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B80C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x55B80C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B620, 0x55B80C);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x55B80F;
                continue;
            }
            0x55B80F => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x55B810;
                continue;
            }
            0x55B810 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                edi = ebx.wrapping_add(0x2CC);
                let addo = 0x7718;
                eax = eax.wrapping_add(0x7718);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B823);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_526000(&mut r) { self.gen_bt.push(0x55B823); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B620, 0x55B823);
                ecx = ebx;
                self.m.w32(esp.wrapping_add(0x14), (0xFFFFFFFF));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B832);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_551210(&mut r) { self.gen_bt.push(0x55B832); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B620, 0x55B832);
                ecx = self.m.r32(esp.wrapping_add(0xC));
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

    /// WA 0x55b850 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55b850(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55B850, 0);
        let mut pc = 0x55B850u32;
        loop {
            match pc {
            0x55B850 => {
                eax = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60A6D8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x14));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x7EF8)); fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x55BB14; continue; }
                pc = 0x55B87C;
                continue;
            }
            0x55B87C => {
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B883);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x55B883); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B850, 0x55B883);
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B88F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x55B88F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B850, 0x55B88F);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x1C), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (0));
                if fl_a == 0 { pc = 0x55B8B9; continue; }
                pc = 0x55B8A2;
                continue;
            }
            0x55B8A2 => {
                ecx = 8;
                { let v = 0x38; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx.wrapping_add(0x22);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B8B1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x55B8B1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B850, 0x55B8B1);
                self.m.w32(esi, (0x664144));
                pc = 0x55B8BB;
                continue;
            }
            0x55B8B9 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x55B8BB;
                continue;
            }
            0x55B8BB => {
                edi = edi | 0xFFFFFFFF;
                fl_a = edi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (edi));
                { let v = 0x158; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebx.wrapping_add(0x234), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B8D2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x55B8D2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B850, 0x55B8D2);
                { let v = 0x138; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B8E1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x55B8E1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B850, 0x55B8E1);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x1C), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (1));
                if fl_a == 0 { pc = 0x55B906; continue; }
                pc = 0x55B8F4;
                continue;
            }
            0x55B8F4 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(4));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xB; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B904);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4faf00(&mut r) { self.gen_bt.push(0x55B904); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B850, 0x55B904);
                pc = 0x55B908;
                continue;
            }
            0x55B906 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x55B908;
                continue;
            }
            0x55B908 => {
                self.m.w32(esp.wrapping_add(0x14), (edi));
                { let v = 0x158; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebx.wrapping_add(0x214), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B91C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x55B91C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B850, 0x55B91C);
                { let v = 0x138; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B92B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x55B92B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B850, 0x55B92B);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x1C), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (2));
                if fl_a == 0 { pc = 0x55B950; continue; }
                pc = 0x55B93E;
                continue;
            }
            0x55B93E => {
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(edx.wrapping_add(4));
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B94E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4faf00(&mut r) { self.gen_bt.push(0x55B94E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B850, 0x55B94E);
                pc = 0x55B952;
                continue;
            }
            0x55B950 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x55B952;
                continue;
            }
            0x55B952 => {
                self.m.w32(esp.wrapping_add(0x14), (edi));
                { let v = 0x158; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebx.wrapping_add(0x218), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B966);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x55B966); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B850, 0x55B966);
                { let v = 0x138; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B975);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x55B975); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B850, 0x55B975);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x1C), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (3));
                if fl_a == 0 { pc = 0x55B99A; continue; }
                pc = 0x55B988;
                continue;
            }
            0x55B988 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(4));
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B998);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4faf00(&mut r) { self.gen_bt.push(0x55B998); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B850, 0x55B998);
                pc = 0x55B99C;
                continue;
            }
            0x55B99A => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x55B99C;
                continue;
            }
            0x55B99C => {
                self.m.w32(esp.wrapping_add(0x14), (edi));
                { let v = 0x158; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebx.wrapping_add(0x21C), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B9B0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x55B9B0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B850, 0x55B9B0);
                { let v = 0x138; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B9BF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x55B9BF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B850, 0x55B9BF);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x1C), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (4));
                if fl_a == 0 { pc = 0x55B9E4; continue; }
                pc = 0x55B9D2;
                continue;
            }
            0x55B9D2 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(4));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B9E2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4faf00(&mut r) { self.gen_bt.push(0x55B9E2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B850, 0x55B9E2);
                pc = 0x55B9E6;
                continue;
            }
            0x55B9E4 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x55B9E6;
                continue;
            }
            0x55B9E6 => {
                self.m.w32(esp.wrapping_add(0x14), (edi));
                { let v = 0x158; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebx.wrapping_add(0x220), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55B9FA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x55B9FA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B850, 0x55B9FA);
                { let v = 0x138; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55BA09);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x55BA09); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B850, 0x55BA09);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x1C), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (5));
                if fl_a == 0 { pc = 0x55BA2E; continue; }
                pc = 0x55BA1C;
                continue;
            }
            0x55BA1C => {
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(edx.wrapping_add(4));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55BA2C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4faf00(&mut r) { self.gen_bt.push(0x55BA2C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B850, 0x55BA2C);
                pc = 0x55BA30;
                continue;
            }
            0x55BA2E => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x55BA30;
                continue;
            }
            0x55BA30 => {
                self.m.w32(esp.wrapping_add(0x14), (edi));
                { let v = 0x158; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebx.wrapping_add(0x224), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55BA44);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x55BA44); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B850, 0x55BA44);
                { let v = 0x138; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55BA53);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x55BA53); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B850, 0x55BA53);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x1C), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (6));
                if fl_a == 0 { pc = 0x55BA78; continue; }
                pc = 0x55BA66;
                continue;
            }
            0x55BA66 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(4));
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55BA76);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4faf00(&mut r) { self.gen_bt.push(0x55BA76); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B850, 0x55BA76);
                pc = 0x55BA7A;
                continue;
            }
            0x55BA78 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x55BA7A;
                continue;
            }
            0x55BA7A => {
                self.m.w32(esp.wrapping_add(0x14), (edi));
                { let v = 0x158; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebx.wrapping_add(0x228), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55BA8E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x55BA8E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B850, 0x55BA8E);
                { let v = 0x138; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55BA9D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x55BA9D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B850, 0x55BA9D);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x1C), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (7));
                if fl_a == 0 { pc = 0x55BAC2; continue; }
                pc = 0x55BAB0;
                continue;
            }
            0x55BAB0 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(4));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xB; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55BAC0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4faf00(&mut r) { self.gen_bt.push(0x55BAC0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B850, 0x55BAC0);
                pc = 0x55BAC4;
                continue;
            }
            0x55BAC2 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x55BAC4;
                continue;
            }
            0x55BAC4 => {
                self.m.w32(esp.wrapping_add(0x14), (edi));
                { let v = 0x158; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebx.wrapping_add(0x22C), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55BAD8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x55BAD8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B850, 0x55BAD8);
                { let v = 0x138; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55BAE7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x55BAE7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B850, 0x55BAE7);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x1C), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (8));
                if fl_a == 0 { pc = 0x55BB0C; continue; }
                pc = 0x55BAFA;
                continue;
            }
            0x55BAFA => {
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(edx.wrapping_add(4));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55BB0A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4faf00(&mut r) { self.gen_bt.push(0x55BB0A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B850, 0x55BB0A);
                pc = 0x55BB0E;
                continue;
            }
            0x55BB0C => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x55BB0E;
                continue;
            }
            0x55BB0E => {
                self.m.w32(ebx.wrapping_add(0x230), (eax));
                pc = 0x55BB14;
                continue;
            }
            0x55BB14 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x7718;
                ecx = ecx.wrapping_add(0x7718);
                fl_a = ecx; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55BB24);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_525f50(&mut r) { self.gen_bt.push(0x55BB24); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55B850, 0x55BB24);
                ecx = self.m.r32(esp.wrapping_add(0xC));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebx.wrapping_add(0x2CC), (eax));
                self.m.w32(ebx.wrapping_add(0x2D0), (0));
                esi = self.m.r32(esp);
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

    /// WA 0x55bb50 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55bb50(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55BB50, 0);
        let mut pc = 0x55BB50u32;
        loop {
            match pc {
            0x55BB50 => {
                edx = self.m.r32(ecx.wrapping_add(0x2C));
                fl_a = esp; fl_b = 0x408;
                esp = esp.wrapping_sub(0x408);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x414));
                eax = ebp;
                eax = eax.wrapping_mul(0x51C);
                fl_a = self.m.r32(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x4618)); fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x55BC0C; continue; }
                pc = 0x55BB7A;
                continue;
            }
            0x55BB7A => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x4618)); fl_b = edi;
                if fl_a != fl_b { pc = 0x55BBAD; continue; }
                pc = 0x55BB85;
                continue;
            }
            0x55BB85 => {
                ebx = self.m.r32(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x4624));
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x55BBAD; continue; }
                pc = 0x55BB90;
                continue;
            }
            0x55BB90 => {
                esi = eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x4188);
                pc = 0x55BBA0;
                continue;
            }
            0x55BBA0 => {
                let addo = self.m.r32(esi);
                edi = edi.wrapping_add(self.m.r32(esi));
                fl_a = edi; fl_b = addo;
                let addo = 0x9C;
                esi = esi.wrapping_add(0x9C);
                fl_a = esi; fl_b = addo;
                fl_a = ebx; fl_b = 1;
                ebx = ebx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x55BBA0; continue; }
                pc = 0x55BBAD;
                continue;
            }
            0x55BBAD => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x4618)); fl_b = esi;
                if fl_a != fl_b { pc = 0x55BBDC; continue; }
                pc = 0x55BBB8;
                continue;
            }
            0x55BBB8 => {
                ebx = self.m.r32(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x4624));
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x55BBDC; continue; }
                pc = 0x55BBC3;
                continue;
            }
            0x55BBC3 => {
                eax = eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x4180);
                edx = ebx;
                pc = 0x55BBD0;
                continue;
            }
            0x55BBD0 => {
                let addo = self.m.r32(eax);
                esi = esi.wrapping_add(self.m.r32(eax));
                fl_a = esi; fl_b = addo;
                let addo = 0x9C;
                eax = eax.wrapping_add(0x9C);
                fl_a = eax; fl_b = addo;
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x55BBD0; continue; }
                pc = 0x55BBDC;
                continue;
            }
            0x55BBDC => {
                fl_a = edi; fl_b = esi;
                edi = edi.wrapping_sub(esi);
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x55BC0C; continue; }
                pc = 0x55BBE2;
                continue;
            }
            0x55BBE2 => {
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(8));
                edx = esp.wrapping_add(0x10);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x2B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x20), (ebp));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55BBFA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55BBFA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55BB50, 0x55BBFA);
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x408;
                esp = esp.wrapping_add(0x408);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x55BC0C => {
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
                let addo = 0x408;
                esp = esp.wrapping_add(0x408);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x55bc20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55bc20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55BC20, 0);
        let mut pc = 0x55BC20u32;
        loop {
            match pc {
            0x55BC20 => {
                ecx = self.m.r32(esi.wrapping_add(0x12C));
                eax = ecx;
                eax = eax.wrapping_mul(0x51C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(edi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4620));
                ebx = edx;
                ebx = ebx.wrapping_mul(0x9C);
                let addo = edi;
                ebx = ebx.wrapping_add(edi);
                fl_a = ebx; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x130), (edx));
                fl_a = self.m.r32(ebx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4090)); fl_b = 0x64;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == fl_b { pc = 0x55BC7E; continue; }
                pc = 0x55BC56;
                continue;
            }
            0x55BC56 => {
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 2;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55BC66);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x55BC66); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55BC20, 0x55BC66);
                ecx = self.m.r32(eax.wrapping_add(0x84));
                self.m.w32(esi.wrapping_add(0x1EC), (ecx));
                edx = self.m.r32(eax.wrapping_add(0x88));
                self.m.w32(esi.wrapping_add(0x1F0), (edx));
                pc = 0x55BC7E;
                continue;
            }
            0x55BC7E => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x55bc80 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55bc80(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55BC80, 0);
        let mut pc = 0x55BC80u32;
        loop {
            match pc {
            0x55BC80 => {
                fl_a = esp; fl_b = 0x414;
                esp = esp.wrapping_sub(0x414);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x420));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x420));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(0x2C));
                eax = self.m.r32(esi.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD77E)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x55BCC0; continue; }
                pc = 0x55BCA7;
                continue;
            }
            0x55BCA7 => {
                ecx = (((self.m.r16(eax.wrapping_add(0xD77C)) as u32) as u16 as i16 as i32) as u32);
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                eax = 0x5D9F7391;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (7 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (7 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                pc = 0x55BD87;
                continue;
            }
            0x55BCC0 => {
                ecx = esi;
                edi = self.m.r32(ecx.wrapping_add(0x77C0));
                ecx = self.m.r32(ecx.wrapping_add(0x24));
                eax = edi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = (self.m.r8(ecx.wrapping_add(0xD9A6)) as u32);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_c = (((ebx as i32) >> (16 - 1)) as u32) & 1;
                ebx = (((ebx as i32) >> (0x10 & 31)) as u32);
                fl_a = ebx; fl_b = 0;
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                eax = eax.wrapping_mul(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = edi as i32 as i64; if d == 0 { return Err(Gap::Insn(0x55BCE2)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                self.m.w32(esp.wrapping_add(0x14), (0xA));
                edi = eax;
                pc = 0x55BCF0;
                continue;
            }
            0x55BCF0 => {
                eax = self.m.r32(esi.wrapping_add(0x5CC));
                let addo = self.m.r32(esi.wrapping_add(0x45EC));
                eax = eax.wrapping_add(self.m.r32(esi.wrapping_add(0x45EC)));
                fl_a = eax; fl_b = addo;
                edx = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x45EC), (eax));
                eax = (eax & 0xFF);
                ecx = 0x15;
                { let n = ((edx as u64) << 32) | eax as u64; let d = ecx as u64; if d == 0 { return Err(Gap::Insn(0x55BD17)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                eax = edx.wrapping_add(edi.wrapping_mul(1)).wrapping_sub(0xA);
                fl_a = eax; fl_b = 0xFFFFFFF6;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x55BD27; continue; }
                pc = 0x55BD22;
                continue;
            }
            0x55BD22 => {
                eax = ecx.wrapping_sub(0x1F);
                pc = 0x55BD31;
                continue;
            }
            0x55BD27 => {
                fl_a = eax; fl_b = 0xA;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55BD31; continue; }
                pc = 0x55BD2C;
                continue;
            }
            0x55BD2C => {
                eax = 0xA;
                pc = 0x55BD31;
                continue;
            }
            0x55BD31 => {
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                ecx = eax;
                eax = 0xEA0EA0EB;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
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
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x14)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x14), v); }
                if fl_a == fl_b { pc = 0x55BD6D; continue; }
                pc = 0x55BD50;
                continue;
            }
            0x55BD50 => {
                esi = self.m.r32(ebp.wrapping_add(0x2C));
                edx = self.m.r32(esi.wrapping_add(0x528));
                eax = ecx;
                fl_a = eax; fl_b = self.m.r32(edx.wrapping_add(0x230));
                eax = eax.wrapping_sub(self.m.r32(edx.wrapping_add(0x230)));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0xCCC;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55BCF0; continue; }
                pc = 0x55BD6D;
                continue;
            }
            0x55BD6D => {
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                edx = self.m.r32(eax.wrapping_add(0x24));
                edx = (((self.m.r16(edx.wrapping_add(0xD77C)) as u32) as u16 as i16 as i32) as u32);
                edx = edx.wrapping_mul(ecx);
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (5 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (5 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                pc = 0x55BD87;
                continue;
            }
            0x55BD87 => {
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x14);
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55BD9D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x55BD9D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55BC80, 0x55BD9D);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55BDB7; continue; }
                pc = 0x55BDA1;
                continue;
            }
            0x55BDA1 => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x54; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55BDB7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55BDB7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55BC80, 0x55BDB7);
                pc = 0x55BDB7;
                continue;
            }
            0x55BDB7 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x414;
                esp = esp.wrapping_add(0x414);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x55bdd0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_55bdd0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x55BDD0, 0);
        let mut pc = 0x55BDD0u32;
        loop {
            match pc {
            0x55BDD0 => {
                fl_a = esp; fl_b = 0x7B0;
                esp = esp.wrapping_sub(0x7B0);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x7BC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x140)); fl_b = ebx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x55BE05; continue; }
                pc = 0x55BDED;
                continue;
            }
            0x55BDED => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                let addo = 0x4628;
                eax = eax.wrapping_add(0x4628);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55BDFA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5228d0(&mut r) { self.gen_bt.push(0x55BDFA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55BDD0, 0x55BDFA);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x55BE05; continue; }
                pc = 0x55BDFE;
                continue;
            }
            0x55BDFE => {
                self.m.w8(esp.wrapping_add(0x17), (1) as u8);
                pc = 0x55BE1B;
                continue;
            }
            0x55BE05 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                let addo = 1;
                { let v = (self.m.r32(eax.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(0x7ED4)).wrapping_add(1)); self.m.w32(eax.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(0x7ED4), v); }
                fl_a = self.m.r32(eax.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(0x7ED4)); fl_b = addo;
                eax = eax.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(0x7ED4);
                self.m.w8(esp.wrapping_add(0x17), ((ebx & 0xFF)) as u8);
                pc = 0x55BE1B;
                continue;
            }
            0x55BE1B => {
                edi = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(edi.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xEF38)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x55BF06; continue; }
                pc = 0x55BE2D;
                continue;
            }
            0x55BE2D => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55BE32);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f100(&mut r) { self.gen_bt.push(0x55BE32); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55BDD0, 0x55BE32);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                ecx = self.m.r32(eax.wrapping_add(0xEF38));
                { let v = 0x664488; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x64946C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55BE4A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55BE4A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55BDD0, 0x55BE4A);
                edi = self.m.r32(esi.wrapping_add(0x2C));
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55BE57);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f190(&mut r) { self.gen_bt.push(0x55BE57); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55BDD0, 0x55BE57);
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(esp.wrapping_add(0x17)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                edx = (edx & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x724);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55BE6D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x55BE6D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55BDD0, 0x55BE6D);
                fl_a = (((self.m.r8(0x6B39C2) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                ecx = self.m.r32(edx.wrapping_add(0xEF38));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                { let v = 0x6644A4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x55BE97; continue; }
                pc = 0x55BE8B;
                continue;
            }
            0x55BE8B => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x64946C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55BE92);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55BE92); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55BDD0, 0x55BE92);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x55BF06;
                continue;
            }
            0x55BE97 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x3FFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55BEA8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d12f1(&mut r) { self.gen_bt.push(0x55BEA8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55BDD0, 0x55BEA8);
                edi = self.m.r32(0x7A0ED8);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                fl_a = edi; fl_b = ebx;
                if fl_a != fl_b { pc = 0x55BEC8; continue; }
                pc = 0x55BEB5;
                continue;
            }
            0x55BEB5 => {
                let tgt = self.m.r32(0x61A2EC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55BEBB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55BEBB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55BDD0, 0x55BEBB);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55BEC0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_592280(&mut r) { self.gen_bt.push(0x55BEC0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55BDD0, 0x55BEC0);
                edi = eax;
                self.m.w32(0x7A0ED8, (edi));
                pc = 0x55BEC8;
                continue;
            }
            0x55BEC8 => {
                fl_a = (((self.m.r8(0x779428) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                ecx = 0x779428;
                if fl_a == fl_b { pc = 0x55BEF3; continue; }
                pc = 0x55BED5;
                continue;
            }
            0x55BED5 => {
                pc = 0x55BEE0;
                continue;
            }
            0x55BEE0 => {
                eax = (self.m.r8(ecx) as u32);
                edx = (edx & !0xFF) | (((self.m.r8(eax.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x100)) as u32)) & 0xFF);
                self.m.w8(ecx, ((edx & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x55BEE0; continue; }
                pc = 0x55BEF3;
                continue;
            }
            0x55BEF3 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x649468);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55BF03);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55BF03); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55BDD0, 0x55BF03);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x55BF06;
                continue;
            }
            0x55BF06 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edi = self.m.r32(ecx.wrapping_add(0x1C));
                fl_a = edi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x55BF1E; continue; }
                pc = 0x55BF10;
                continue;
            }
            0x55BF10 => {
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55BF17);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53e380(&mut r) { self.gen_bt.push(0x55BF17); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55BDD0, 0x55BF17);
                self.m.w32(edi.wrapping_add(0x1C), (0x64));
                pc = 0x55BF1E;
                continue;
            }
            0x55BF1E => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(edx.wrapping_add(0x45E8), (ebx));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x55BF3B; continue; }
                pc = 0x55BF2F;
                continue;
            }
            0x55BF2F => {
                eax = self.m.r32(eax.wrapping_add(0x14));
                edx = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(4));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55BF3B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55BF3B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55BDD0, 0x55BF3B);
                pc = 0x55BF3B;
                continue;
            }
            0x55BF3B => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                edx = 0x15;
                self.m.w32(esi.wrapping_add(0x12C), (ebp));
                self.m.w32(esp.wrapping_add(0x24), (ebp));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55BF52);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x55BF52); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55BDD0, 0x55BF52);
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x55BF6C; continue; }
                pc = 0x55BF56;
                continue;
            }
            0x55BF56 => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp.wrapping_add(0x20);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x43; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55BF6C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55BF6C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55BDD0, 0x55BF6C);
                pc = 0x55BF6C;
                continue;
            }
            0x55BF6C => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(esi.wrapping_add(0x168), (ebx));
                self.m.w32(esi.wrapping_add(0x16C), (ebx));
                eax = self.m.r32(ecx.wrapping_add(0x24));
                eax = (self.m.r16(eax.wrapping_add(0xD932)) as u32);
                eax = eax.wrapping_mul(0x3E8);
                self.m.w32(esi.wrapping_add(0x18C), (eax));
                self.m.w32(esi.wrapping_add(0x188), (eax));
                self.m.w32(esi.wrapping_add(0x2D4), (ebx));
                self.m.w32(esi.wrapping_add(0x2D8), (ebx));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(0xD9AC)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x55BFCC; continue; }
                pc = 0x55BFAE;
                continue;
            }
            0x55BFAE => {
                edi = self.m.r32(esi.wrapping_add(0x184));
                let addo = 0x3E7;
                edi = edi.wrapping_add(0x3E7);
                fl_a = edi; fl_b = addo;
                eax = edi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebp = 0x3E8;
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ebp as i32 as i64; if d == 0 { return Err(Gap::Insn(0x55BFC2)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = edi; fl_b = edx;
                edi = edi.wrapping_sub(edx);
                self.m.w32(esi.wrapping_add(0x184), (edi));
                pc = 0x55BFCC;
                continue;
            }
            0x55BFCC => {
                self.m.w32(esi.wrapping_add(0x170), (ebx));
                self.m.w32(esi.wrapping_add(0x174), (ebx));
                self.m.w32(esi.wrapping_add(0x178), (ebx));
                eax = self.m.r32(ecx.wrapping_add(0x24));
                edx = (self.m.r8(eax.wrapping_add(0xD92E)) as u32);
                edx = edx.wrapping_mul(0x3E8);
                self.m.w32(esi.wrapping_add(0x17C), (edx));
                eax = self.m.r32(ecx.wrapping_add(0x24));
                ebp = ebp | 0xFFFFFFFF;
                fl_a = ebp; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = ebp;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55C021; continue; }
                pc = 0x55C002;
                continue;
            }
            0x55C002 => {
                edi = eax;
                fl_a = self.m.r32(edi.wrapping_add(0xD778)); fl_b = 2;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x55C021; continue; }
                pc = 0x55C00D;
                continue;
            }
            0x55C00D => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(edi.wrapping_add(0xD925)) as u32)) & 0xFF); fl_b = ((1) & 0xFF);
                edx = (edx & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                self.m.w32(ecx.wrapping_add(0x5EC), (edx));
                pc = 0x55C049;
                continue;
            }
            0x55C021 => {
                fl_a = (((self.m.r8(eax.wrapping_add(0xD925)) as u32)) & 0xFF); fl_b = ((1) & 0xFF);
                if fl_a != fl_b { pc = 0x55C041; continue; }
                pc = 0x55C02A;
                continue;
            }
            0x55C02A => {
                fl_a = self.m.r32(ecx.wrapping_add(0x7E88)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x55C03A; continue; }
                pc = 0x55C032;
                continue;
            }
            0x55C032 => {
                fl_a = (((self.m.r8(eax.wrapping_add(0xD940)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x55C041; continue; }
                pc = 0x55C03A;
                continue;
            }
            0x55C03A => {
                eax = 1;
                pc = 0x55C043;
                continue;
            }
            0x55C041 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x55C043;
                continue;
            }
            0x55C043 => {
                self.m.w32(ecx.wrapping_add(0x5EC), (eax));
                pc = 0x55C049;
                continue;
            }
            0x55C049 => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(edx.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = ebp;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55C0BC; continue; }
                pc = 0x55C057;
                continue;
            }
            0x55C057 => {
                fl_a = self.m.r32(edx.wrapping_add(0x5EC)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x55C0BC; continue; }
                pc = 0x55C05F;
                continue;
            }
            0x55C05F => {
                eax = self.m.r32(esi.wrapping_add(0x12C));
                ebp = eax;
                ebp = ebp.wrapping_mul(0xBB8);
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(ecx.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(0x44C)) as u32)) & 0xFF); fl_b = ((1) & 0xFF);
                if fl_a < fl_b { pc = 0x55C0B6; continue; }
                pc = 0x55C079;
                continue;
            }
            0x55C079 => {
                ecx = self.m.r32(esi.wrapping_add(0x12C));
                eax = eax.wrapping_mul(0x51C);
                ecx = ecx.wrapping_mul(0xBB8);
                ebp = edx;
                ebp = self.m.r32(ebp.wrapping_add(0x24));
                ecx = (self.m.r8(ecx.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(0x44C)) as u32);
                eax = eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x4188);
                pc = 0x55C0A0;
                continue;
            }
            0x55C0A0 => {
                fl_a = self.m.r32(eax); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x55C0A7; continue; }
                pc = 0x55C0A4;
                continue;
            }
            0x55C0A4 => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                pc = 0x55C0A7;
                continue;
            }
            0x55C0A7 => {
                let addo = 0x9C;
                eax = eax.wrapping_add(0x9C);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x55C0A0; continue; }
                pc = 0x55C0B1;
                continue;
            }
            0x55C0B1 => {
                fl_a = edi; fl_b = 2;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x55C0BC; continue; }
                pc = 0x55C0B6;
                continue;
            }
            0x55C0B6 => {
                self.m.w32(edx.wrapping_add(0x5EC), (ebx));
                pc = 0x55C0BC;
                continue;
            }
            0x55C0BC => {
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(8));
                eax = esp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x34; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55C0D2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55C0D2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55BDD0, 0x55C0D2);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x4624)); fl_b = 6;
                if fl_a == fl_b { pc = 0x55C2F1; continue; }
                pc = 0x55C0E2;
                continue;
            }
            0x55C0E2 => {
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(8));
                eax = esp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x38; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55C0F8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55C0F8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55BDD0, 0x55C0F8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55C0FD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55bc20(&mut r) { self.gen_bt.push(0x55C0FD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55BDD0, 0x55C0FD);
                ecx = self.m.r32(esi.wrapping_add(0x12C));
                eax = 0x10000;
                self.m.w32(esi.wrapping_add(0x74), (eax));
                self.m.w32(esi.wrapping_add(0x194), (eax));
                eax = self.m.r32(esi.wrapping_add(0x130));
                edx = eax;
                edi = ecx;
                edx = edx.wrapping_mul(0x9C);
                edi = edi.wrapping_mul(0x51C);
                let addo = edi;
                edx = edx.wrapping_add(edi);
                fl_a = edx; fl_b = addo;
                edi = self.m.r32(esi.wrapping_add(0x2C));
                ebp = 0x64;
                fl_a = self.m.r32(edx.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x4090)); fl_b = ebp;
                if fl_a == fl_b { pc = 0x55C171; continue; }
                pc = 0x55C13A;
                continue;
            }
            0x55C13A => {
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp.wrapping_sub(0x62);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55C148);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x55C148); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55BDD0, 0x55C148);
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(0xC));
                ecx = esp.wrapping_add(0x428);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55C163);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x55C163); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55BDD0, 0x55C163);
                eax = self.m.r32(esp.wrapping_add(0x428));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55C171);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55bc80(&mut r) { self.gen_bt.push(0x55C171); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55BDD0, 0x55C171);
                pc = 0x55C171;
                continue;
            }
            0x55C171 => {
                ecx = self.m.r32(esi.wrapping_add(0x184));
                fl_a = ecx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x55C1B1; continue; }
                pc = 0x55C17B;
                continue;
            }
            0x55C17B => {
                eax = 0x10624DD3;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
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
                fl_a = ecx; fl_b = 0xB4;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x55C1B1; continue; }
                pc = 0x55C194;
                continue;
            }
            0x55C194 => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x6B2;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55C1A5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ec70(&mut r) { self.gen_bt.push(0x55C1A5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55BDD0, 0x55C1A5);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = 0x17; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55C1B1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547f60(&mut r) { self.gen_bt.push(0x55C1B1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55BDD0, 0x55C1B1);
                pc = 0x55C1B1;
                continue;
            }
            0x55C1B1 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(eax.wrapping_add(0x4628), (ebx));
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(ecx.wrapping_add(0x462C), (ebx));
                ecx = self.m.r32(esi.wrapping_add(0x130));
                eax = self.m.r32(esi.wrapping_add(0x12C));
                edx = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(esi.wrapping_add(0x138), (ecx));
                ecx = ecx.wrapping_mul(0x9C);
                self.m.w32(esi.wrapping_add(0x134), (eax));
                self.m.w32(esi.wrapping_add(0x13C), (eax));
                eax = eax.wrapping_mul(0x51C);
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4090)); fl_b = ebp;
                if fl_a != fl_b { pc = 0x55C205; continue; }
                pc = 0x55C1FB;
                continue;
            }
            0x55C1FB => {
                self.m.w32(esi.wrapping_add(0x18C), (0x2710));
                pc = 0x55C205;
                continue;
            }
            0x55C205 => {
                self.m.w32(edx.wrapping_add(0x5F0), (1));
                edx = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(edx.wrapping_add(0x5F4), (ebp));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(eax.wrapping_add(0x72E8), (ebx));
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(ecx.wrapping_add(0x98A0), (ebx));
                edx = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(edx.wrapping_add(0x98A4), (ebx));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(eax.wrapping_add(0x98A8), (ebx));
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(ecx.wrapping_add(0x98AC), (ebx));
                edx = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(edx.wrapping_add(0x98B0), (ebx));
                eax = self.m.r32(esi.wrapping_add(0x12C));
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = eax.wrapping_mul(0x51C);
                { let v = (self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4628)) & 0xFFFFFFE8); self.m.w32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4628), v); }
                fl_a = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4628)); fl_b = 0;
                eax = eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4628);
                eax = self.m.r32(esi.wrapping_add(0x12C));
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = eax;
                eax = eax.wrapping_mul(0xBB8);
                edx = edx.wrapping_mul(0x51C);
                self.m.w32(esi.wrapping_add(0x1E4), (ebx));
                self.m.w32(esi.wrapping_add(0x1E8), (ebx));
                edx = self.m.r32(edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x460C));
                self.m.w32(esi.wrapping_add(0x20C), (edx));
                self.m.w32(esi.wrapping_add(0x210), (edx));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(0x768)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                ecx = (ecx & !0xFF) | ((((fl_a as u8 as i8) < (fl_b as u8 as i8)) as u32) & 0xFF);
                edx = ecx;
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(ecx.wrapping_add(0x9894), (edx));
                fl_a = self.m.r32(esi.wrapping_add(0x108)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x55C2CB; continue; }
                pc = 0x55C2C4;
                continue;
            }
            0x55C2C4 => {
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0x1F8)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0x1F8), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x1F8)); fl_b = addo;
                pc = 0x55C2CB;
                continue;
            }
            0x55C2CB => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(esi.wrapping_add(0x12C));
                self.m.w32(eax.wrapping_add(0x5FC), (ecx));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                let addo = 0x4628;
                eax = eax.wrapping_add(0x4628);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x55C2E7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5228d0(&mut r) { self.gen_bt.push(0x55C2E7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x55BDD0, 0x55C2E7);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x55C2F1; continue; }
                pc = 0x55C2EB;
                continue;
            }
            0x55C2EB => {
                self.m.w32(esi.wrapping_add(0x208), (ebx));
                pc = 0x55C2F1;
                continue;
            }
            0x55C2F1 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x7B0;
                esp = esp.wrapping_add(0x7B0);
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
