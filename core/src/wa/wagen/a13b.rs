//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x4ed590 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4ed590(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4ED590, 0);
        let mut pc = 0x4ED590u32;
        loop {
            match pc {
            0x4ED590 => {
                fl_a = esp; fl_b = 0x1C;
                esp = esp.wrapping_sub(0x1C);
                fl_a = self.m.r32(0x7A0860); fl_b = 0;
                if fl_a == fl_b { pc = 0x4ED649; continue; }
                pc = 0x4ED5A0;
                continue;
            }
            0x4ED5A0 => {
                eax = self.m.r32(0x6B39B8);
                fl_a = eax & eax; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(0x61A420);
                if fl_a == 0 { pc = 0x4ED5B3; continue; }
                pc = 0x4ED5B0;
                continue;
            }
            0x4ED5B0 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4ED5B3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4ED5B3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4ED590, 0x4ED5B3);
                pc = 0x4ED5B3;
                continue;
            }
            0x4ED5B3 => {
                eax = self.m.r32(0x6B32AC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4ED5BF; continue; }
                pc = 0x4ED5BC;
                continue;
            }
            0x4ED5BC => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4ED5BF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4ED5BF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4ED590, 0x4ED5BF);
                pc = 0x4ED5BF;
                continue;
            }
            0x4ED5BF => {
                fl_a = self.m.r32(0x7A0860); fl_b = 2;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a != fl_b { pc = 0x4ED5E9; continue; }
                pc = 0x4ED5C9;
                continue;
            }
            0x4ED5C9 => {
                eax = self.m.r32(0x6B3908);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4ED5E1; continue; }
                pc = 0x4ED5D2;
                continue;
            }
            0x4ED5D2 => {
                eax = self.m.r32(eax.wrapping_add(0x20));
                { let v = 0x4E424C4B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A58C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4ED5E1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4ED5E1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4ED590, 0x4ED5E1);
                pc = 0x4ED5E1;
                continue;
            }
            0x4ED5E1 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A6BC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4ED5E9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4ED5E9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4ED590, 0x4ED5E9);
                pc = 0x4ED5E9;
                continue;
            }
            0x4ED5E9 => {
                fl_a = self.m.r32(0x7A0860); fl_b = 1;
                if fl_a == fl_b { pc = 0x4ED5FB; continue; }
                pc = 0x4ED5F2;
                continue;
            }
            0x4ED5F2 => {
                fl_a = (((self.m.r8(0x6B2DD7) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x4ED629; continue; }
                pc = 0x4ED5FB;
                continue;
            }
            0x4ED5FB => {
                eax = (eax & !0xFF) | (((self.m.r8(0x6B39C0) as u32)) & 0xFF);
                ecx = (ecx & !0xFF) | (((eax & 0xFF)) & 0xFF);
                fl_a = 0; fl_b = (((ecx & 0xFF)) & 0xFF);
                ecx = (ecx & !0xFF) | ((0u32.wrapping_sub((ecx & 0xFF))) & 0xFF);
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(4);
                ecx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = 0x20A;
                ecx = ecx.wrapping_add(0x20A);
                fl_a = ecx; fl_b = addo;
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                eax = eax & 0xFFFFFFFD;
                fl_a = eax; fl_b = 0;
                let addo = 0x20A;
                eax = eax.wrapping_add(0x20A);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A5D8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4ED629);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4ED629); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4ED590, 0x4ED629);
                pc = 0x4ED629;
                continue;
            }
            0x4ED629 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xBFFB; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(0x7A0860, (0));
                let tgt = self.m.r32(0x61A618);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4ED642);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4ED642); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4ED590, 0x4ED642);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A65C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4ED649);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4ED649); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4ED590, 0x4ED649);
                pc = 0x4ED649;
                continue;
            }
            0x4ED649 => {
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

    /// WA 0x4efdc0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4efdc0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4EFDC0, 0);
        let mut pc = 0x4EFDC0u32;
        loop {
            match pc {
            0x4EFDC0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60FDAF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x18));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x14), (0));
                esi = ebp.wrapping_add(0x19888);
                self.m.w32(esp.wrapping_add(8), (esi));
                self.m.w32(esi, (0x65FC40));
                self.m.w32(esi.wrapping_add(0x54), (0x65FD8C));
                self.m.w8(esp.wrapping_add(0x14), (0x82) as u8);
                eax = self.m.r32(esi.wrapping_add(0x2B0));
                fl_a = eax; fl_b = 0x10;
                eax = eax.wrapping_sub(0x10);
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
                if (fl_a as i32) > 0 { pc = 0x4EFE22; continue; }
                pc = 0x4EFE18;
                continue;
            }
            0x4EFE18 => {
                ecx = self.m.r32(eax);
                edx = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(4));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4EFE22);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4EFE22); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4EFE22);
                pc = 0x4EFE22;
                continue;
            }
            0x4EFE22 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(esp.wrapping_add(0x18), (0x81) as u8);
                edi = 0x64E5BC;
                ecx = esi;
                self.m.w32(esi, (0x644210));
                self.m.w32(esi.wrapping_add(0x54), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4EFE3D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_404c00(&mut r) { self.gen_bt.push(0x4EFE3D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4EFE3D);
                esi = ebp.wrapping_add(0x195D4);
                self.m.w32(esp.wrapping_add(0xC), (esi));
                self.m.w32(esi, (0x65FC40));
                self.m.w32(esi.wrapping_add(0x54), (0x65FD8C));
                self.m.w8(esp.wrapping_add(0x18), (0x83) as u8);
                eax = self.m.r32(esi.wrapping_add(0x2B0));
                fl_a = eax; fl_b = 0x10;
                eax = eax.wrapping_sub(0x10);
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
                if (fl_a as i32) > 0 { pc = 0x4EFE7B; continue; }
                pc = 0x4EFE71;
                continue;
            }
            0x4EFE71 => {
                ecx = self.m.r32(eax);
                edx = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(4));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4EFE7B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4EFE7B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4EFE7B);
                pc = 0x4EFE7B;
                continue;
            }
            0x4EFE7B => {
                self.m.w8(esp.wrapping_add(0x18), (0x80) as u8);
                ecx = esi;
                self.m.w32(esi, (0x644210));
                self.m.w32(esi.wrapping_add(0x54), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4EFE90);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_404c00(&mut r) { self.gen_bt.push(0x4EFE90); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4EFE90);
                esi = ebp.wrapping_add(0x19484);
                edi = 0x65F40C;
                self.m.w32(esp.wrapping_add(0xC), (esi));
                self.m.w32(esi, (0x65F2C0));
                self.m.w32(esi.wrapping_add(0x54), (edi));
                self.m.w8(esp.wrapping_add(0x18), (0x84) as u8);
                eax = self.m.r32(esi.wrapping_add(0x14C));
                fl_a = eax; fl_b = 0x10;
                eax = eax.wrapping_sub(0x10);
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
                if (fl_a as i32) > 0 { pc = 0x4EFECF; continue; }
                pc = 0x4EFEC5;
                continue;
            }
            0x4EFEC5 => {
                ecx = self.m.r32(eax);
                edx = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(4));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4EFECF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4EFECF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4EFECF);
                pc = 0x4EFECF;
                continue;
            }
            0x4EFECF => {
                ecx = esi;
                self.m.w8(esp.wrapping_add(0x18), (0x7F) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4EFEDB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_404c00(&mut r) { self.gen_bt.push(0x4EFEDB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4EFEDB);
                esi = ebp.wrapping_add(0x19334);
                self.m.w32(esp.wrapping_add(0xC), (esi));
                self.m.w32(esi, (0x65F2C0));
                self.m.w32(esi.wrapping_add(0x54), (edi));
                self.m.w8(esp.wrapping_add(0x18), (0x85) as u8);
                eax = self.m.r32(esi.wrapping_add(0x14C));
                fl_a = eax; fl_b = 0x10;
                eax = eax.wrapping_sub(0x10);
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
                if (fl_a as i32) > 0 { pc = 0x4EFF15; continue; }
                pc = 0x4EFF0B;
                continue;
            }
            0x4EFF0B => {
                ecx = self.m.r32(eax);
                edx = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(4));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4EFF15);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4EFF15); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4EFF15);
                pc = 0x4EFF15;
                continue;
            }
            0x4EFF15 => {
                ecx = esi;
                self.m.w8(esp.wrapping_add(0x18), (0x7E) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4EFF21);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_404c00(&mut r) { self.gen_bt.push(0x4EFF21); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4EFF21);
                ecx = ebp.wrapping_add(0x1921C);
                self.m.w8(esp.wrapping_add(0x18), (0x7D) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4EFF31);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4EFF31); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4EFF31);
                ecx = ebp.wrapping_add(0x19104);
                self.m.w8(esp.wrapping_add(0x18), (0x7C) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4EFF41);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4EFF41); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4EFF41);
                ecx = ebp.wrapping_add(0x18FEC);
                self.m.w8(esp.wrapping_add(0x18), (0x7B) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4EFF51);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4EFF51); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4EFF51);
                ecx = ebp.wrapping_add(0x18ED4);
                self.m.w8(esp.wrapping_add(0x18), (0x7A) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4EFF61);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4EFF61); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4EFF61);
                ecx = ebp.wrapping_add(0x18DBC);
                self.m.w8(esp.wrapping_add(0x18), (0x79) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4EFF71);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4EFF71); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4EFF71);
                ecx = ebp.wrapping_add(0x18CA4);
                self.m.w8(esp.wrapping_add(0x18), (0x78) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4EFF81);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4EFF81); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4EFF81);
                ecx = ebp.wrapping_add(0x18B8C);
                self.m.w8(esp.wrapping_add(0x18), (0x77) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4EFF91);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4EFF91); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4EFF91);
                ecx = ebp.wrapping_add(0x18A74);
                self.m.w8(esp.wrapping_add(0x18), (0x76) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4EFFA1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4EFFA1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4EFFA1);
                ecx = ebp.wrapping_add(0x1895C);
                self.m.w8(esp.wrapping_add(0x18), (0x75) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4EFFB1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4EFFB1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4EFFB1);
                ecx = ebp.wrapping_add(0x18844);
                self.m.w8(esp.wrapping_add(0x18), (0x74) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4EFFC1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4EFFC1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4EFFC1);
                ecx = ebp.wrapping_add(0x1872C);
                self.m.w8(esp.wrapping_add(0x18), (0x73) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4EFFD1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4EFFD1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4EFFD1);
                ecx = ebp.wrapping_add(0x18614);
                self.m.w8(esp.wrapping_add(0x18), (0x72) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4EFFE1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4EFFE1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4EFFE1);
                ecx = ebp.wrapping_add(0x184FC);
                self.m.w8(esp.wrapping_add(0x18), (0x71) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4EFFF1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4EFFF1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4EFFF1);
                ecx = ebp.wrapping_add(0x183E4);
                self.m.w8(esp.wrapping_add(0x18), (0x70) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0001);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4F0001); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0001);
                ecx = ebp.wrapping_add(0x182CC);
                self.m.w8(esp.wrapping_add(0x18), (0x6F) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0011);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4F0011); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0011);
                ecx = ebp.wrapping_add(0x181B4);
                self.m.w8(esp.wrapping_add(0x18), (0x6E) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0021);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4F0021); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0021);
                ecx = ebp.wrapping_add(0x1809C);
                self.m.w8(esp.wrapping_add(0x18), (0x6D) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0031);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4F0031); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0031);
                ecx = ebp.wrapping_add(0x17F84);
                self.m.w8(esp.wrapping_add(0x18), (0x6C) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0041);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4F0041); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0041);
                ecx = ebp.wrapping_add(0x17E6C);
                self.m.w8(esp.wrapping_add(0x18), (0x6B) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0051);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4F0051); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0051);
                ecx = ebp.wrapping_add(0x17D54);
                self.m.w8(esp.wrapping_add(0x18), (0x6A) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0061);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4F0061); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0061);
                ecx = ebp.wrapping_add(0x17C3C);
                self.m.w8(esp.wrapping_add(0x18), (0x69) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0071);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4F0071); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0071);
                ecx = ebp.wrapping_add(0x17B24);
                self.m.w8(esp.wrapping_add(0x18), (0x68) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0081);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4F0081); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0081);
                ecx = ebp.wrapping_add(0x17A0C);
                self.m.w8(esp.wrapping_add(0x18), (0x67) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0091);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4F0091); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0091);
                ecx = ebp.wrapping_add(0x178F4);
                self.m.w8(esp.wrapping_add(0x18), (0x66) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F00A1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4F00A1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F00A1);
                ecx = ebp.wrapping_add(0x177DC);
                self.m.w8(esp.wrapping_add(0x18), (0x65) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F00B1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4F00B1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F00B1);
                ecx = ebp.wrapping_add(0x176C4);
                self.m.w8(esp.wrapping_add(0x18), (0x64) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F00C1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4F00C1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F00C1);
                ecx = ebp.wrapping_add(0x175AC);
                self.m.w8(esp.wrapping_add(0x18), (0x63) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F00D1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4F00D1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F00D1);
                ecx = ebp.wrapping_add(0x17494);
                self.m.w8(esp.wrapping_add(0x18), (0x62) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F00E1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4F00E1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F00E1);
                ecx = ebp.wrapping_add(0x1737C);
                self.m.w8(esp.wrapping_add(0x18), (0x61) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F00F1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4F00F1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F00F1);
                ecx = ebp.wrapping_add(0x17264);
                self.m.w8(esp.wrapping_add(0x18), (0x60) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0101);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4F0101); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0101);
                ecx = ebp.wrapping_add(0x1714C);
                self.m.w8(esp.wrapping_add(0x18), (0x5F) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0111);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4F0111); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0111);
                ecx = ebp.wrapping_add(0x17034);
                self.m.w8(esp.wrapping_add(0x18), (0x5E) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0121);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4F0121); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0121);
                ecx = ebp.wrapping_add(0x16F1C);
                self.m.w8(esp.wrapping_add(0x18), (0x5D) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0131);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4F0131); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0131);
                ecx = ebp.wrapping_add(0x16E04);
                self.m.w8(esp.wrapping_add(0x18), (0x5C) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0141);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4F0141); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0141);
                ecx = ebp.wrapping_add(0x16CEC);
                self.m.w8(esp.wrapping_add(0x18), (0x5B) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0151);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4F0151); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0151);
                ecx = ebp.wrapping_add(0x16BD4);
                self.m.w8(esp.wrapping_add(0x18), (0x5A) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0161);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4F0161); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0161);
                ecx = ebp.wrapping_add(0x16ABC);
                self.m.w8(esp.wrapping_add(0x18), (0x59) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0171);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4F0171); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0171);
                ecx = ebp.wrapping_add(0x169A4);
                self.m.w8(esp.wrapping_add(0x18), (0x58) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0181);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4F0181); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0181);
                ecx = ebp.wrapping_add(0x1688C);
                self.m.w8(esp.wrapping_add(0x18), (0x57) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0191);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4F0191); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0191);
                ecx = ebp.wrapping_add(0x16774);
                self.m.w8(esp.wrapping_add(0x18), (0x56) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F01A1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4F01A1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F01A1);
                ecx = ebp.wrapping_add(0x1665C);
                self.m.w8(esp.wrapping_add(0x18), (0x55) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F01B1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4F01B1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F01B1);
                ecx = ebp.wrapping_add(0x16544);
                self.m.w8(esp.wrapping_add(0x18), (0x54) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F01C1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4F01C1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F01C1);
                ecx = ebp.wrapping_add(0x1642C);
                self.m.w8(esp.wrapping_add(0x18), (0x53) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F01D1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4F01D1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F01D1);
                ecx = ebp.wrapping_add(0x16314);
                self.m.w8(esp.wrapping_add(0x18), (0x52) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F01E1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4F01E1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F01E1);
                ecx = ebp.wrapping_add(0x161FC);
                self.m.w8(esp.wrapping_add(0x18), (0x51) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F01F1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4F01F1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F01F1);
                ecx = ebp.wrapping_add(0x160E4);
                self.m.w8(esp.wrapping_add(0x18), (0x50) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0201);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4F0201); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0201);
                ecx = ebp.wrapping_add(0x15FCC);
                self.m.w8(esp.wrapping_add(0x18), (0x4F) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0211);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4F0211); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0211);
                ecx = ebp.wrapping_add(0x15EB4);
                self.m.w8(esp.wrapping_add(0x18), (0x4E) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0221);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4F0221); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0221);
                ecx = ebp.wrapping_add(0x15D9C);
                self.m.w8(esp.wrapping_add(0x18), (0x4D) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0231);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4F0231); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0231);
                ecx = ebp.wrapping_add(0x15C84);
                self.m.w8(esp.wrapping_add(0x18), (0x4C) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0241);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4F0241); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0241);
                ecx = ebp.wrapping_add(0x15B6C);
                self.m.w8(esp.wrapping_add(0x18), (0x4B) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0251);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4F0251); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0251);
                ecx = ebp.wrapping_add(0x15A54);
                self.m.w8(esp.wrapping_add(0x18), (0x4A) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0261);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4F0261); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0261);
                ecx = ebp.wrapping_add(0x1593C);
                self.m.w8(esp.wrapping_add(0x18), (0x49) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0271);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4F0271); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0271);
                ecx = ebp.wrapping_add(0x15824);
                self.m.w8(esp.wrapping_add(0x18), (0x48) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0281);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4F0281); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0281);
                ecx = ebp.wrapping_add(0x1570C);
                self.m.w8(esp.wrapping_add(0x18), (0x47) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0291);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4F0291); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0291);
                ecx = ebp.wrapping_add(0x155F4);
                self.m.w8(esp.wrapping_add(0x18), (0x46) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F02A1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4F02A1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F02A1);
                ecx = ebp.wrapping_add(0x154DC);
                self.m.w8(esp.wrapping_add(0x18), (0x45) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F02B1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4F02B1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F02B1);
                ecx = ebp.wrapping_add(0x153C4);
                self.m.w8(esp.wrapping_add(0x18), (0x44) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F02C1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4c5450(&mut r) { self.gen_bt.push(0x4F02C1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F02C1);
                esi = ebp.wrapping_add(0x15274);
                self.m.w32(esp.wrapping_add(0xC), (esi));
                self.m.w32(esi, (0x65F2C0));
                self.m.w32(esi.wrapping_add(0x54), (edi));
                self.m.w8(esp.wrapping_add(0x18), (0x86) as u8);
                eax = self.m.r32(esi.wrapping_add(0x14C));
                fl_a = eax; fl_b = 0x10;
                eax = eax.wrapping_sub(0x10);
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
                if (fl_a as i32) > 0 { pc = 0x4F02FB; continue; }
                pc = 0x4F02F1;
                continue;
            }
            0x4F02F1 => {
                ecx = self.m.r32(eax);
                edx = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(4));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F02FB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F02FB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F02FB);
                pc = 0x4F02FB;
                continue;
            }
            0x4F02FB => {
                ecx = esi;
                self.m.w8(esp.wrapping_add(0x18), (0x43) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0307);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_404c00(&mut r) { self.gen_bt.push(0x4F0307); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0307);
                esi = ebp.wrapping_add(0x15164);
                self.m.w32(esp.wrapping_add(0xC), (esi));
                self.m.w32(esi, (0x6512B0));
                self.m.w32(esi.wrapping_add(0x54), (0x6513FC));
                self.m.w8(esp.wrapping_add(0x18), (0x87) as u8);
                eax = self.m.r32(esi.wrapping_add(0x10C));
                fl_a = eax; fl_b = 0x10;
                eax = eax.wrapping_sub(0x10);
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
                if (fl_a as i32) > 0 { pc = 0x4F0345; continue; }
                pc = 0x4F033B;
                continue;
            }
            0x4F033B => {
                ecx = self.m.r32(eax);
                edx = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(4));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0345);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F0345); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0345);
                pc = 0x4F0345;
                continue;
            }
            0x4F0345 => {
                ecx = esi;
                self.m.w8(esp.wrapping_add(0x18), (0x42) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0351);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4256f0(&mut r) { self.gen_bt.push(0x4F0351); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0351);
                esi = ebp.wrapping_add(0x15014);
                self.m.w32(esp.wrapping_add(0xC), (esi));
                self.m.w32(esi, (0x65F2C0));
                self.m.w32(esi.wrapping_add(0x54), (edi));
                self.m.w8(esp.wrapping_add(0x18), (0x88) as u8);
                eax = self.m.r32(esi.wrapping_add(0x14C));
                fl_a = eax; fl_b = 0x10;
                eax = eax.wrapping_sub(0x10);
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
                if (fl_a as i32) > 0 { pc = 0x4F038B; continue; }
                pc = 0x4F0381;
                continue;
            }
            0x4F0381 => {
                ecx = self.m.r32(eax);
                edx = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(4));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F038B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F038B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F038B);
                pc = 0x4F038B;
                continue;
            }
            0x4F038B => {
                ecx = esi;
                self.m.w8(esp.wrapping_add(0x18), (0x41) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0397);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_404c00(&mut r) { self.gen_bt.push(0x4F0397); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0397);
                esi = ebp.wrapping_add(0x14EC4);
                self.m.w32(esp.wrapping_add(0xC), (esi));
                self.m.w32(esi, (0x65F2C0));
                self.m.w32(esi.wrapping_add(0x54), (edi));
                self.m.w8(esp.wrapping_add(0x18), (0x89) as u8);
                eax = self.m.r32(esi.wrapping_add(0x14C));
                fl_a = eax; fl_b = 0x10;
                eax = eax.wrapping_sub(0x10);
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
                if (fl_a as i32) > 0 { pc = 0x4F03D1; continue; }
                pc = 0x4F03C7;
                continue;
            }
            0x4F03C7 => {
                ecx = self.m.r32(eax);
                edx = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(4));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F03D1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F03D1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F03D1);
                pc = 0x4F03D1;
                continue;
            }
            0x4F03D1 => {
                ecx = esi;
                self.m.w8(esp.wrapping_add(0x18), (0x40) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F03DD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_404c00(&mut r) { self.gen_bt.push(0x4F03DD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F03DD);
                esi = ebp.wrapping_add(0x14D74);
                self.m.w32(esp.wrapping_add(0xC), (esi));
                self.m.w32(esi, (0x65F2C0));
                self.m.w32(esi.wrapping_add(0x54), (edi));
                self.m.w8(esp.wrapping_add(0x18), (0x8A) as u8);
                eax = self.m.r32(esi.wrapping_add(0x14C));
                fl_a = eax; fl_b = 0x10;
                eax = eax.wrapping_sub(0x10);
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
                if (fl_a as i32) > 0 { pc = 0x4F0417; continue; }
                pc = 0x4F040D;
                continue;
            }
            0x4F040D => {
                ecx = self.m.r32(eax);
                edx = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(4));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0417);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F0417); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0417);
                pc = 0x4F0417;
                continue;
            }
            0x4F0417 => {
                ecx = esi;
                self.m.w8(esp.wrapping_add(0x18), (0x3F) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0423);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_404c00(&mut r) { self.gen_bt.push(0x4F0423); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0423);
                ecx = ebp.wrapping_add(0x14A78);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(esp.wrapping_add(0x1C), (0x3E) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0434);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_440db0(&mut r) { self.gen_bt.push(0x4F0434); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0434);
                ecx = ebp.wrapping_add(0x144E8);
                self.m.w8(esp.wrapping_add(0x18), (0x3D) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0444);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F0444); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0444);
                ecx = ebp.wrapping_add(0x13F58);
                self.m.w8(esp.wrapping_add(0x18), (0x3C) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0454);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F0454); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0454);
                ecx = ebp.wrapping_add(0x139C8);
                self.m.w8(esp.wrapping_add(0x18), (0x3B) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0464);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F0464); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0464);
                ecx = ebp.wrapping_add(0x13438);
                self.m.w8(esp.wrapping_add(0x18), (0x3A) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0474);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F0474); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0474);
                ecx = ebp.wrapping_add(0x12EA8);
                self.m.w8(esp.wrapping_add(0x18), (0x39) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0484);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F0484); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0484);
                ecx = ebp.wrapping_add(0x12918);
                self.m.w8(esp.wrapping_add(0x18), (0x38) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0494);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F0494); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0494);
                ecx = ebp.wrapping_add(0x12388);
                self.m.w8(esp.wrapping_add(0x18), (0x37) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F04A4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F04A4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F04A4);
                ecx = ebp.wrapping_add(0x11DF8);
                self.m.w8(esp.wrapping_add(0x18), (0x36) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F04B4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F04B4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F04B4);
                ecx = ebp.wrapping_add(0x11868);
                self.m.w8(esp.wrapping_add(0x18), (0x35) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F04C4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F04C4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F04C4);
                ecx = ebp.wrapping_add(0x112D8);
                self.m.w8(esp.wrapping_add(0x18), (0x34) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F04D4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F04D4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F04D4);
                ecx = ebp.wrapping_add(0x10D48);
                self.m.w8(esp.wrapping_add(0x18), (0x33) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F04E4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F04E4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F04E4);
                ecx = ebp.wrapping_add(0x107B8);
                self.m.w8(esp.wrapping_add(0x18), (0x32) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F04F4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F04F4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F04F4);
                ecx = ebp.wrapping_add(0x10228);
                self.m.w8(esp.wrapping_add(0x18), (0x31) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0504);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F0504); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0504);
                ecx = ebp.wrapping_add(0xFC98);
                self.m.w8(esp.wrapping_add(0x18), (0x30) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0514);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F0514); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0514);
                ecx = ebp.wrapping_add(0xF708);
                self.m.w8(esp.wrapping_add(0x18), (0x2F) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0524);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F0524); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0524);
                ecx = ebp.wrapping_add(0xF178);
                self.m.w8(esp.wrapping_add(0x18), (0x2E) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0534);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F0534); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0534);
                ecx = ebp.wrapping_add(0xEBE8);
                self.m.w8(esp.wrapping_add(0x18), (0x2D) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0544);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F0544); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0544);
                ecx = ebp.wrapping_add(0xE658);
                self.m.w8(esp.wrapping_add(0x18), (0x2C) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0554);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F0554); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0554);
                ecx = ebp.wrapping_add(0xE0C8);
                self.m.w8(esp.wrapping_add(0x18), (0x2B) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0564);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F0564); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0564);
                ecx = ebp.wrapping_add(0xDB38);
                self.m.w8(esp.wrapping_add(0x18), (0x2A) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0574);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F0574); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0574);
                ecx = ebp.wrapping_add(0xD5A8);
                self.m.w8(esp.wrapping_add(0x18), (0x29) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0584);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F0584); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0584);
                ecx = ebp.wrapping_add(0xD018);
                self.m.w8(esp.wrapping_add(0x18), (0x28) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0594);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F0594); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0594);
                ecx = ebp.wrapping_add(0xCA88);
                self.m.w8(esp.wrapping_add(0x18), (0x27) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F05A4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F05A4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F05A4);
                ecx = ebp.wrapping_add(0xC4F8);
                self.m.w8(esp.wrapping_add(0x18), (0x26) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F05B4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F05B4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F05B4);
                self.m.w8(esp.wrapping_add(0x18), (0x25) as u8);
                ecx = ebp.wrapping_add(0xBF68);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F05C4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F05C4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F05C4);
                ecx = ebp.wrapping_add(0xB9D8);
                self.m.w8(esp.wrapping_add(0x18), (0x24) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F05D4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F05D4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F05D4);
                ecx = ebp.wrapping_add(0xB448);
                self.m.w8(esp.wrapping_add(0x18), (0x23) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F05E4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F05E4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F05E4);
                ecx = ebp.wrapping_add(0xAEB8);
                self.m.w8(esp.wrapping_add(0x18), (0x22) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F05F4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F05F4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F05F4);
                ecx = ebp.wrapping_add(0xA928);
                self.m.w8(esp.wrapping_add(0x18), (0x21) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0604);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F0604); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0604);
                ecx = ebp.wrapping_add(0xA398);
                self.m.w8(esp.wrapping_add(0x18), (0x20) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0614);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F0614); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0614);
                ecx = ebp.wrapping_add(0x9E08);
                self.m.w8(esp.wrapping_add(0x18), (0x1F) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0624);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F0624); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0624);
                ecx = ebp.wrapping_add(0x9878);
                self.m.w8(esp.wrapping_add(0x18), (0x1E) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0634);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F0634); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0634);
                ecx = ebp.wrapping_add(0x92E8);
                self.m.w8(esp.wrapping_add(0x18), (0x1D) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0644);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F0644); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0644);
                ecx = ebp.wrapping_add(0x8D58);
                self.m.w8(esp.wrapping_add(0x18), (0x1C) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0654);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F0654); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0654);
                ecx = ebp.wrapping_add(0x87C8);
                self.m.w8(esp.wrapping_add(0x18), (0x1B) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0664);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F0664); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0664);
                ecx = ebp.wrapping_add(0x8238);
                self.m.w8(esp.wrapping_add(0x18), (0x1A) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0674);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F0674); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0674);
                ecx = ebp.wrapping_add(0x7CA8);
                self.m.w8(esp.wrapping_add(0x18), (0x19) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0684);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F0684); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0684);
                ecx = ebp.wrapping_add(0x7718);
                self.m.w8(esp.wrapping_add(0x18), (0x18) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0694);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F0694); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0694);
                ecx = ebp.wrapping_add(0x7188);
                self.m.w8(esp.wrapping_add(0x18), (0x17) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F06A4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F06A4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F06A4);
                ecx = ebp.wrapping_add(0x6BF8);
                self.m.w8(esp.wrapping_add(0x18), (0x16) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F06B4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F06B4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F06B4);
                ecx = ebp.wrapping_add(0x6668);
                self.m.w8(esp.wrapping_add(0x18), (0x15) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F06C4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F06C4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F06C4);
                ecx = ebp.wrapping_add(0x60D8);
                self.m.w8(esp.wrapping_add(0x18), (0x14) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F06D4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F06D4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F06D4);
                ecx = ebp.wrapping_add(0x5B48);
                self.m.w8(esp.wrapping_add(0x18), (0x13) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F06E4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F06E4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F06E4);
                ecx = ebp.wrapping_add(0x55B8);
                self.m.w8(esp.wrapping_add(0x18), (0x12) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F06F4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F06F4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F06F4);
                ecx = ebp.wrapping_add(0x5028);
                self.m.w8(esp.wrapping_add(0x18), (0x11) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0704);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F0704); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0704);
                ecx = ebp.wrapping_add(0x4A98);
                self.m.w8(esp.wrapping_add(0x18), (0x10) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0714);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F0714); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0714);
                ecx = ebp.wrapping_add(0x4508);
                self.m.w8(esp.wrapping_add(0x18), (0xF) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0724);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F0724); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0724);
                ecx = ebp.wrapping_add(0x3F78);
                self.m.w8(esp.wrapping_add(0x18), (0xE) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0734);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F0734); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0734);
                ecx = ebp.wrapping_add(0x39E8);
                self.m.w8(esp.wrapping_add(0x18), (0xD) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0744);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F0744); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0744);
                ecx = ebp.wrapping_add(0x3458);
                self.m.w8(esp.wrapping_add(0x18), (0xC) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0754);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F0754); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0754);
                ecx = ebp.wrapping_add(0x2EC8);
                self.m.w8(esp.wrapping_add(0x18), (0xB) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0764);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F0764); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0764);
                self.m.w8(esp.wrapping_add(0x18), (0xA) as u8);
                ecx = ebp.wrapping_add(0x2938);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0774);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F0774); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0774);
                ecx = ebp.wrapping_add(0x23A8);
                self.m.w8(esp.wrapping_add(0x18), (9) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0784);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F0784); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0784);
                ecx = ebp.wrapping_add(0x1E18);
                self.m.w8(esp.wrapping_add(0x18), (8) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0794);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F0794); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0794);
                ecx = ebp.wrapping_add(0x1888);
                self.m.w8(esp.wrapping_add(0x18), (7) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F07A4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F07A4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F07A4);
                ecx = ebp.wrapping_add(0x12F8);
                self.m.w8(esp.wrapping_add(0x18), (6) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F07B4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F07B4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F07B4);
                ecx = ebp.wrapping_add(0xD68);
                self.m.w8(esp.wrapping_add(0x18), (5) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F07C4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F07C4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F07C4);
                ecx = ebp.wrapping_add(0x7D8);
                self.m.w8(esp.wrapping_add(0x18), (4) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F07D4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F07D4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F07D4);
                ecx = ebp.wrapping_add(0x248);
                self.m.w8(esp.wrapping_add(0x18), (3) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F07E4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ce690(&mut r) { self.gen_bt.push(0x4F07E4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F07E4);
                esi = ebp.wrapping_add(0x158);
                self.m.w8(esp.wrapping_add(0x18), (2) as u8);
                edi = esp.wrapping_add(0xC);
                self.m.w32(esi, (0x651CC8));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F07FE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_599670(&mut r) { self.gen_bt.push(0x4F07FE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F07FE);
                esi = ebp.wrapping_add(0x150);
                self.m.w8(esp.wrapping_add(0x18), (1) as u8);
                edi = esp.wrapping_add(0xC);
                self.m.w32(esi, (0x651CC8));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0818);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_599670(&mut r) { self.gen_bt.push(0x4F0818); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0818);
                self.m.w8(esp.wrapping_add(0x18), (0) as u8);
                ecx = self.m.r32(ebp.wrapping_add(0x144));
                fl_a = ecx & ecx; fl_b = 0;
                self.m.w32(ebp.wrapping_add(0x140), (0x643F64));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x4F083A; continue; }
                pc = 0x4F0832;
                continue;
            }
            0x4F0832 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F083A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F083A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F083A);
                pc = 0x4F083A;
                continue;
            }
            0x4F083A => {
                ecx = ebp;
                self.m.w32(esp.wrapping_add(0x14), (0xFFFFFFFF));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F0849);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_40fb70(&mut r) { self.gen_bt.push(0x4F0849); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4EFDC0, 0x4F0849);
                ecx = self.m.r32(esp.wrapping_add(0xC));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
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
