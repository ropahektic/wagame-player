//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x429610 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_429610(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x429610, 0);
        let mut pc = 0x429610u32;
        loop {
            match pc {
            0x429610 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60CC10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x18));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x14), (0));
                edi = esi.wrapping_add(0x153C);
                self.m.w32(esp.wrapping_add(8), (edi));
                self.m.w32(edi, (0x64F380));
                self.m.w32(edi.wrapping_add(0x54), (0x64F4B4));
                self.m.w8(esp.wrapping_add(0x14), (0x11) as u8);
                eax = self.m.r32(edi.wrapping_add(0x108));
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
                if (fl_a as i32) > 0 { pc = 0x429672; continue; }
                pc = 0x429668;
                continue;
            }
            0x429668 => {
                ecx = self.m.r32(eax);
                edx = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(4));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x429672);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x429672); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x429610, 0x429672);
                pc = 0x429672;
                continue;
            }
            0x429672 => {
                ecx = edi;
                self.m.w8(esp.wrapping_add(0x14), (0x10) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42967E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_426070(&mut r) { self.gen_bt.push(0x42967E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x429610, 0x42967E);
                ecx = esi.wrapping_add(0x1430);
                self.m.w8(esp.wrapping_add(0x14), (0xF) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42968E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4256f0(&mut r) { self.gen_bt.push(0x42968E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x429610, 0x42968E);
                ecx = esi.wrapping_add(0x12F0);
                self.m.w8(esp.wrapping_add(0x14), (0xE) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42969E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_404c00(&mut r) { self.gen_bt.push(0x42969E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x429610, 0x42969E);
                ecx = esi.wrapping_add(0x11E4);
                self.m.w8(esp.wrapping_add(0x14), (0xD) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4296AE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4256f0(&mut r) { self.gen_bt.push(0x4296AE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x429610, 0x4296AE);
                ecx = esi.wrapping_add(0x109C);
                self.m.w8(esp.wrapping_add(0x14), (0xC) as u8);
                edi = 0x65FAC4;
                self.m.w32(ecx, (0x65F978));
                self.m.w32(ecx.wrapping_add(0x54), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4296CC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_404c00(&mut r) { self.gen_bt.push(0x4296CC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x429610, 0x4296CC);
                ecx = esi.wrapping_add(0xF54);
                self.m.w8(esp.wrapping_add(0x14), (0xB) as u8);
                self.m.w32(ecx, (0x65F978));
                self.m.w32(ecx.wrapping_add(0x54), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4296E5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_404c00(&mut r) { self.gen_bt.push(0x4296E5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x429610, 0x4296E5);
                ecx = esi.wrapping_add(0xE0C);
                self.m.w8(esp.wrapping_add(0x14), (0xA) as u8);
                self.m.w32(ecx, (0x65F978));
                self.m.w32(ecx.wrapping_add(0x54), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4296FE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_404c00(&mut r) { self.gen_bt.push(0x4296FE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x429610, 0x4296FE);
                ecx = esi.wrapping_add(0xCC4);
                self.m.w8(esp.wrapping_add(0x14), (9) as u8);
                self.m.w32(ecx, (0x65F978));
                self.m.w32(ecx.wrapping_add(0x54), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x429717);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_404c00(&mut r) { self.gen_bt.push(0x429717); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x429610, 0x429717);
                ecx = esi.wrapping_add(0xB7C);
                self.m.w8(esp.wrapping_add(0x14), (8) as u8);
                self.m.w32(ecx, (0x65F978));
                self.m.w32(ecx.wrapping_add(0x54), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x429730);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_404c00(&mut r) { self.gen_bt.push(0x429730); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x429610, 0x429730);
                ecx = esi.wrapping_add(0xA34);
                self.m.w8(esp.wrapping_add(0x14), (7) as u8);
                self.m.w32(ecx, (0x65F978));
                self.m.w32(ecx.wrapping_add(0x54), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x429749);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_404c00(&mut r) { self.gen_bt.push(0x429749); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x429610, 0x429749);
                ecx = esi.wrapping_add(0x8EC);
                self.m.w8(esp.wrapping_add(0x14), (6) as u8);
                self.m.w32(ecx, (0x65F978));
                self.m.w32(ecx.wrapping_add(0x54), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x429762);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_404c00(&mut r) { self.gen_bt.push(0x429762); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x429610, 0x429762);
                ecx = esi.wrapping_add(0x7A4);
                self.m.w8(esp.wrapping_add(0x14), (5) as u8);
                self.m.w32(ecx, (0x65F978));
                self.m.w32(ecx.wrapping_add(0x54), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42977B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_404c00(&mut r) { self.gen_bt.push(0x42977B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x429610, 0x42977B);
                ecx = esi.wrapping_add(0x65C);
                self.m.w8(esp.wrapping_add(0x14), (4) as u8);
                self.m.w32(ecx, (0x65F978));
                self.m.w32(ecx.wrapping_add(0x54), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x429794);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_404c00(&mut r) { self.gen_bt.push(0x429794); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x429610, 0x429794);
                ecx = esi.wrapping_add(0x514);
                self.m.w8(esp.wrapping_add(0x14), (3) as u8);
                self.m.w32(ecx, (0x65F978));
                self.m.w32(ecx.wrapping_add(0x54), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4297AD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_404c00(&mut r) { self.gen_bt.push(0x4297AD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x429610, 0x4297AD);
                ecx = esi.wrapping_add(0x3CC);
                self.m.w8(esp.wrapping_add(0x14), (2) as u8);
                self.m.w32(ecx, (0x65F978));
                self.m.w32(ecx.wrapping_add(0x54), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4297C6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_404c00(&mut r) { self.gen_bt.push(0x4297C6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x429610, 0x4297C6);
                ecx = esi.wrapping_add(0x284);
                self.m.w8(esp.wrapping_add(0x14), (1) as u8);
                self.m.w32(ecx, (0x65F978));
                self.m.w32(ecx.wrapping_add(0x54), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4297DF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_404c00(&mut r) { self.gen_bt.push(0x4297DF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x429610, 0x4297DF);
                ecx = esi.wrapping_add(0x13C);
                self.m.w8(esp.wrapping_add(0x14), (0) as u8);
                self.m.w32(ecx, (0x65F978));
                self.m.w32(ecx.wrapping_add(0x54), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4297F8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_404c00(&mut r) { self.gen_bt.push(0x4297F8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x429610, 0x4297F8);
                ecx = esi;
                self.m.w32(esp.wrapping_add(0x14), (0xFFFFFFFF));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x429807);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_40fb70(&mut r) { self.gen_bt.push(0x429807); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x429610, 0x429807);
                ecx = self.m.r32(esp.wrapping_add(0xC));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x42a530 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_42a530(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x42A530, 0);
        let mut pc = 0x42A530u32;
        loop {
            match pc {
            0x42A530 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                edx = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                fl_a = edi & edi; fl_b = 0;
                eax = self.m.r32(ebp.wrapping_add(0x10));
                self.m.w32(esi.wrapping_add(0x24), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x14));
                self.m.w32(esi.wrapping_add(0x28), (edx));
                self.m.w32(esi.wrapping_add(0x2C), (ecx));
                self.m.w32(esi.wrapping_add(0x30), (eax));
                if fl_a != 0 { pc = 0x42A55F; continue; }
                pc = 0x42A55A;
                continue;
            }
            0x42A55A => {
                edi = self.m.r32(esi.wrapping_add(8));
                pc = 0x42A56F;
                continue;
            }
            0x42A55F => {
                fl_a = edi; fl_b = 1;
                if fl_a != fl_b { pc = 0x42A569; continue; }
                pc = 0x42A564;
                continue;
            }
            0x42A564 => {
                edi = self.m.r32(esi.wrapping_add(0xC));
                pc = 0x42A56F;
                continue;
            }
            0x42A569 => {
                edx = self.m.r32(esi.wrapping_add(0xC));
                self.m.w32(esi.wrapping_add(8), (edx));
                pc = 0x42A56F;
                continue;
            }
            0x42A56F => {
                eax = edi;
                ebx = eax.wrapping_add(1);
                pc = 0x42A574;
                continue;
            }
            0x42A574 => {
                edx = (edx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x42A574; continue; }
                pc = 0x42A57D;
                continue;
            }
            0x42A57D => {
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                fl_a = eax; fl_b = 1;
                if fl_a >= fl_b { pc = 0x42A58B; continue; }
                pc = 0x42A584;
                continue;
            }
            0x42A584 => {
                self.m.w32(esi.wrapping_add(8), (0x64C6D4));
                pc = 0x42A58B;
                continue;
            }
            0x42A58B => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x34)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                self.m.w32(esi.wrapping_add(0xC), (edi));
                self.m.w32(esp.wrapping_add(0x10), (0));
                if fl_a == fl_b { pc = 0x42A5CC; continue; }
                pc = 0x42A59C;
                continue;
            }
            0x42A59C => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x64C6D4;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x18; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6AC6A8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 2;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42A5C0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4273e0(&mut r) { self.gen_bt.push(0x42A5C0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x42A530, 0x42A5C0);
                self.m.w32(ebp.wrapping_add(0x10), (0x200));
                pc = 0x42A668;
                continue;
            }
            0x42A5CC => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x36)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x42A643; continue; }
                pc = 0x42A5D2;
                continue;
            }
            0x42A5D2 => {
                ecx = 1;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x27D;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6AC6D0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 4;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42A5FB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4273e0(&mut r) { self.gen_bt.push(0x42A5FB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x42A530, 0x42A5FB);
                eax = self.m.r32(ebp.wrapping_add(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6AC6D0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42A609);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_427660(&mut r) { self.gen_bt.push(0x42A609); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x42A530, 0x42A609);
                ecx = 1;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x27C;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x30; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x30; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x30; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6AC6A8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x14;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42A632);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4273e0(&mut r) { self.gen_bt.push(0x42A632); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x42A530, 0x42A632);
                self.m.w32(esp.wrapping_add(0x10), (1));
                self.m.w32(ebp.wrapping_add(0x10), (3));
                pc = 0x42A668;
                continue;
            }
            0x42A643 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx;
                fl_a = 0; fl_b = edx;
                edx = 0u32.wrapping_sub(edx);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0xC));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ecx.wrapping_mul(0x7F);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6AC6A8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x80;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42A668);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4273e0(&mut r) { self.gen_bt.push(0x42A668); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x42A530, 0x42A668);
                pc = 0x42A668;
                continue;
            }
            0x42A668 => {
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esp.wrapping_add(0xF), ((eax & 0xFF)) as u8);
                if fl_a == 0 { pc = 0x42A67E; continue; }
                pc = 0x42A670;
                continue;
            }
            0x42A670 => {
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6AC6A8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42A67E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_427660(&mut r) { self.gen_bt.push(0x42A67E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x42A530, 0x42A67E);
                pc = 0x42A67E;
                continue;
            }
            0x42A67E => {
                ebx = self.m.r32(ebp.wrapping_add(0x10));
                let addo = 0x10;
                esi = esi.wrapping_add(0x10);
                fl_a = esi; fl_b = addo;
                edi = ebx;
                self.m.w32(esp.wrapping_add(0x14), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42A68F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_42aa20(&mut r) { self.gen_bt.push(0x42A68F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x42A530, 0x42A68F);
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x42A6BD; continue; }
                pc = 0x42A695;
                continue;
            }
            0x42A695 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x42A697;
                continue;
            }
            0x42A697 => {
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x42A6CA; continue; }
                pc = 0x42A69B;
                continue;
            }
            0x42A69B => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                fl_a = edi; fl_b = self.m.r32(eax.wrapping_add(8));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x42A6CA; continue; }
                pc = 0x42A6A4;
                continue;
            }
            0x42A6A4 => {
                esi = self.m.r32(eax.wrapping_add(4));
                eax = self.m.r32(esp.wrapping_add(0x10));
                let addo = ebx;
                esi = esi.wrapping_add(ebx);
                fl_a = esi; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42A6B2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_42afb0(&mut r) { self.gen_bt.push(0x42A6B2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x42A530, 0x42A6B2);
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                let addo = 0x40;
                ebx = ebx.wrapping_add(0x40);
                fl_a = ebx; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(ebp.wrapping_add(0x10));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x42A697; continue; }
                pc = 0x42A6BD;
                continue;
            }
            0x42A6BD => {
                eax = (eax & !0xFF) | (((self.m.r8(esp.wrapping_add(0xF)) as u32)) & 0xFF);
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
            0x42A6CA => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42A6CF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0be1(&mut r) { self.gen_bt.push(0x42A6CF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x42A530, 0x42A6CF);
                return Err(Gap::Insn(0x42A6CF));
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x42a830 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_42a830(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x42A830, 0);
        let mut pc = 0x42A830u32;
        loop {
            match pc {
            0x42A830 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0x28;
                esp = esp.wrapping_sub(0x28);
                fl_a = self.m.r32(esi.wrapping_add(0x44)); fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) < (fl_b as i32) { pc = 0x42A8C8; continue; }
                pc = 0x42A845;
                continue;
            }
            0x42A845 => {
                if (fl_a as i32) > (fl_b as i32) { pc = 0x42A84D; continue; }
                pc = 0x42A847;
                continue;
            }
            0x42A847 => {
                fl_a = self.m.r32(esi.wrapping_add(0x40)); fl_b = 0x3C;
                if fl_a < fl_b { pc = 0x42A8C8; continue; }
                pc = 0x42A84D;
                continue;
            }
            0x42A84D => {
                eax = esp.wrapping_add(0x28);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A39C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42A858);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x42A858); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x42A830, 0x42A858);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x42A8C8; continue; }
                pc = 0x42A85C;
                continue;
            }
            0x42A85C => {
                ecx = self.m.r32(esi.wrapping_add(0x44));
                edx = self.m.r32(esi.wrapping_add(0x40));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x3C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42A86D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db650(&mut r) { self.gen_bt.push(0x42A86D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x42A830, 0x42A86D);
                ecx = self.m.r32(esp.wrapping_add(0x28));
                edi = eax;
                eax = self.m.r32(esp.wrapping_add(0x2C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x30), (edi));
                self.m.w32(esp.wrapping_add(0x34), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42A888);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ee130(&mut r) { self.gen_bt.push(0x42A888); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x42A830, 0x42A888);
                self.m.w32(esp.wrapping_add(0x14), (edx));
                edx = self.m.r32(esp.wrapping_add(0x24));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x20), (ebx));
                ebx = eax;
                eax = self.m.r32(esi.wrapping_add(0x3C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x20), (ecx));
                ecx = self.m.r32(esi.wrapping_add(0x38));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42A8A9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db650(&mut r) { self.gen_bt.push(0x42A8A9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x42A830, 0x42A8A9);
                fl_a = ebx; fl_b = eax;
                ebx = ebx.wrapping_sub(eax);
                fl_a = ebx; fl_b = 0x64;
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                if fl_a <= fl_b { pc = 0x42A8BC; continue; }
                pc = 0x42A8B4;
                continue;
            }
            0x42A8B4 => {
                self.m.w32(esp.wrapping_add(0xC), (0x64));
                pc = 0x42A8BC;
                continue;
            }
            0x42A8BC => {
                { let v = ({ let a = esp.wrapping_add(0x18); ((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) as i64 as f64 }); self.fpu.push(v); }
                { let v = ({ let a = esp.wrapping_add(0x20); ((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) as i64 as f64 }); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 1] / self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                self.fpu.pop();
                pc = 0x42A8D2;
                continue;
            }
            0x42A8C8 => {
                self.fpu.push(0.0);
                self.m.w32(esp.wrapping_add(0xC), (1));
                pc = 0x42A8D2;
                continue;
            }
            0x42A8D2 => {
                fl_a = self.m.r32(esp.wrapping_add(0xC)); fl_b = 0;
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(esp.wrapping_add(0x20), v); }
                self.fpu.pop();
                self.m.w32(esp.wrapping_add(0x18), (0));
                if fl_a <= fl_b { pc = 0x42A92C; continue; }
                pc = 0x42A8E5;
                continue;
            }
            0x42A8E5 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x18)); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x42A91B; continue; }
                pc = 0x42A8EC;
                continue;
            }
            0x42A8EC => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                pc = 0x42A8F8;
                continue;
            }
            0x42A8F4 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x42A8F8;
                continue;
            }
            0x42A8F8 => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x42A93B; continue; }
                pc = 0x42A8FC;
                continue;
            }
            0x42A8FC => {
                fl_a = ebx; fl_b = self.m.r32(esi.wrapping_add(0x18));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x42A93B; continue; }
                pc = 0x42A901;
                continue;
            }
            0x42A901 => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                edi = self.m.r32(ebp.wrapping_add(8));
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42A90E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_42adc0(&mut r) { self.gen_bt.push(0x42A90E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x42A830, 0x42A90E);
                let addo = 0x40;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_add(0x40)); self.m.w32(esp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = addo;
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = self.m.r32(esi.wrapping_add(0x18));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x42A8F4; continue; }
                pc = 0x42A91B;
                continue;
            }
            0x42A91B => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0xC));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                if fl_a < fl_b { pc = 0x42A8E5; continue; }
                pc = 0x42A92C;
                continue;
            }
            0x42A92C => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x18)); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x42A96C; continue; }
                pc = 0x42A933;
                continue;
            }
            0x42A933 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                pc = 0x42A944;
                continue;
            }
            0x42A93B => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42A940);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0be1(&mut r) { self.gen_bt.push(0x42A940); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x42A830, 0x42A940);
                pc = 0x42A940;
                continue;
            }
            0x42A940 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x42A944;
                continue;
            }
            0x42A944 => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x42A93B; continue; }
                pc = 0x42A948;
                continue;
            }
            0x42A948 => {
                fl_a = ebx; fl_b = self.m.r32(esi.wrapping_add(0x18));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x42A93B; continue; }
                pc = 0x42A94D;
                continue;
            }
            0x42A94D => {
                edi = self.m.r32(esi.wrapping_add(0x14));
                { let v = (f32::from_bits(self.m.r32(esp.wrapping_add(0x20))) as f64); self.fpu.push(v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(esp, v); }
                self.fpu.pop();
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42A95F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_42ad00(&mut r) { self.gen_bt.push(0x42A95F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x42A830, 0x42A95F);
                let addo = 0x40;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_add(0x40)); self.m.w32(esp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = addo;
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = self.m.r32(esi.wrapping_add(0x18));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x42A940; continue; }
                pc = 0x42A96C;
                continue;
            }
            0x42A96C => {
                edx = self.m.r32(esp.wrapping_add(0x28));
                eax = self.m.r32(esp.wrapping_add(0x2C));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0x38), (edx));
                self.m.w32(esi.wrapping_add(0x3C), (eax));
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

    /// WA 0x42a990 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_42a990(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x42A990, 0);
        let mut pc = 0x42A990u32;
        loop {
            match pc {
            0x42A990 => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x42A9A6; continue; }
                pc = 0x42A99A;
                continue;
            }
            0x42A99A => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42A9A0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x42A9A0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x42A990, 0x42A9A0);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x14), (ebx));
                pc = 0x42A9A6;
                continue;
            }
            0x42A9A6 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x6AC6A8;
                self.m.w32(esi.wrapping_add(0x1C), (ebx));
                self.m.w32(esi.wrapping_add(0x18), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42A9B7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4276d0(&mut r) { self.gen_bt.push(0x42A9B7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x42A990, 0x42A9B7);
                eax = self.m.r32(0x6AC6AC);
                fl_a = eax; fl_b = ebx;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == fl_b { pc = 0x42A9D0; continue; }
                pc = 0x42A9C1;
                continue;
            }
            0x42A9C1 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42A9C7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x42A9C7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x42A990, 0x42A9C7);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(0x6AC6AC, (ebx));
                pc = 0x42A9D0;
                continue;
            }
            0x42A9D0 => {
                self.m.w32(0x6AC6B0, (ebx));
                self.m.w32(0x6AC6B4, (ebx));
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

    /// WA 0x42aa20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_42aa20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x42AA20, 0);
        let mut pc = 0x42AA20u32;
        loop {
            match pc {
            0x42AA20 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi; fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x42AA2D; continue; }
                pc = 0x42AA28;
                continue;
            }
            0x42AA28 => {
                pc = 0x5C0BE1;
                continue;
            }
            0x42AA2D => {
                if fl_a != fl_b { pc = 0x42AA4B; continue; }
                pc = 0x42AA2F;
                continue;
            }
            0x42AA2F => {
                eax = self.m.r32(esi.wrapping_add(4));
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x42AA42; continue; }
                pc = 0x42AA36;
                continue;
            }
            0x42AA36 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42AA3C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x42AA3C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x42AA20, 0x42AA3C);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(esi.wrapping_add(4), (ebx));
                pc = 0x42AA42;
                continue;
            }
            0x42AA42 => {
                self.m.w32(esi.wrapping_add(0xC), (ebx));
                self.m.w32(esi.wrapping_add(8), (ebx));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x42AA4B => {
                ecx = self.m.r32(esi.wrapping_add(4));
                fl_a = ecx; fl_b = ebx;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x42AAA8; continue; }
                pc = 0x42AA53;
                continue;
            }
            0x42AA53 => {
                eax = self.m.r32(esi.wrapping_add(0x10));
                fl_a = edi; fl_b = eax;
                ebp = edi;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x42AA5E; continue; }
                pc = 0x42AA5C;
                continue;
            }
            0x42AA5C => {
                ebp = eax;
                pc = 0x42AA5E;
                continue;
            }
            0x42AA5E => {
                ebx = ebp;
                fl_c = ((ebx as u64) >> (32 - 6)) as u32 & 1;
                ebx = ebx.wrapping_shl(6 & 31);
                fl_a = ebx; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42AA69);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x42AA69); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x42AA20, 0x42AA69);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(4), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42AA75);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x42AA75); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x42AA20, 0x42AA75);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x42AA9E; continue; }
                pc = 0x42AA7C;
                continue;
            }
            0x42AA7C => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                ebx = edi;
                edx = ecx.wrapping_add(1);
                pc = 0x42AA83;
                continue;
            }
            0x42AA83 => {
                eax = self.m.r32(esi.wrapping_add(4));
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                if fl_a == 0 { pc = 0x42AA97; continue; }
                pc = 0x42AA8A;
                continue;
            }
            0x42AA8A => {
                self.m.w32(eax.wrapping_add(0x34), (0));
                self.m.w32(eax.wrapping_add(0x38), (edx));
                self.m.w32(eax.wrapping_add(0x3C), (edx));
                pc = 0x42AA97;
                continue;
            }
            0x42AA97 => {
                let addo = 0x40;
                ecx = ecx.wrapping_add(0x40);
                fl_a = ecx; fl_b = addo;
                fl_a = ebx; fl_b = edx;
                ebx = ebx.wrapping_sub(edx);
                if fl_a != fl_b { pc = 0x42AA83; continue; }
                pc = 0x42AA9E;
                continue;
            }
            0x42AA9E => {
                self.m.w32(esi.wrapping_add(0xC), (ebp));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(8), (edi));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x42AAA8 => {
                ebp = self.m.r32(esi.wrapping_add(0xC));
                fl_a = edi; fl_b = ebp;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x42AB0B; continue; }
                pc = 0x42AAAF;
                continue;
            }
            0x42AAAF => {
                eax = self.m.r32(esi.wrapping_add(8));
                fl_a = edi; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x42ABD6; continue; }
                pc = 0x42AABA;
                continue;
            }
            0x42AABA => {
                edx = edi;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                fl_c = ((edx as u64) >> (32 - 6)) as u32 & 1;
                edx = edx.wrapping_shl(6 & 31);
                fl_a = edx; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((eax as u64) >> (32 - 6)) as u32 & 1;
                eax = eax.wrapping_shl(6 & 31);
                fl_a = eax; fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42AACE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x42AACE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x42AA20, 0x42AACE);
                eax = edi;
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(8));
                eax = eax.wrapping_sub(self.m.r32(esi.wrapping_add(8)));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x42ABD6; continue; }
                pc = 0x42AAE0;
                continue;
            }
            0x42AAE0 => {
                edx = ecx.wrapping_add(1);
                pc = 0x42AAE3;
                continue;
            }
            0x42AAE3 => {
                eax = self.m.r32(esi.wrapping_add(8));
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                fl_c = ((eax as u64) >> (32 - 6)) as u32 & 1;
                eax = eax.wrapping_shl(6 & 31);
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esi.wrapping_add(4));
                eax = eax.wrapping_add(self.m.r32(esi.wrapping_add(4)));
                fl_a = eax; fl_b = addo;
                if fl_a == 0 { pc = 0x42AAF9; continue; }
                pc = 0x42AAF0;
                continue;
            }
            0x42AAF0 => {
                self.m.w32(eax.wrapping_add(0x34), (ebx));
                self.m.w32(eax.wrapping_add(0x38), (edx));
                self.m.w32(eax.wrapping_add(0x3C), (edx));
                pc = 0x42AAF9;
                continue;
            }
            0x42AAF9 => {
                eax = edi;
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(8));
                eax = eax.wrapping_sub(self.m.r32(esi.wrapping_add(8)));
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x42AAE3; continue; }
                pc = 0x42AB04;
                continue;
            }
            0x42AB04 => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(8), (edi));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x42AB0B => {
                eax = self.m.r32(esi.wrapping_add(0x10));
                fl_a = eax; fl_b = ebx;
                if fl_a != fl_b { pc = 0x42AB36; continue; }
                pc = 0x42AB12;
                continue;
            }
            0x42AB12 => {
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
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x42AB2A; continue; }
                pc = 0x42AB23;
                continue;
            }
            0x42AB23 => {
                eax = 4;
                pc = 0x42AB36;
                continue;
            }
            0x42AB2A => {
                fl_a = eax; fl_b = 0x400;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x42AB36; continue; }
                pc = 0x42AB31;
                continue;
            }
            0x42AB31 => {
                eax = 0x400;
                pc = 0x42AB36;
                continue;
            }
            0x42AB36 => {
                ebx = eax.wrapping_add(ebp.wrapping_mul(1));
                fl_a = edi; fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x42AB43; continue; }
                pc = 0x42AB3D;
                continue;
            }
            0x42AB3D => {
                self.m.w32(esp.wrapping_add(8), (ebx));
                pc = 0x42AB49;
                continue;
            }
            0x42AB43 => {
                self.m.w32(esp.wrapping_add(8), (edi));
                ebx = edi;
                pc = 0x42AB49;
                continue;
            }
            0x42AB49 => {
                fl_a = ebx; fl_b = ebp;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x42AB52; continue; }
                pc = 0x42AB4D;
                continue;
            }
            0x42AB4D => {
                pc = 0x5C0BE1;
                continue;
            }
            0x42AB52 => {
                fl_c = ((ebx as u64) >> (32 - 6)) as u32 & 1;
                ebx = ebx.wrapping_shl(6 & 31);
                fl_a = ebx; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42AB5B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x42AB5B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x42AA20, 0x42AB5B);
                ecx = self.m.r32(esi.wrapping_add(8));
                edx = self.m.r32(esi.wrapping_add(4));
                fl_c = ((ecx as u64) >> (32 - 6)) as u32 & 1;
                ecx = ecx.wrapping_shl(6 & 31);
                fl_a = ecx; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42AB6F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4012d0(&mut r) { self.gen_bt.push(0x42AB6F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x42AA20, 0x42AB6F);
                eax = self.m.r32(esi.wrapping_add(8));
                ecx = edi;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_c = ((ecx as u64) >> (32 - 6)) as u32 & 1;
                ecx = ecx.wrapping_shl(6 & 31);
                fl_a = ecx; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((eax as u64) >> (32 - 6)) as u32 & 1;
                eax = eax.wrapping_shl(6 & 31);
                fl_a = eax; fl_b = 0;
                ebx = 0;
                fl_a = 0; fl_b = 0;
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42AB88);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x42AB88); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x42AA20, 0x42AB88);
                edx = edi;
                fl_a = edx; fl_b = self.m.r32(esi.wrapping_add(8));
                edx = edx.wrapping_sub(self.m.r32(esi.wrapping_add(8)));
                let addo = 0x20;
                esp = esp.wrapping_add(0x20);
                fl_a = esp; fl_b = addo;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x42ABC0; continue; }
                pc = 0x42AB96;
                continue;
            }
            0x42AB96 => {
                edx = ebx.wrapping_add(1);
                pc = 0x42ABA0;
                continue;
            }
            0x42ABA0 => {
                eax = self.m.r32(esi.wrapping_add(8));
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                fl_c = ((eax as u64) >> (32 - 6)) as u32 & 1;
                eax = eax.wrapping_shl(6 & 31);
                fl_a = eax; fl_b = 0;
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
                if fl_a == 0 { pc = 0x42ABB5; continue; }
                pc = 0x42ABAC;
                continue;
            }
            0x42ABAC => {
                self.m.w32(eax.wrapping_add(0x34), (ebx));
                self.m.w32(eax.wrapping_add(0x38), (edx));
                self.m.w32(eax.wrapping_add(0x3C), (edx));
                pc = 0x42ABB5;
                continue;
            }
            0x42ABB5 => {
                eax = edi;
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(8));
                eax = eax.wrapping_sub(self.m.r32(esi.wrapping_add(8)));
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x42ABA0; continue; }
                pc = 0x42ABC0;
                continue;
            }
            0x42ABC0 => {
                ecx = self.m.r32(esi.wrapping_add(4));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42ABC9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x42ABC9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x42AA20, 0x42ABC9);
                edx = self.m.r32(esp.wrapping_add(0xC));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(esi.wrapping_add(4), (ebp));
                self.m.w32(esi.wrapping_add(0xC), (edx));
                pc = 0x42ABD6;
                continue;
            }
            0x42ABD6 => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(8), (edi));
                ebx = self.m.r32(esp);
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
                self.m.ctx = (0x42AA20, 0x5C0BFA);
                return Err(Gap::Insn(0x5C0BFA));
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x42ad00 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_42ad00(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x42AD00, 0);
        let mut pc = 0x42AD00u32;
        loop {
            match pc {
            0x42AD00 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = (f32::from_bits(self.m.r32(esp.wrapping_add(0xC))) as f64); self.fpu.push(v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.fpu[self.fpu.len() - 1 - 0]; self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 0] * (f32::from_bits(self.m.r32(edi.wrapping_add(8))) as f64); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                { let v = self.fpu[self.fpu.len() - 1 - 0] + (f32::from_bits(self.m.r32(edi)) as f64); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42AD14);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db560(&mut r) { self.gen_bt.push(0x42AD14); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x42AD00, 0x42AD14);
                { let v = self.fpu[self.fpu.len() - 1 - 0] * (f32::from_bits(self.m.r32(edi.wrapping_add(0xC))) as f64); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                ebp = eax;
                { let v = self.fpu[self.fpu.len() - 1 - 0] + (f32::from_bits(self.m.r32(edi.wrapping_add(4))) as f64); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42AD21);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db560(&mut r) { self.gen_bt.push(0x42AD21); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x42AD00, 0x42AD21);
                fl_a = (((self.m.r8(edi.wrapping_add(0x1C)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                self.m.w32(esp.wrapping_add(4), (eax));
                if fl_a != fl_b { pc = 0x42ADB9; continue; }
                pc = 0x42AD2F;
                continue;
            }
            0x42AD2F => {
                ecx = self.m.r32(edi.wrapping_add(0x34));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esp.wrapping_add(0x1C);
                eax = 0x6AC6A8;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42AD43);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4275b0(&mut r) { self.gen_bt.push(0x42AD43); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x42AD00, 0x42AD43);
                eax = self.m.r32(edi.wrapping_add(0x20));
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x42ADB8; continue; }
                pc = 0x42AD4B;
                continue;
            }
            0x42AD4B => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(0x6AC6D8); fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x42ADB7; continue; }
                pc = 0x42AD5A;
                continue;
            }
            0x42AD5A => {
                pc = 0x42AD60;
                continue;
            }
            0x42AD60 => {
                { let v = ({ let a = 0x6796B0; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                { let v = (self.m.r32(esp.wrapping_add(0x18)) as i32 as f64); self.fpu.push(v); }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(esp.wrapping_add(0x18), v); }
                self.fpu.pop();
                { let v = (f32::from_bits(self.m.r32(edi.wrapping_add(0xC))) as f64); self.fpu.push(v); }
                { let v = (f32::from_bits(self.m.r32(esp.wrapping_add(0x18))) as f64); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 0]; self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 2] * self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 2] = v; }
                self.fpu.pop();
                { let n = self.fpu.len(); self.fpu.swap(n - 1, n - 1 - 1); }
                { let v = self.fpu[self.fpu.len() - 1 - 2] * self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 2] = v; }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42AD82);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db560(&mut r) { self.gen_bt.push(0x42AD82); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x42AD00, 0x42AD82);
                { let v = self.fpu[self.fpu.len() - 1 - 0] * (f32::from_bits(self.m.r32(edi.wrapping_add(8))) as f64); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                ecx = self.m.r32(esp.wrapping_add(0xC));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                { let v = self.fpu[self.fpu.len() - 1 - 1] * self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                self.fpu.pop();
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42AD93);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db560(&mut r) { self.gen_bt.push(0x42AD93); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x42AD00, 0x42AD93);
                edx = ebp;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esi = esp.wrapping_add(0x18);
                eax = 0x6AC6D0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42ADA8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4275b0(&mut r) { self.gen_bt.push(0x42ADA8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x42AD00, 0x42ADA8);
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = self.m.r32(0x6AC6D8);
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x42AD60; continue; }
                pc = 0x42ADB7;
                continue;
            }
            0x42ADB7 => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x42ADB8;
                continue;
            }
            0x42ADB8 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x42ADB9;
                continue;
            }
            0x42ADB9 => {
                ebp = self.m.r32(esp);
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

    /// WA 0x42adc0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_42adc0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x42ADC0, 0);
        let mut pc = 0x42ADC0u32;
        loop {
            match pc {
            0x42ADC0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                fl_a = (((self.m.r8(esi.wrapping_add(0x1C)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x42ADF3; continue; }
                pc = 0x42ADCA;
                continue;
            }
            0x42ADCA => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x42AFA4; continue; }
                pc = 0x42ADD2;
                continue;
            }
            0x42ADD2 => {
                eax = self.m.r32(esi.wrapping_add(0x20));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42ADDA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_42afb0(&mut r) { self.gen_bt.push(0x42ADDA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x42ADC0, 0x42ADDA);
                { let v = (f32::from_bits(self.m.r32(esi)) as f64); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 0] - ({ let a = 0x679750; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(esi, v); }
                self.fpu.pop();
                { let v = (f32::from_bits(self.m.r32(esi.wrapping_add(4))) as f64); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 0] - ({ let a = 0x679748; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(esi.wrapping_add(4), v); }
                self.fpu.pop();
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x42ADF3 => {
                eax = self.m.r32(esi.wrapping_add(0x3C));
                fl_a = eax & eax; fl_b = 0;
                ecx = eax.wrapping_sub(1);
                self.m.w32(esi.wrapping_add(0x3C), (ecx));
                if (fl_a as i32) > 0 { pc = 0x42AE1C; continue; }
                pc = 0x42AE00;
                continue;
            }
            0x42AE00 => {
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0x34)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0x34), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x34)); fl_b = addo;
                edx = self.m.r32(esi.wrapping_add(0x38));
                eax = self.m.r32(esi.wrapping_add(0x34));
                self.m.w32(esi.wrapping_add(0x3C), (edx));
                fl_a = eax; fl_b = self.m.r32(0x6AC6B0);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x42AE1C; continue; }
                pc = 0x42AE15;
                continue;
            }
            0x42AE15 => {
                self.m.w32(esi.wrapping_add(0x34), (0));
                pc = 0x42AE1C;
                continue;
            }
            0x42AE1C => {
                eax = self.m.r32(esi.wrapping_add(0x20));
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x42AF42; continue; }
                pc = 0x42AE28;
                continue;
            }
            0x42AE28 => {
                { let v = (f32::from_bits(self.m.r32(esi)) as f64); self.fpu.push(v); }
                eax = self.m.r32(esi.wrapping_add(0x10));
                fl_a = eax & eax; fl_b = 0;
                { let v = self.fpu[self.fpu.len() - 1 - 0] + (f32::from_bits(self.m.r32(esi.wrapping_add(8))) as f64); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(esi, v); }
                self.fpu.pop();
                { let v = (f32::from_bits(self.m.r32(esi.wrapping_add(0xC))) as f64); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 0] + (f32::from_bits(self.m.r32(esi.wrapping_add(4))) as f64); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(esi.wrapping_add(4), v); }
                self.fpu.pop();
                if fl_a == 0 { pc = 0x42AEC7; continue; }
                pc = 0x42AE43;
                continue;
            }
            0x42AE43 => {
                { let v = (f32::from_bits(self.m.r32(esi.wrapping_add(0x14))) as f64); self.fpu.push(v); }
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                { let v = self.fpu[self.fpu.len() - 1 - 0] + (f32::from_bits(self.m.r32(esi.wrapping_add(8))) as f64); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                self.m.w32(esi.wrapping_add(0x10), (eax));
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(esp.wrapping_add(4), v); }
                self.fpu.pop();
                { let v = (f32::from_bits(self.m.r32(esp.wrapping_add(4))) as f64); self.fpu.push(v); }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(esi.wrapping_add(8), v); }
                { let v = (f32::from_bits(self.m.r32(esi.wrapping_add(0x18))) as f64); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 0] + (f32::from_bits(self.m.r32(esi.wrapping_add(0xC))) as f64); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(esp.wrapping_add(4), v); }
                self.fpu.pop();
                { let v = (f32::from_bits(self.m.r32(esp.wrapping_add(4))) as f64); self.fpu.push(v); }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(esi.wrapping_add(0xC), v); }
                self.fpu.push(1.0);
                { let a = self.fpu[self.fpu.len() - 1 - 0]; let b = self.fpu[self.fpu.len() - 1 - 2]; self.fpu_sw = if a > b { 0 } else if a < b { 0x100 } else if a == b { 0x4000 } else { 0x4500 }; }
                eax = (eax & !0xFFFF) | ((self.fpu_sw) & 0xFFFF);
                { let v = self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 2] = v; }
                self.fpu.pop();
                fl_a = ((((eax >> 8) & 0xFF) & 0x41) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x42AE7F; continue; }
                pc = 0x42AE78;
                continue;
            }
            0x42AE78 => {
                { let n = self.fpu.len(); self.fpu.swap(n - 1, n - 1 - 1); }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(esi.wrapping_add(8), v); }
                self.fpu.pop();
                pc = 0x42AE81;
                continue;
            }
            0x42AE7F => {
                { let v = self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                self.fpu.pop();
                pc = 0x42AE81;
                continue;
            }
            0x42AE81 => {
                { let a = self.fpu[self.fpu.len() - 1 - 0]; let b = ({ let a = 0x679698; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu_sw = if a > b { 0 } else if a < b { 0x100 } else if a == b { 0x4000 } else { 0x4500 }; }
                self.fpu.pop();
                eax = (eax & !0xFFFF) | ((self.fpu_sw) & 0xFFFF);
                fl_a = ((((eax >> 8) & 0xFF) & 5) & 0xFF); fl_b = 0;
                if ((fl_a as u8).count_ones() % 2 == 0) == true { pc = 0x42AE97; continue; }
                pc = 0x42AE8E;
                continue;
            }
            0x42AE8E => {
                { let v = (f32::from_bits(self.m.r32(0x679740)) as f64); self.fpu.push(v); }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(esi.wrapping_add(0xC), v); }
                self.fpu.pop();
                pc = 0x42AE97;
                continue;
            }
            0x42AE97 => {
                { let v = (f32::from_bits(self.m.r32(esi.wrapping_add(8))) as f64); self.fpu.push(v); }
                { let a = self.fpu[self.fpu.len() - 1 - 0]; let b = ({ let a = 0x679738; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu_sw = if a > b { 0 } else if a < b { 0x100 } else if a == b { 0x4000 } else { 0x4500 }; }
                self.fpu.pop();
                eax = (eax & !0xFFFF) | ((self.fpu_sw) & 0xFFFF);
                fl_a = ((((eax >> 8) & 0xFF) & 0x41) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x42AEB0; continue; }
                pc = 0x42AEA7;
                continue;
            }
            0x42AEA7 => {
                { let v = (f32::from_bits(self.m.r32(0x679734)) as f64); self.fpu.push(v); }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(esi.wrapping_add(8), v); }
                self.fpu.pop();
                pc = 0x42AEB0;
                continue;
            }
            0x42AEB0 => {
                { let v = (f32::from_bits(self.m.r32(0x679730)) as f64); self.fpu.push(v); }
                { let a = self.fpu[self.fpu.len() - 1 - 0]; let b = (f32::from_bits(self.m.r32(esi.wrapping_add(0xC))) as f64); self.fpu_sw = if a > b { 0 } else if a < b { 0x100 } else if a == b { 0x4000 } else { 0x4500 }; }
                eax = (eax & !0xFFFF) | ((self.fpu_sw) & 0xFFFF);
                fl_a = ((((eax >> 8) & 0xFF) & 5) & 0xFF); fl_b = 0;
                if ((fl_a as u8).count_ones() % 2 == 0) == true { pc = 0x42AEC5; continue; }
                pc = 0x42AEC0;
                continue;
            }
            0x42AEC0 => {
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(esi.wrapping_add(0xC), v); }
                self.fpu.pop();
                pc = 0x42AEC7;
                continue;
            }
            0x42AEC5 => {
                { let v = self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 0] = v; }
                self.fpu.pop();
                pc = 0x42AEC7;
                continue;
            }
            0x42AEC7 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42AECC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d294b(&mut r) { self.gen_bt.push(0x42AECC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x42ADC0, 0x42AECC);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = 0x64;
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x42AED2)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = edx; fl_b = 0x5F;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x42AF52; continue; }
                pc = 0x42AED9;
                continue;
            }
            0x42AED9 => {
                fl_a = self.m.r32(esi.wrapping_add(0x10)); fl_b = 0;
                if fl_a != fl_b { pc = 0x42AF52; continue; }
                pc = 0x42AEDF;
                continue;
            }
            0x42AEDF => {
                self.m.w32(esi.wrapping_add(0x10), (0xF));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42AEEB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d294b(&mut r) { self.gen_bt.push(0x42AEEB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x42ADC0, 0x42AEEB);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = 0x2710;
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x42AEF1)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                self.m.w32(esp.wrapping_add(4), (edx));
                { let v = (self.m.r32(esp.wrapping_add(4)) as i32 as f64); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 0] / ({ let a = 0x679708; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                { let v = self.fpu[self.fpu.len() - 1 - 0] * ({ let a = 0x679698; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                { let v = self.fpu[self.fpu.len() - 1 - 0] - ({ let a = 0x679728; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                { let v = self.fpu[self.fpu.len() - 1 - 0] / (self.m.r32(esi.wrapping_add(0x10)) as i32 as f64); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(esi.wrapping_add(0x14), v); }
                self.fpu.pop();
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42AF18);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d294b(&mut r) { self.gen_bt.push(0x42AF18); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x42ADC0, 0x42AF18);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = 0x2710;
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x42AF1E)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                self.m.w32(esp.wrapping_add(4), (edx));
                { let v = (self.m.r32(esp.wrapping_add(4)) as i32 as f64); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 0] / ({ let a = 0x679708; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                { let v = self.fpu[self.fpu.len() - 1 - 0] * ({ let a = 0x679698; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                { let v = self.fpu[self.fpu.len() - 1 - 0] - ({ let a = 0x679728; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                { let v = self.fpu[self.fpu.len() - 1 - 0] / (self.m.r32(esi.wrapping_add(0x10)) as i32 as f64); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(esi.wrapping_add(0x18), v); }
                self.fpu.pop();
                pc = 0x42AF52;
                continue;
            }
            0x42AF42 => {
                { let v = (f32::from_bits(self.m.r32(esi.wrapping_add(8))) as f64); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 0] + (f32::from_bits(self.m.r32(esi)) as f64); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(esi, v); }
                self.fpu.pop();
                { let v = (f32::from_bits(self.m.r32(esi.wrapping_add(0xC))) as f64); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 0] + (f32::from_bits(self.m.r32(esi.wrapping_add(4))) as f64); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(esi.wrapping_add(4), v); }
                self.fpu.pop();
                pc = 0x42AF52;
                continue;
            }
            0x42AF52 => {
                { let v = (f32::from_bits(self.m.r32(0x679720)) as f64); self.fpu.push(v); }
                { let a = self.fpu[self.fpu.len() - 1 - 0]; let b = (f32::from_bits(self.m.r32(esi)) as f64); self.fpu_sw = if a > b { 0 } else if a < b { 0x100 } else if a == b { 0x4000 } else { 0x4500 }; }
                self.fpu.pop();
                eax = (eax & !0xFFFF) | ((self.fpu_sw) & 0xFFFF);
                fl_a = ((((eax >> 8) & 0xFF) & 0x41) & 0xFF); fl_b = 0;
                if ((fl_a as u8).count_ones() % 2 == 0) == true { pc = 0x42AF7E; continue; }
                pc = 0x42AF61;
                continue;
            }
            0x42AF61 => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x42AF6C; continue; }
                pc = 0x42AF65;
                continue;
            }
            0x42AF65 => {
                self.m.w8(esi.wrapping_add(0x1C), (1) as u8);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x42AF6C => {
                edx = self.m.r32(0x6AC6C8);
                fl_a = 0; fl_b = edx;
                edx = 0u32.wrapping_sub(edx);
                self.m.w32(esp.wrapping_add(4), (edx));
                { let v = (self.m.r32(esp.wrapping_add(4)) as i32 as f64); self.fpu.push(v); }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(esi, v); }
                self.fpu.pop();
                pc = 0x42AF7E;
                continue;
            }
            0x42AF7E => {
                { let v = (f32::from_bits(self.m.r32(esi.wrapping_add(4))) as f64); self.fpu.push(v); }
                { let a = self.fpu[self.fpu.len() - 1 - 0]; let b = ({ let a = 0x679748; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu_sw = if a > b { 0 } else if a < b { 0x100 } else if a == b { 0x4000 } else { 0x4500 }; }
                self.fpu.pop();
                eax = (eax & !0xFFFF) | ((self.fpu_sw) & 0xFFFF);
                fl_a = ((((eax >> 8) & 0xFF) & 1) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x42AFA4; continue; }
                pc = 0x42AF8E;
                continue;
            }
            0x42AF8E => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x42AF65; continue; }
                pc = 0x42AF92;
                continue;
            }
            0x42AF92 => {
                eax = self.m.r32(0x6AC6CC);
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                self.m.w32(esp.wrapping_add(4), (eax));
                { let v = (self.m.r32(esp.wrapping_add(4)) as i32 as f64); self.fpu.push(v); }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(esi.wrapping_add(4), v); }
                self.fpu.pop();
                pc = 0x42AFA4;
                continue;
            }
            0x42AFA4 => {
                esi = self.m.r32(esp);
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

    /// WA 0x42afb0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_42afb0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x42AFB0, 0);
        let mut pc = 0x42AFB0u32;
        loop {
            match pc {
            0x42AFB0 => {
                fl_a = esp; fl_b = 0x14;
                esp = esp.wrapping_sub(0x14);
                self.m.w32(esi.wrapping_add(0x20), (eax));
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x42AFCD; continue; }
                pc = 0x42AFBB;
                continue;
            }
            0x42AFBB => {
                { let v = (f32::from_bits(self.m.r32(0x67971C)) as f64); self.fpu.push(v); }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(esp.wrapping_add(4), v); }
                self.fpu.pop();
                { let v = (f32::from_bits(self.m.r32(0x679718)) as f64); self.fpu.push(v); }
                pc = 0x42AFDD;
                continue;
            }
            0x42AFCD => {
                { let v = (f32::from_bits(self.m.r32(0x679714)) as f64); self.fpu.push(v); }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(esp.wrapping_add(4), v); }
                self.fpu.pop();
                { let v = (f32::from_bits(self.m.r32(0x679710)) as f64); self.fpu.push(v); }
                pc = 0x42AFDD;
                continue;
            }
            0x42AFDD => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(esp.wrapping_add(4), v); }
                self.fpu.pop();
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42AFE7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d294b(&mut r) { self.gen_bt.push(0x42AFE7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x42AFB0, 0x42AFE7);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = 0x280;
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x42AFED)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                self.m.w32(esp.wrapping_add(0xC), (edx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(esi, v); }
                self.fpu.pop();
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42AFFE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d294b(&mut r) { self.gen_bt.push(0x42AFFE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x42AFB0, 0x42AFFE);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = 0x1E0;
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x42B004)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                self.m.w32(esp.wrapping_add(0xC), (edx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(esi.wrapping_add(4), v); }
                self.fpu.pop();
                { let v = (f32::from_bits(self.m.r32(esp.wrapping_add(4))) as f64); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 0] + self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 0] = v; }
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp.wrapping_add(0x10); self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42B020);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d294b(&mut r) { self.gen_bt.push(0x42B020); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x42AFB0, 0x42B020);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = 0x2710;
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x42B026)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                self.m.w32(esp.wrapping_add(0xC), (edx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 0] / ({ let a = 0x679708; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                { let v = self.fpu[self.fpu.len() - 1 - 0] * ({ let a = esp.wrapping_add(0x10); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                { let v = self.fpu[self.fpu.len() - 1 - 0] - (f32::from_bits(self.m.r32(esp.wrapping_add(4))) as f64); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                { let v = self.fpu[self.fpu.len() - 1 - 0] + (f32::from_bits(self.m.r32(esp.wrapping_add(8))) as f64); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(esi.wrapping_add(8), v); }
                self.fpu.pop();
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42B04A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d294b(&mut r) { self.gen_bt.push(0x42B04A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x42AFB0, 0x42B04A);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = 0x2710;
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x42B050)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w8(esi.wrapping_add(0x1C), ((eax & 0xFF)) as u8);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                { let v = (self.m.r32(esp.wrapping_add(0xC)) as i32 as f64); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 0] / ({ let a = 0x679708; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                { let v = self.fpu[self.fpu.len() - 1 - 0] * ({ let a = esp.wrapping_add(0x10); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                { let v = self.fpu[self.fpu.len() - 1 - 0] - (f32::from_bits(self.m.r32(esp.wrapping_add(4))) as f64); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                { let v = self.fpu[self.fpu.len() - 1 - 0] + (f32::from_bits(self.m.r32(esp.wrapping_add(8))) as f64); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(esi.wrapping_add(0xC), v); }
                self.fpu.pop();
                self.fpu.push(0.0);
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(esi.wrapping_add(0x14), v); }
                { let v = ((self.fpu[self.fpu.len() - 1 - 0]) as f32).to_bits(); self.m.w32(esi.wrapping_add(0x18), v); }
                self.fpu.pop();
                edi = self.m.r32(0x6AC6B0);
                fl_a = edi; fl_b = eax;
                if fl_a == fl_b { pc = 0x42B096; continue; }
                pc = 0x42B086;
                continue;
            }
            0x42B086 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x42B08B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d294b(&mut r) { self.gen_bt.push(0x42B08B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x42AFB0, 0x42B08B);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = edi as i32 as i64; if d == 0 { return Err(Gap::Insn(0x42B08C)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0x34), (edx));
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x42B096 => {
                self.m.w32(esi.wrapping_add(0x34), (eax));
                edi = self.m.r32(esp);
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

}
