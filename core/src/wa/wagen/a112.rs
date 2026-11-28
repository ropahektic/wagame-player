//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// MapView::CopyInfo 0x449B60 (ESI = MapView): the map to data\land.dat
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_449b60(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x449B60, 0);
        let mut pc = 0x449B60u32;
        loop {
            match pc {
            0x449B60 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6143E0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x13C;
                esp = esp.wrapping_sub(0x13C);
                eax = self.m.r32(0x64DA58);
                ecx = self.m.r32(0x64DA5C);
                edx = self.m.r32(0x64DA60);
                self.m.w32(esp.wrapping_add(0x124), (eax));
                eax = (eax & !0xFFFF) | (((self.m.r16(0x64DA64) as u32)) & 0xFFFF);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w16(esp.wrapping_add(0x134), ((eax & 0xFFFF)) as u16);
                eax = self.m.r32(esi.wrapping_add(0x540));
                fl_a = eax; fl_b = 0x32;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x134), (ecx));
                self.m.w32(esp.wrapping_add(0x138), (edx));
                if fl_a <= fl_b { pc = 0x449C34; continue; }
                pc = 0x449BBD;
                continue;
            }
            0x449BBD => {
                fl_a = self.m.r32(0x88ABB0); fl_b = 0x48;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x449C34; continue; }
                pc = 0x449BC6;
                continue;
            }
            0x449BC6 => {
                fl_a = (((self.m.r8(0x87D438) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x449BE3; continue; }
                pc = 0x449BCF;
                continue;
            }
            0x449BCF => {
                fl_a = self.m.r32(0x88AF4C); fl_b = 0xF;
                if fl_a < fl_b { pc = 0x449C21; continue; }
                pc = 0x449BD8;
                continue;
            }
            0x449BD8 => {
                fl_a = self.m.r32(0x88AF50); fl_b = 0x1D;
                if fl_a >= fl_b { pc = 0x449C34; continue; }
                pc = 0x449BE1;
                continue;
            }
            0x449BE1 => {
                pc = 0x449C21;
                continue;
            }
            0x449BE3 => {
                fl_a = self.m.r32(0x87D484); fl_b = 0x1D;
                edx = (edx & !0xFF) | ((((fl_a as i32) < (fl_b as i32)) as u32) & 0xFF);
                fl_a = (((self.m.r8(0x88AF40) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x449C1D; continue; }
                pc = 0x449BF6;
                continue;
            }
            0x449BF6 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(0x88AE15) as u32)) & 0xFF);
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if (fl_a as u8 as i8) < 0 { pc = 0x449C21; continue; }
                pc = 0x449C00;
                continue;
            }
            0x449C00 => {
                ecx = (((ecx & 0xFF) as u8 as i8 as i32) as u32);
                ecx = ecx.wrapping_add(ecx.wrapping_mul(4));
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                ecx = self.m.r32(ecx.wrapping_add(0x87D484));
                fl_a = ecx; fl_b = 0x1B3;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x449C1D; continue; }
                pc = 0x449C17;
                continue;
            }
            0x449C17 => {
                fl_a = ecx; fl_b = 0x1D;
                edx = (edx & !0xFF) | ((((fl_a as i32) < (fl_b as i32)) as u32) & 0xFF);
                pc = 0x449C1D;
                continue;
            }
            0x449C1D => {
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x449C34; continue; }
                pc = 0x449C21;
                continue;
            }
            0x449C21 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) < 0) as u32) & 0xFF);
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                edx = edx & 0x32;
                fl_a = edx; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x540), (edx));
                pc = 0x449C34;
                continue;
            }
            0x449C34 => {
                eax = self.m.r32(esi.wrapping_add(0x554));
                ebx = 1;
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                if fl_a == fl_b { pc = 0x449E90; continue; }
                pc = 0x449C47;
                continue;
            }
            0x449C47 => {
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                if fl_a == fl_b { pc = 0x449D76; continue; }
                pc = 0x449C4F;
                continue;
            }
            0x449C4F => {
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                if fl_a != fl_b { pc = 0x44A7EF; continue; }
                pc = 0x449C57;
                continue;
            }
            0x449C57 => {
                eax = esp.wrapping_add(0x144);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x449C64);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_45c740(&mut r) { self.gen_bt.push(0x449C64); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x449B60, 0x449C64);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x128);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x64DA4C;
                self.m.w32(esp.wrapping_add(0x158), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x449C82);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_413b90(&mut r) { self.gen_bt.push(0x449C82); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x449B60, 0x449C82);
                self.m.w8(esp.wrapping_add(0x150), ((ebx & 0xFF)) as u8);
                edi = self.m.r32(esi.wrapping_add(0x548));
                ebp = self.m.r32(eax);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x449C98);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_44b680(&mut r) { self.gen_bt.push(0x449C98); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x449B60, 0x449C98);
                edx = self.m.r32(esi.wrapping_add(0x524));
                ecx = self.m.r32(esi.wrapping_add(0x540));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x520));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x528));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x449CBA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_487430(&mut r) { self.gen_bt.push(0x449CBA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x449B60, 0x449CBA);
                edx = self.m.r32(esi.wrapping_add(0x295F0));
                ecx = self.m.r32(esi.wrapping_add(0x295F4));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x14;
                esp = esp.wrapping_sub(0x14);
                eax = esp;
                self.m.w32(eax, (edx));
                edx = self.m.r32(esi.wrapping_add(0x295F8));
                self.m.w32(eax.wrapping_add(4), (ecx));
                ecx = self.m.r32(esi.wrapping_add(0x295FC));
                self.m.w32(eax.wrapping_add(8), (edx));
                edx = self.m.r32(esi.wrapping_add(0x29600));
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                self.m.w32(eax.wrapping_add(0x10), (edx));
                eax = esp.wrapping_add(0x164);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x449CFB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_44b540(&mut r) { self.gen_bt.push(0x449CFB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x449B60, 0x449CFB);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x449D01);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5791f0(&mut r) { self.gen_bt.push(0x449D01); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x449B60, 0x449D01);
                self.m.w8(esp.wrapping_add(0x150), (0) as u8);
                eax = self.m.r32(esp.wrapping_add(0x124));
                let addo = 0xFFFFFFF0;
                eax = eax.wrapping_add(0xFFFFFFF0);
                fl_a = eax; fl_b = addo;
                ecx = eax.wrapping_add(0xC);
                edx = edx | 0xFFFFFFFF;
                fl_a = edx; fl_b = 0;
                { let t = self.m.r32(ecx); let n = t.wrapping_add(edx);
                self.m.w32(ecx, (n));
                edx = t;
                fl_a = n; fl_b = 0; }
                edx = edx.wrapping_sub(1);
                fl_a = edx; fl_b = 0;
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x449D2C; continue; }
                pc = 0x449D22;
                continue;
            }
            0x449D22 => {
                ecx = self.m.r32(eax);
                edx = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(4));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x449D2C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x449D2C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x449B60, 0x449D2C);
                pc = 0x449D2C;
                continue;
            }
            0x449D2C => {
                self.m.w32(esp.wrapping_add(0x150), (0xFFFFFFFF));
                eax = self.m.r32(esp.wrapping_add(0x144));
                pc = 0x449D3E;
                continue;
            }
            0x449D3E => {
                let addo = 0xFFFFFFF0;
                eax = eax.wrapping_add(0xFFFFFFF0);
                fl_a = eax; fl_b = addo;
                ecx = eax.wrapping_add(0xC);
                edx = edx | 0xFFFFFFFF;
                fl_a = edx; fl_b = 0;
                { let t = self.m.r32(ecx); let n = t.wrapping_add(edx);
                self.m.w32(ecx, (n));
                edx = t;
                fl_a = n; fl_b = 0; }
                edx = edx.wrapping_sub(1);
                fl_a = edx; fl_b = 0;
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x44A7EF; continue; }
                pc = 0x449D54;
                continue;
            }
            0x449D54 => {
                ecx = self.m.r32(eax);
                edx = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(4));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x449D5E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x449D5E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x449B60, 0x449D5E);
                ecx = self.m.r32(esp.wrapping_add(0x148));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x148;
                esp = esp.wrapping_add(0x148);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x449D76 => {
                ecx = esp.wrapping_add(0x118);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x449D83);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_45c740(&mut r) { self.gen_bt.push(0x449D83); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x449B60, 0x449D83);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x130);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x64DA4C;
                self.m.w32(esp.wrapping_add(0x158), (2));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x449DA1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_413b90(&mut r) { self.gen_bt.push(0x449DA1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x449B60, 0x449DA1);
                edi = eax;
                self.m.w8(esp.wrapping_add(0x150), (3) as u8);
                ebx = self.m.r32(0x88ABB0);
                fl_a = ebx; fl_b = 0x3B;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x449DCC; continue; }
                pc = 0x449DB6;
                continue;
            }
            0x449DB6 => {
                ecx = 0x8779D8;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x449DC0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_46a660(&mut r) { self.gen_bt.push(0x449DC0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x449B60, 0x449DC0);
                fl_a = eax; fl_b = 0x12;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x449DCC; continue; }
                pc = 0x449DC5;
                continue;
            }
            0x449DC5 => {
                ecx = 0x12C;
                pc = 0x449DF8;
                continue;
            }
            0x449DCC => {
                fl_a = ebx; fl_b = 0x3A;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x449DF3; continue; }
                pc = 0x449DD1;
                continue;
            }
            0x449DD1 => {
                fl_a = (((self.m.r8(0x88DAF1) as u32)) & 0xFF); fl_b = ((8) & 0xFF);
                if fl_a < fl_b { pc = 0x449DE1; continue; }
                pc = 0x449DDA;
                continue;
            }
            0x449DDA => {
                ecx = 0x12C;
                pc = 0x449DF8;
                continue;
            }
            0x449DE1 => {
                eax = (eax & !0xFF) | (((self.m.r8(0x88AD6D) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x449DF3; continue; }
                pc = 0x449DEA;
                continue;
            }
            0x449DEA => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((8) & 0xFF);
                ecx = 0x12C;
                if fl_a != fl_b { pc = 0x449DF8; continue; }
                pc = 0x449DF3;
                continue;
            }
            0x449DF3 => {
                ecx = 0x20;
                pc = 0x449DF8;
                continue;
            }
            0x449DF8 => {
                edx = self.m.r32(esi.wrapping_add(0x538));
                eax = self.m.r32(edi);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x53C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x530));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0x524));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x534));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0x520));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x540));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x528));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x449E38);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_487570(&mut r) { self.gen_bt.push(0x449E38); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x449B60, 0x449E38);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x158);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x449E48);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_44b540(&mut r) { self.gen_bt.push(0x449E48); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x449B60, 0x449E48);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x449E4E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_579580(&mut r) { self.gen_bt.push(0x449E4E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x449B60, 0x449E4E);
                self.m.w8(esp.wrapping_add(0x150), (2) as u8);
                eax = self.m.r32(esp.wrapping_add(0x12C));
                let addo = 0xFFFFFFF0;
                eax = eax.wrapping_add(0xFFFFFFF0);
                fl_a = eax; fl_b = addo;
                ecx = eax.wrapping_add(0xC);
                edx = edx | 0xFFFFFFFF;
                fl_a = edx; fl_b = 0;
                { let t = self.m.r32(ecx); let n = t.wrapping_add(edx);
                self.m.w32(ecx, (n));
                edx = t;
                fl_a = n; fl_b = 0; }
                edx = edx.wrapping_sub(1);
                fl_a = edx; fl_b = 0;
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x449E79; continue; }
                pc = 0x449E6F;
                continue;
            }
            0x449E6F => {
                ecx = self.m.r32(eax);
                edx = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(4));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x449E79);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x449E79); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x449B60, 0x449E79);
                pc = 0x449E79;
                continue;
            }
            0x449E79 => {
                self.m.w32(esp.wrapping_add(0x150), (0xFFFFFFFF));
                eax = self.m.r32(esp.wrapping_add(0x118));
                pc = 0x449D3E;
                continue;
            }
            0x449E90 => {
                { let v = 0x28C80; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x449E9A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x449E9A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x449B60, 0x449E9A);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x114), (eax));
                self.m.w8(esp.wrapping_add(0x14), (0) as u8);
                self.m.w8(esp.wrapping_add(0x15), (0x80) as u8);
                self.m.w8(esp.wrapping_add(0x16), (0x40) as u8);
                self.m.w8(esp.wrapping_add(0x17), (0xC0) as u8);
                self.m.w8(esp.wrapping_add(0x18), (0x20) as u8);
                self.m.w8(esp.wrapping_add(0x19), (0xA0) as u8);
                self.m.w8(esp.wrapping_add(0x1A), (0x60) as u8);
                self.m.w8(esp.wrapping_add(0x1B), (0xE0) as u8);
                self.m.w8(esp.wrapping_add(0x1C), (0x10) as u8);
                self.m.w8(esp.wrapping_add(0x1D), (0x90) as u8);
                self.m.w8(esp.wrapping_add(0x1E), (0x50) as u8);
                self.m.w8(esp.wrapping_add(0x1F), (0xD0) as u8);
                self.m.w8(esp.wrapping_add(0x20), (0x30) as u8);
                self.m.w8(esp.wrapping_add(0x21), (0xB0) as u8);
                self.m.w8(esp.wrapping_add(0x22), (0x70) as u8);
                self.m.w8(esp.wrapping_add(0x23), (0xF0) as u8);
                self.m.w8(esp.wrapping_add(0x24), (8) as u8);
                self.m.w8(esp.wrapping_add(0x25), (0x88) as u8);
                self.m.w8(esp.wrapping_add(0x26), (0x48) as u8);
                self.m.w8(esp.wrapping_add(0x27), (0xC8) as u8);
                self.m.w8(esp.wrapping_add(0x28), (0x28) as u8);
                self.m.w8(esp.wrapping_add(0x29), (0xA8) as u8);
                self.m.w8(esp.wrapping_add(0x2A), (0x68) as u8);
                self.m.w8(esp.wrapping_add(0x2B), (0xE8) as u8);
                self.m.w8(esp.wrapping_add(0x2C), (0x18) as u8);
                self.m.w8(esp.wrapping_add(0x2D), (0x98) as u8);
                self.m.w8(esp.wrapping_add(0x2E), (0x58) as u8);
                self.m.w8(esp.wrapping_add(0x2F), (0xD8) as u8);
                self.m.w8(esp.wrapping_add(0x30), (0x38) as u8);
                self.m.w8(esp.wrapping_add(0x31), (0xB8) as u8);
                self.m.w8(esp.wrapping_add(0x32), (0x78) as u8);
                self.m.w8(esp.wrapping_add(0x33), (0xF8) as u8);
                self.m.w8(esp.wrapping_add(0x34), (4) as u8);
                self.m.w8(esp.wrapping_add(0x35), (0x84) as u8);
                self.m.w8(esp.wrapping_add(0x36), (0x44) as u8);
                self.m.w8(esp.wrapping_add(0x37), (0xC4) as u8);
                self.m.w8(esp.wrapping_add(0x38), (0x24) as u8);
                self.m.w8(esp.wrapping_add(0x39), (0xA4) as u8);
                self.m.w8(esp.wrapping_add(0x3A), (0x64) as u8);
                self.m.w8(esp.wrapping_add(0x3B), (0xE4) as u8);
                self.m.w8(esp.wrapping_add(0x3C), (0x14) as u8);
                self.m.w8(esp.wrapping_add(0x3D), (0x94) as u8);
                self.m.w8(esp.wrapping_add(0x3E), (0x54) as u8);
                self.m.w8(esp.wrapping_add(0x3F), (0xD4) as u8);
                self.m.w8(esp.wrapping_add(0x40), (0x34) as u8);
                self.m.w8(esp.wrapping_add(0x41), (0xB4) as u8);
                self.m.w8(esp.wrapping_add(0x42), (0x74) as u8);
                self.m.w8(esp.wrapping_add(0x43), (0xF4) as u8);
                self.m.w8(esp.wrapping_add(0x44), (0xC) as u8);
                self.m.w8(esp.wrapping_add(0x45), (0x8C) as u8);
                self.m.w8(esp.wrapping_add(0x46), (0x4C) as u8);
                self.m.w8(esp.wrapping_add(0x47), (0xCC) as u8);
                self.m.w8(esp.wrapping_add(0x48), (0x2C) as u8);
                self.m.w8(esp.wrapping_add(0x49), (0xAC) as u8);
                self.m.w8(esp.wrapping_add(0x4A), (0x6C) as u8);
                self.m.w8(esp.wrapping_add(0x4B), (0xEC) as u8);
                self.m.w8(esp.wrapping_add(0x4C), (0x1C) as u8);
                self.m.w8(esp.wrapping_add(0x4D), (0x9C) as u8);
                self.m.w8(esp.wrapping_add(0x4E), (0x5C) as u8);
                self.m.w8(esp.wrapping_add(0x4F), (0xDC) as u8);
                self.m.w8(esp.wrapping_add(0x50), (0x3C) as u8);
                self.m.w8(esp.wrapping_add(0x51), (0xBC) as u8);
                self.m.w8(esp.wrapping_add(0x52), (0x7C) as u8);
                self.m.w8(esp.wrapping_add(0x53), (0xFC) as u8);
                self.m.w8(esp.wrapping_add(0x54), (2) as u8);
                self.m.w8(esp.wrapping_add(0x55), (0x82) as u8);
                self.m.w8(esp.wrapping_add(0x56), (0x42) as u8);
                self.m.w8(esp.wrapping_add(0x57), (0xC2) as u8);
                self.m.w8(esp.wrapping_add(0x58), (0x22) as u8);
                self.m.w8(esp.wrapping_add(0x59), (0xA2) as u8);
                self.m.w8(esp.wrapping_add(0x5A), (0x62) as u8);
                self.m.w8(esp.wrapping_add(0x5B), (0xE2) as u8);
                self.m.w8(esp.wrapping_add(0x5C), (0x12) as u8);
                self.m.w8(esp.wrapping_add(0x5D), (0x92) as u8);
                self.m.w8(esp.wrapping_add(0x5E), (0x52) as u8);
                self.m.w8(esp.wrapping_add(0x5F), (0xD2) as u8);
                self.m.w8(esp.wrapping_add(0x60), (0x32) as u8);
                self.m.w8(esp.wrapping_add(0x61), (0xB2) as u8);
                self.m.w8(esp.wrapping_add(0x62), (0x72) as u8);
                self.m.w8(esp.wrapping_add(0x63), (0xF2) as u8);
                self.m.w8(esp.wrapping_add(0x64), (0xA) as u8);
                self.m.w8(esp.wrapping_add(0x65), (0x8A) as u8);
                self.m.w8(esp.wrapping_add(0x66), (0x4A) as u8);
                self.m.w8(esp.wrapping_add(0x67), (0xCA) as u8);
                self.m.w8(esp.wrapping_add(0x68), (0x2A) as u8);
                self.m.w8(esp.wrapping_add(0x69), (0xAA) as u8);
                self.m.w8(esp.wrapping_add(0x6A), (0x6A) as u8);
                self.m.w8(esp.wrapping_add(0x6B), (0xEA) as u8);
                self.m.w8(esp.wrapping_add(0x6C), (0x1A) as u8);
                self.m.w8(esp.wrapping_add(0x6D), (0x9A) as u8);
                self.m.w8(esp.wrapping_add(0x6E), (0x5A) as u8);
                self.m.w8(esp.wrapping_add(0x6F), (0xDA) as u8);
                self.m.w8(esp.wrapping_add(0x70), (0x3A) as u8);
                self.m.w8(esp.wrapping_add(0x71), (0xBA) as u8);
                self.m.w8(esp.wrapping_add(0x72), (0x7A) as u8);
                self.m.w8(esp.wrapping_add(0x73), (0xFA) as u8);
                self.m.w8(esp.wrapping_add(0x74), (6) as u8);
                self.m.w8(esp.wrapping_add(0x75), (0x86) as u8);
                self.m.w8(esp.wrapping_add(0x76), (0x46) as u8);
                self.m.w8(esp.wrapping_add(0x77), (0xC6) as u8);
                self.m.w8(esp.wrapping_add(0x78), (0x26) as u8);
                self.m.w8(esp.wrapping_add(0x79), (0xA6) as u8);
                self.m.w8(esp.wrapping_add(0x7A), (0x66) as u8);
                self.m.w8(esp.wrapping_add(0x7B), (0xE6) as u8);
                self.m.w8(esp.wrapping_add(0x7C), (0x16) as u8);
                self.m.w8(esp.wrapping_add(0x7D), (0x96) as u8);
                self.m.w8(esp.wrapping_add(0x7E), (0x56) as u8);
                self.m.w8(esp.wrapping_add(0x7F), (0xD6) as u8);
                self.m.w8(esp.wrapping_add(0x80), (0x36) as u8);
                self.m.w8(esp.wrapping_add(0x81), (0xB6) as u8);
                self.m.w8(esp.wrapping_add(0x82), (0x76) as u8);
                self.m.w8(esp.wrapping_add(0x83), (0xF6) as u8);
                self.m.w8(esp.wrapping_add(0x84), (0xE) as u8);
                self.m.w8(esp.wrapping_add(0x85), (0x8E) as u8);
                self.m.w8(esp.wrapping_add(0x86), (0x4E) as u8);
                self.m.w8(esp.wrapping_add(0x87), (0xCE) as u8);
                self.m.w8(esp.wrapping_add(0x88), (0x2E) as u8);
                self.m.w8(esp.wrapping_add(0x89), (0xAE) as u8);
                self.m.w8(esp.wrapping_add(0x8A), (0x6E) as u8);
                self.m.w8(esp.wrapping_add(0x8B), (0xEE) as u8);
                self.m.w8(esp.wrapping_add(0x8C), (0x1E) as u8);
                self.m.w8(esp.wrapping_add(0x8D), (0x9E) as u8);
                self.m.w8(esp.wrapping_add(0x8E), (0x5E) as u8);
                self.m.w8(esp.wrapping_add(0x8F), (0xDE) as u8);
                self.m.w8(esp.wrapping_add(0x90), (0x3E) as u8);
                self.m.w8(esp.wrapping_add(0x91), (0xBE) as u8);
                self.m.w8(esp.wrapping_add(0x92), (0x7E) as u8);
                self.m.w8(esp.wrapping_add(0x93), (0xFE) as u8);
                self.m.w8(esp.wrapping_add(0x94), ((ebx & 0xFF)) as u8);
                self.m.w8(esp.wrapping_add(0x95), (0x81) as u8);
                self.m.w8(esp.wrapping_add(0x96), (0x41) as u8);
                self.m.w8(esp.wrapping_add(0x97), (0xC1) as u8);
                self.m.w8(esp.wrapping_add(0x98), (0x21) as u8);
                self.m.w8(esp.wrapping_add(0x99), (0xA1) as u8);
                self.m.w8(esp.wrapping_add(0x9A), (0x61) as u8);
                self.m.w8(esp.wrapping_add(0x9B), (0xE1) as u8);
                self.m.w8(esp.wrapping_add(0x9C), (0x11) as u8);
                self.m.w8(esp.wrapping_add(0x9D), (0x91) as u8);
                self.m.w8(esp.wrapping_add(0x9E), (0x51) as u8);
                self.m.w8(esp.wrapping_add(0x9F), (0xD1) as u8);
                self.m.w8(esp.wrapping_add(0xA0), (0x31) as u8);
                self.m.w8(esp.wrapping_add(0xA1), (0xB1) as u8);
                self.m.w8(esp.wrapping_add(0xA2), (0x71) as u8);
                self.m.w8(esp.wrapping_add(0xA3), (0xF1) as u8);
                self.m.w8(esp.wrapping_add(0xA4), (9) as u8);
                self.m.w8(esp.wrapping_add(0xA5), (0x89) as u8);
                self.m.w8(esp.wrapping_add(0xA6), (0x49) as u8);
                self.m.w8(esp.wrapping_add(0xA7), (0xC9) as u8);
                self.m.w8(esp.wrapping_add(0xA8), (0x29) as u8);
                self.m.w8(esp.wrapping_add(0xA9), (0xA9) as u8);
                self.m.w8(esp.wrapping_add(0xAA), (0x69) as u8);
                self.m.w8(esp.wrapping_add(0xAB), (0xE9) as u8);
                self.m.w8(esp.wrapping_add(0xAC), (0x19) as u8);
                self.m.w8(esp.wrapping_add(0xAD), (0x99) as u8);
                self.m.w8(esp.wrapping_add(0xAE), (0x59) as u8);
                self.m.w8(esp.wrapping_add(0xAF), (0xD9) as u8);
                self.m.w8(esp.wrapping_add(0xB0), (0x39) as u8);
                self.m.w8(esp.wrapping_add(0xB1), (0xB9) as u8);
                self.m.w8(esp.wrapping_add(0xB2), (0x79) as u8);
                self.m.w8(esp.wrapping_add(0xB3), (0xF9) as u8);
                self.m.w8(esp.wrapping_add(0xB4), (5) as u8);
                self.m.w8(esp.wrapping_add(0xB5), (0x85) as u8);
                self.m.w8(esp.wrapping_add(0xB6), (0x45) as u8);
                self.m.w8(esp.wrapping_add(0xB7), (0xC5) as u8);
                self.m.w8(esp.wrapping_add(0xB8), (0x25) as u8);
                self.m.w8(esp.wrapping_add(0xB9), (0xA5) as u8);
                self.m.w8(esp.wrapping_add(0xBA), (0x65) as u8);
                self.m.w8(esp.wrapping_add(0xBB), (0xE5) as u8);
                self.m.w8(esp.wrapping_add(0xBC), (0x15) as u8);
                self.m.w8(esp.wrapping_add(0xBD), (0x95) as u8);
                self.m.w8(esp.wrapping_add(0xBE), (0x55) as u8);
                self.m.w8(esp.wrapping_add(0xBF), (0xD5) as u8);
                self.m.w8(esp.wrapping_add(0xC0), (0x35) as u8);
                self.m.w8(esp.wrapping_add(0xC1), (0xB5) as u8);
                self.m.w8(esp.wrapping_add(0xC2), (0x75) as u8);
                self.m.w8(esp.wrapping_add(0xC3), (0xF5) as u8);
                self.m.w8(esp.wrapping_add(0xC4), (0xD) as u8);
                self.m.w8(esp.wrapping_add(0xC5), (0x8D) as u8);
                self.m.w8(esp.wrapping_add(0xC6), (0x4D) as u8);
                self.m.w8(esp.wrapping_add(0xC7), (0xCD) as u8);
                self.m.w8(esp.wrapping_add(0xC8), (0x2D) as u8);
                self.m.w8(esp.wrapping_add(0xC9), (0xAD) as u8);
                self.m.w8(esp.wrapping_add(0xCA), (0x6D) as u8);
                self.m.w8(esp.wrapping_add(0xCB), (0xED) as u8);
                self.m.w8(esp.wrapping_add(0xCC), (0x1D) as u8);
                self.m.w8(esp.wrapping_add(0xCD), (0x9D) as u8);
                self.m.w8(esp.wrapping_add(0xCE), (0x5D) as u8);
                self.m.w8(esp.wrapping_add(0xCF), (0xDD) as u8);
                self.m.w8(esp.wrapping_add(0xD0), (0x3D) as u8);
                self.m.w8(esp.wrapping_add(0xD1), (0xBD) as u8);
                self.m.w8(esp.wrapping_add(0xD2), (0x7D) as u8);
                self.m.w8(esp.wrapping_add(0xD3), (0xFD) as u8);
                self.m.w8(esp.wrapping_add(0xD4), (3) as u8);
                self.m.w8(esp.wrapping_add(0xD5), (0x83) as u8);
                self.m.w8(esp.wrapping_add(0xD6), (0x43) as u8);
                self.m.w8(esp.wrapping_add(0xD7), (0xC3) as u8);
                self.m.w8(esp.wrapping_add(0xD8), (0x23) as u8);
                self.m.w8(esp.wrapping_add(0xD9), (0xA3) as u8);
                self.m.w8(esp.wrapping_add(0xDA), (0x63) as u8);
                self.m.w8(esp.wrapping_add(0xDB), (0xE3) as u8);
                self.m.w8(esp.wrapping_add(0xDC), (0x13) as u8);
                self.m.w8(esp.wrapping_add(0xDD), (0x93) as u8);
                self.m.w8(esp.wrapping_add(0xDE), (0x53) as u8);
                self.m.w8(esp.wrapping_add(0xDF), (0xD3) as u8);
                self.m.w8(esp.wrapping_add(0xE0), (0x33) as u8);
                self.m.w8(esp.wrapping_add(0xE1), (0xB3) as u8);
                self.m.w8(esp.wrapping_add(0xE2), (0x73) as u8);
                self.m.w8(esp.wrapping_add(0xE3), (0xF3) as u8);
                self.m.w8(esp.wrapping_add(0xE4), (0xB) as u8);
                self.m.w8(esp.wrapping_add(0xE5), (0x8B) as u8);
                self.m.w8(esp.wrapping_add(0xE6), (0x4B) as u8);
                self.m.w8(esp.wrapping_add(0xE7), (0xCB) as u8);
                self.m.w8(esp.wrapping_add(0xE8), (0x2B) as u8);
                self.m.w8(esp.wrapping_add(0xE9), (0xAB) as u8);
                self.m.w8(esp.wrapping_add(0xEA), (0x6B) as u8);
                self.m.w8(esp.wrapping_add(0xEB), (0xEB) as u8);
                self.m.w8(esp.wrapping_add(0xEC), (0x1B) as u8);
                self.m.w8(esp.wrapping_add(0xED), (0x9B) as u8);
                self.m.w8(esp.wrapping_add(0xEE), (0x5B) as u8);
                self.m.w8(esp.wrapping_add(0xEF), (0xDB) as u8);
                self.m.w8(esp.wrapping_add(0xF0), (0x3B) as u8);
                self.m.w8(esp.wrapping_add(0xF1), (0xBB) as u8);
                self.m.w8(esp.wrapping_add(0xF2), (0x7B) as u8);
                self.m.w8(esp.wrapping_add(0xF3), (0xFB) as u8);
                self.m.w8(esp.wrapping_add(0xF4), (7) as u8);
                self.m.w8(esp.wrapping_add(0xF5), (0x87) as u8);
                self.m.w8(esp.wrapping_add(0xF6), (0x47) as u8);
                self.m.w8(esp.wrapping_add(0xF7), (0xC7) as u8);
                self.m.w8(esp.wrapping_add(0xF8), (0x27) as u8);
                self.m.w8(esp.wrapping_add(0xF9), (0xA7) as u8);
                self.m.w8(esp.wrapping_add(0xFA), (0x67) as u8);
                self.m.w8(esp.wrapping_add(0xFB), (0xE7) as u8);
                self.m.w8(esp.wrapping_add(0xFC), (0x17) as u8);
                self.m.w8(esp.wrapping_add(0xFD), (0x97) as u8);
                self.m.w8(esp.wrapping_add(0xFE), (0x57) as u8);
                self.m.w8(esp.wrapping_add(0xFF), (0xD7) as u8);
                self.m.w8(esp.wrapping_add(0x100), (0x37) as u8);
                self.m.w8(esp.wrapping_add(0x101), (0xB7) as u8);
                self.m.w8(esp.wrapping_add(0x102), (0x77) as u8);
                ecx = eax.wrapping_add(1);
                self.m.w8(esp.wrapping_add(0x103), (0xF7) as u8);
                self.m.w8(esp.wrapping_add(0x104), (0xF) as u8);
                self.m.w8(esp.wrapping_add(0x105), (0x8F) as u8);
                self.m.w8(esp.wrapping_add(0x106), (0x4F) as u8);
                self.m.w8(esp.wrapping_add(0x107), (0xCF) as u8);
                self.m.w8(esp.wrapping_add(0x108), (0x2F) as u8);
                self.m.w8(esp.wrapping_add(0x109), (0xAF) as u8);
                self.m.w8(esp.wrapping_add(0x10A), (0x6F) as u8);
                self.m.w8(esp.wrapping_add(0x10B), (0xEF) as u8);
                self.m.w8(esp.wrapping_add(0x10C), (0x1F) as u8);
                self.m.w8(esp.wrapping_add(0x10D), (0x9F) as u8);
                self.m.w8(esp.wrapping_add(0x10E), (0x5F) as u8);
                self.m.w8(esp.wrapping_add(0x10F), (0xDF) as u8);
                self.m.w8(esp.wrapping_add(0x110), (0x3F) as u8);
                self.m.w8(esp.wrapping_add(0x111), (0xBF) as u8);
                self.m.w8(esp.wrapping_add(0x112), (0x7F) as u8);
                self.m.w8(esp.wrapping_add(0x113), (0xFF) as u8);
                eax = esi.wrapping_add(0x56D);
                edi = 0x6CC0;
                pc = 0x44A570;
                continue;
            }
            0x44A570 => {
                edx = (self.m.r8(eax.wrapping_sub(1)) as u32);
                edx = (self.m.r8(esp.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x14)) as u32);
                self.m.w8(ecx.wrapping_sub(1), ((edx & 0xFF)) as u8);
                edx = (self.m.r8(eax) as u32);
                edx = (self.m.r8(esp.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x14)) as u32);
                self.m.w8(ecx, ((edx & 0xFF)) as u8);
                edx = (self.m.r8(eax.wrapping_add(1)) as u32);
                edx = (self.m.r8(esp.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x14)) as u32);
                self.m.w8(ecx.wrapping_add(1), ((edx & 0xFF)) as u8);
                edx = (self.m.r8(eax.wrapping_add(2)) as u32);
                edx = (self.m.r8(esp.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x14)) as u32);
                self.m.w8(ecx.wrapping_add(2), ((edx & 0xFF)) as u8);
                edx = (self.m.r8(eax.wrapping_add(3)) as u32);
                edx = (self.m.r8(esp.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x14)) as u32);
                self.m.w8(ecx.wrapping_add(3), ((edx & 0xFF)) as u8);
                edx = (self.m.r8(eax.wrapping_add(4)) as u32);
                edx = (self.m.r8(esp.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x14)) as u32);
                self.m.w8(ecx.wrapping_add(4), ((edx & 0xFF)) as u8);
                let addo = 6;
                eax = eax.wrapping_add(6);
                fl_a = eax; fl_b = addo;
                let addo = 6;
                ecx = ecx.wrapping_add(6);
                fl_a = ecx; fl_b = addo;
                fl_a = edi; fl_b = ebx;
                edi = edi.wrapping_sub(ebx);
                if fl_a != fl_b { pc = 0x44A570; continue; }
                pc = 0x44A5C0;
                continue;
            }
            0x44A5C0 => {
                ebp = self.m.r32(esp.wrapping_add(0x114));
                { let v = 0x64DA70; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x64DA74; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x44A5D6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3271(&mut r) { self.gen_bt.push(0x44A5D6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x449B60, 0x44A5D6);
                edi = eax;
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x44A5E7; continue; }
                pc = 0x44A5DF;
                continue;
            }
            0x44A5DF => {
                eax = ebp;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x44A7E7;
                continue;
            }
            0x44A5E7 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x64DA80; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x44A5F5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3b76(&mut r) { self.gen_bt.push(0x44A5F5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x449B60, 0x44A5F5);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x28);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x30), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x44A60B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3b76(&mut r) { self.gen_bt.push(0x44A60B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x449B60, 0x44A60B);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x38);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x40), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x44A61D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3b76(&mut r) { self.gen_bt.push(0x44A61D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x449B60, 0x44A61D);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x48);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x50), (0x780));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x44A633);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3b76(&mut r) { self.gen_bt.push(0x44A633); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x449B60, 0x44A633);
                let addo = 0x40;
                esp = esp.wrapping_add(0x40);
                fl_a = esp; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x148);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x150), (0x2B8));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x44A652);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3b76(&mut r) { self.gen_bt.push(0x44A652); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x449B60, 0x44A652);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x10), (0x2B8));
                pc = 0x44A660;
                continue;
            }
            0x44A660 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xF0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x44A66D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3b76(&mut r) { self.gen_bt.push(0x44A66D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x449B60, 0x44A66D);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                let addo = 0xF0;
                ebp = ebp.wrapping_add(0xF0);
                fl_a = ebp; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = ebx;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_sub(ebx)); self.m.w32(esp.wrapping_add(0x10), v); }
                if fl_a != fl_b { pc = 0x44A660; continue; }
                pc = 0x44A67C;
                continue;
            }
            0x44A67C => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x44A682);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3792(&mut r) { self.gen_bt.push(0x44A682); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x449B60, 0x44A682);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x44A68B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3eb5(&mut r) { self.gen_bt.push(0x44A68B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x449B60, 0x44A68B);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x128), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x44A69F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d38a4(&mut r) { self.gen_bt.push(0x44A69F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x449B60, 0x44A69F);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x124);
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x44A6B3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3b76(&mut r) { self.gen_bt.push(0x44A6B3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x449B60, 0x44A6B3);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x44A6B9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d399b(&mut r) { self.gen_bt.push(0x44A6B9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x449B60, 0x44A6B9);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                eax = esp.wrapping_add(0x128);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x44A6C9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_45c740(&mut r) { self.gen_bt.push(0x44A6C9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x449B60, 0x44A6C9);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x124);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x64DA4C;
                self.m.w32(esp.wrapping_add(0x158), (4));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x44A6E7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_413b90(&mut r) { self.gen_bt.push(0x44A6E7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x449B60, 0x44A6E7);
                edi = eax;
                self.m.w8(esp.wrapping_add(0x150), (5) as u8);
                ebx = self.m.r32(0x88ABB0);
                fl_a = ebx; fl_b = 0x3B;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x44A712; continue; }
                pc = 0x44A6FC;
                continue;
            }
            0x44A6FC => {
                ecx = 0x8779D8;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x44A706);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_46a660(&mut r) { self.gen_bt.push(0x44A706); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x449B60, 0x44A706);
                fl_a = eax; fl_b = 0x12;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x44A712; continue; }
                pc = 0x44A70B;
                continue;
            }
            0x44A70B => {
                ecx = 0x12C;
                pc = 0x44A73E;
                continue;
            }
            0x44A712 => {
                fl_a = ebx; fl_b = 0x3A;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x44A739; continue; }
                pc = 0x44A717;
                continue;
            }
            0x44A717 => {
                fl_a = (((self.m.r8(0x88DAF1) as u32)) & 0xFF); fl_b = ((8) & 0xFF);
                if fl_a < fl_b { pc = 0x44A727; continue; }
                pc = 0x44A720;
                continue;
            }
            0x44A720 => {
                ecx = 0x12C;
                pc = 0x44A73E;
                continue;
            }
            0x44A727 => {
                eax = (eax & !0xFF) | (((self.m.r8(0x88AD6D) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x44A739; continue; }
                pc = 0x44A730;
                continue;
            }
            0x44A730 => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((8) & 0xFF);
                ecx = 0x12C;
                if fl_a != fl_b { pc = 0x44A73E; continue; }
                pc = 0x44A739;
                continue;
            }
            0x44A739 => {
                ecx = 0x20;
                pc = 0x44A73E;
                continue;
            }
            0x44A73E => {
                edx = self.m.r32(esi.wrapping_add(0x53C));
                eax = self.m.r32(edi);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x538));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0x524));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x534));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0x540));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x528));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x44A770);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_487570(&mut r) { self.gen_bt.push(0x44A770); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x449B60, 0x44A770);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x150);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x44A780);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_44b540(&mut r) { self.gen_bt.push(0x44A780); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x449B60, 0x44A780);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x44A786);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_579cc0(&mut r) { self.gen_bt.push(0x44A786); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x449B60, 0x44A786);
                self.m.w8(esp.wrapping_add(0x150), (4) as u8);
                eax = self.m.r32(esp.wrapping_add(0x120));
                let addo = 0xFFFFFFF0;
                eax = eax.wrapping_add(0xFFFFFFF0);
                fl_a = eax; fl_b = addo;
                ecx = eax.wrapping_add(0xC);
                edx = edx | 0xFFFFFFFF;
                fl_a = edx; fl_b = 0;
                { let t = self.m.r32(ecx); let n = t.wrapping_add(edx);
                self.m.w32(ecx, (n));
                edx = t;
                fl_a = n; fl_b = 0; }
                edx = edx.wrapping_sub(1);
                fl_a = edx; fl_b = 0;
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x44A7B1; continue; }
                pc = 0x44A7A7;
                continue;
            }
            0x44A7A7 => {
                ecx = self.m.r32(eax);
                edx = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(4));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x44A7B1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x44A7B1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x449B60, 0x44A7B1);
                pc = 0x44A7B1;
                continue;
            }
            0x44A7B1 => {
                self.m.w32(esp.wrapping_add(0x150), (0xFFFFFFFF));
                eax = self.m.r32(esp.wrapping_add(0x128));
                let addo = 0xFFFFFFF0;
                eax = eax.wrapping_add(0xFFFFFFF0);
                fl_a = eax; fl_b = addo;
                ecx = eax.wrapping_add(0xC);
                edx = edx | 0xFFFFFFFF;
                fl_a = edx; fl_b = 0;
                { let t = self.m.r32(ecx); let n = t.wrapping_add(edx);
                self.m.w32(ecx, (n));
                edx = t;
                fl_a = n; fl_b = 0; }
                edx = edx.wrapping_sub(1);
                fl_a = edx; fl_b = 0;
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x44A7DF; continue; }
                pc = 0x44A7D5;
                continue;
            }
            0x44A7D5 => {
                ecx = self.m.r32(eax);
                edx = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(4));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x44A7DF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x44A7DF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x449B60, 0x44A7DF);
                pc = 0x44A7DF;
                continue;
            }
            0x44A7DF => {
                ecx = self.m.r32(esp.wrapping_add(0x114));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x44A7E7;
                continue;
            }
            0x44A7E7 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x44A7EC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x44A7EC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x449B60, 0x44A7EC);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x44A7EF;
                continue;
            }
            0x44A7EF => {
                ecx = self.m.r32(esp.wrapping_add(0x148));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x148;
                esp = esp.wrapping_add(0x148);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x44b540 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_44b540(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x44B540, 0);
        let mut pc = 0x44B540u32;
        loop {
            match pc {
            0x44B540 => {
                fl_a = self.m.r32(eax.wrapping_add(0x104)); fl_b = 0;
                if fl_a == fl_b { pc = 0x44B54F; continue; }
                pc = 0x44B549;
                continue;
            }
            0x44B549 => {
                eax = 0xFFFFFFF9;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x44B54F => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(eax.wrapping_add(0x548));
                fl_a = esi; fl_b = 0x100;
                if fl_a < fl_b { pc = 0x44B565; continue; }
                pc = 0x44B55E;
                continue;
            }
            0x44B55E => {
                eax = 0xCB;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x44B565 => {
                fl_a = self.m.r32(eax.wrapping_add(0x540)); fl_b = 0x32;
                if fl_a <= fl_b { pc = 0x44B575; continue; }
                pc = 0x44B56E;
                continue;
            }
            0x44B56E => {
                eax = 0x48;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x44B575 => {
                edx = self.m.r32(eax.wrapping_add(0x554));
                fl_a = edx; fl_b = 3;
                if fl_a != fl_b { pc = 0x44B5AC; continue; }
                pc = 0x44B580;
                continue;
            }
            0x44B580 => {
                ecx = self.m.r32(eax.wrapping_add(0x524));
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                ecx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ecx & 0xFFFFF800;
                fl_a = ecx; fl_b = 0;
                let addo = 0x800;
                ecx = ecx.wrapping_add(0x800);
                fl_a = ecx; fl_b = addo;
                edi = 0x7F58;
                fl_a = edi; fl_b = ecx;
                edi = edi.wrapping_sub(ecx);
                fl_a = self.m.r32(eax.wrapping_add(0x29610)); fl_b = edi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a < fl_b { pc = 0x44B5AC; continue; }
                pc = 0x44B5A7;
                continue;
            }
            0x44B5A7 => {
                eax = edx.wrapping_add(0x39);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x44B5AC => {
                fl_a = esi; fl_b = 0x20;
                if fl_a <= fl_b { pc = 0x44B5B8; continue; }
                pc = 0x44B5B1;
                continue;
            }
            0x44B5B1 => {
                eax = 0x3A;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x44B5B8 => {
                fl_a = esi; fl_b = 0x12;
                if fl_a <= fl_b { pc = 0x44B5C4; continue; }
                pc = 0x44B5BD;
                continue;
            }
            0x44B5BD => {
                eax = 0x35;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x44B5C4 => {
                fl_a = edx; fl_b = 3;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x44B618; continue; }
                pc = 0x44B5CA;
                continue;
            }
            0x44B5CA => {
                ebx = self.m.r32(eax.wrapping_add(0x2960C));
                fl_a = ebx; fl_b = 0x780;
                if fl_a != fl_b { pc = 0x44B5E4; continue; }
                pc = 0x44B5D8;
                continue;
            }
            0x44B5D8 => {
                fl_a = self.m.r32(eax.wrapping_add(0x29610)); fl_b = 0x2B8;
                if fl_a == fl_b { pc = 0x44B618; continue; }
                pc = 0x44B5E4;
                continue;
            }
            0x44B5E4 => {
                fl_a = (((ebx & 0xFF) & 0x3F) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x44B610; continue; }
                pc = 0x44B5E9;
                continue;
            }
            0x44B5E9 => {
                ecx = self.m.r32(eax.wrapping_add(0x29610));
                edx = 0;
                fl_a = 0; fl_b = 0;
                eax = ecx;
                esi = 0xE8;
                { let n = ((edx as u64) << 32) | eax as u64; let d = esi as u64; if d == 0 { return Err(Gap::Insn(0x44B5F8)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = edx & edx; fl_b = 0;
                if fl_a != 0 { pc = 0x44B610; continue; }
                pc = 0x44B5FE;
                continue;
            }
            0x44B5FE => {
                fl_a = ebx; fl_b = 0x780;
                if fl_a < fl_b { pc = 0x44B610; continue; }
                pc = 0x44B606;
                continue;
            }
            0x44B606 => {
                fl_a = ecx; fl_b = esi;
                if fl_a < fl_b { pc = 0x44B610; continue; }
                pc = 0x44B60A;
                continue;
            }
            0x44B60A => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = edx.wrapping_add(0x32);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x44B610 => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0x34;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x44B618 => {
                ecx = self.m.r32(eax.wrapping_add(0x544));
                fl_a = ecx; fl_b = 1;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x44B62B; continue; }
                pc = 0x44B623;
                continue;
            }
            0x44B623 => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0x2B;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x44B62B => {
                fl_a = ecx; fl_b = 0xFFFFFFFF;
                if fl_a != fl_b { pc = 0x44B636; continue; }
                pc = 0x44B630;
                continue;
            }
            0x44B630 => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ecx.wrapping_sub(1);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x44B636 => {
                fl_a = ecx; fl_b = 0xFFFFFFFE;
                if fl_a != fl_b { pc = 0x44B641; continue; }
                pc = 0x44B63B;
                continue;
            }
            0x44B63B => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ecx.wrapping_sub(2);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x44B641 => {
                fl_a = edx; fl_b = 3;
                if fl_a == fl_b { pc = 0x44B64C; continue; }
                pc = 0x44B646;
                continue;
            }
            0x44B646 => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x44B64C => {
                fl_a = esi; fl_b = 0x12;
                if fl_a != fl_b { pc = 0x44B66E; continue; }
                pc = 0x44B651;
                continue;
            }
            0x44B651 => {
                eax = self.m.r32(eax.wrapping_add(0x29608));
                fl_a = eax; fl_b = 0x61;
                if fl_a > fl_b { pc = 0x44B66E; continue; }
                pc = 0x44B65C;
                continue;
            }
            0x44B65C => {
                edx = 0x41;
                fl_a = edx; fl_b = eax;
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                eax = eax & 0xC;
                fl_a = eax; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x44B66E => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0x2A;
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

    /// WA 0x44b680 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_44b680(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x44B680, 0);
        let mut pc = 0x44B680u32;
        loop {
            match pc {
            0x44B680 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(0x88ABB0);
                fl_a = esi; fl_b = 0x3B;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x44B6A2; continue; }
                pc = 0x44B68C;
                continue;
            }
            0x44B68C => {
                ecx = 0x8779D8;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x44B696);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_46a660(&mut r) { self.gen_bt.push(0x44B696); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x44B680, 0x44B696);
                fl_a = eax; fl_b = 0x12;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x44B6A2; continue; }
                pc = 0x44B69B;
                continue;
            }
            0x44B69B => {
                eax = 0x12C;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x44B6A2 => {
                fl_a = esi; fl_b = 0x3A;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x44B6BD; continue; }
                pc = 0x44B6A7;
                continue;
            }
            0x44B6A7 => {
                fl_a = (((self.m.r8(0x88DAF1) as u32)) & 0xFF); fl_b = ((8) & 0xFF);
                if fl_a >= fl_b { pc = 0x44B69B; continue; }
                pc = 0x44B6B0;
                continue;
            }
            0x44B6B0 => {
                eax = (eax & !0xFF) | (((self.m.r8(0x88AD6D) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x44B6BD; continue; }
                pc = 0x44B6B9;
                continue;
            }
            0x44B6B9 => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((8) & 0xFF);
                if fl_a != fl_b { pc = 0x44B69B; continue; }
                pc = 0x44B6BD;
                continue;
            }
            0x44B6BD => {
                fl_a = edi; fl_b = 0x20;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x44B6C9; continue; }
                pc = 0x44B6C2;
                continue;
            }
            0x44B6C2 => {
                fl_a = esi; fl_b = 0x48;
                eax = edi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x44B6CE; continue; }
                pc = 0x44B6C9;
                continue;
            }
            0x44B6C9 => {
                eax = 0x20;
                pc = 0x44B6CE;
                continue;
            }
            0x44B6CE => {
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

}
