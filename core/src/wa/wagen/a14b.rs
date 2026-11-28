//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x52c140 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_52c140(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x52C140, 0);
        let mut pc = 0x52C140u32;
        loop {
            match pc {
            0x52C140 => {
                fl_a = esp; fl_b = 0x434;
                esp = esp.wrapping_sub(0x434);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x440));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax);
                edx = self.m.r32(ecx.wrapping_add(4));
                eax = self.m.r32(edx);
                edx = self.m.r32(ecx);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x28), (eax));
                eax = self.m.r32(edx.wrapping_add(0x14));
                esi = 0;
                fl_a = 0; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x14), (esi));
                self.m.w32(esp.wrapping_add(0x20), (ecx));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C173);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52C173); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C173);
                ebx = (ebx & !0xFF) | (((eax & 0xFF)) & 0xFF);
                fl_a = (((ebx & 0xFF) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x52C2BD; continue; }
                pc = 0x52C17D;
                continue;
            }
            0x52C17D => {
                edi = self.m.r32(0x61A44C);
                pc = 0x52C187;
                continue;
            }
            0x52C185 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x52C187;
                continue;
            }
            0x52C187 => {
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = ((0xD) & 0xFF);
                if fl_a != fl_b { pc = 0x52C1F6; continue; }
                pc = 0x52C18C;
                continue;
            }
            0x52C18C => {
                fl_a = self.m.r32(esp.wrapping_add(0x2C)); fl_b = esi;
                if fl_a != fl_b { pc = 0x52C2A0; continue; }
                pc = 0x52C196;
                continue;
            }
            0x52C196 => {
                eax = self.m.r32(ebp.wrapping_add(0x24));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = self.m.r32(esp.wrapping_add(0x44C));
                self.m.w8(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x28), (0) as u8);
                let addo = 0x28;
                eax = eax.wrapping_add(0x28);
                fl_a = eax; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C1B3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52b730(&mut r) { self.gen_bt.push(0x52C1B3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C1B3);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52C2A0; continue; }
                pc = 0x52C1BB;
                continue;
            }
            0x52C1BB => {
                ecx = self.m.r32(ebp.wrapping_add(0x24));
                eax = self.m.r32(ecx.wrapping_add(0x43C));
                edx = self.m.r32(ecx.wrapping_add(0x444));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ecx.wrapping_add(0x440));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ecx.wrapping_add(0x14), (esi));
                self.m.w32(ecx.wrapping_add(0xC), (esi));
                self.m.w32(ecx.wrapping_add(0x10), (esi));
                self.m.w32(ecx.wrapping_add(0x20), (esi));
                self.m.w32(ecx.wrapping_add(0x24), (esi));
                self.m.w32(ecx.wrapping_add(0x18), (1));
                ecx = self.m.r32(ecx);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C1F1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f66e0(&mut r) { self.gen_bt.push(0x52C1F1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C1F1);
                pc = 0x52C2A0;
                continue;
            }
            0x52C1F6 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C1FA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52C1FA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C1FA);
                eax = (eax & 0xFFFF);
                { let v = 7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x28);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = (eax & 0xFFFF);
                { let v = 0x1004; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A13C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C213);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52C213); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C213);
                eax = esp.wrapping_add(0x24);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C21D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d5193(&mut r) { self.gen_bt.push(0x52C21D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C21D);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C225);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_592280(&mut r) { self.gen_bt.push(0x52C225); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C225);
                edx = self.m.r32(ebp.wrapping_add(0x488));
                esi = (ebx & 0xFF);
                ecx = (ecx & !0xFF) | (((self.m.r8(esi.wrapping_add(eax.wrapping_mul(1))) as u32)) & 0xFF);
                self.m.w8(esp.wrapping_add(0x18), ((ecx & 0xFF)) as u8);
                ecx = self.m.r32(edx.wrapping_add(4));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x24));
                edx = esp.wrapping_add(0x30);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x38);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x20));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebp.wrapping_add(0x284));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C255);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52C255); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C255);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52C2A8; continue; }
                pc = 0x52C259;
                continue;
            }
            0x52C259 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C25D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52C25D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C25D);
                eax = (eax & 0xFFFF);
                { let v = 7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x3C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = (eax & 0xFFFF);
                { let v = 0x1004; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A13C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C276);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52C276); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C276);
                eax = esp.wrapping_add(0x38);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C280);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d5193(&mut r) { self.gen_bt.push(0x52C280); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C280);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C288);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_592280(&mut r) { self.gen_bt.push(0x52C288); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C288);
                ecx = (ecx & !0xFF) | (((self.m.r8(esi.wrapping_add(eax.wrapping_mul(1))) as u32)) & 0xFF);
                eax = self.m.r32(ebp.wrapping_add(0x24));
                self.m.w8(esp.wrapping_add(0x1C), ((ecx & 0xFF)) as u8);
                edx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C29C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5640f0(&mut r) { self.gen_bt.push(0x52C29C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C29C);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52C2A8; continue; }
                pc = 0x52C2A0;
                continue;
            }
            0x52C2A0 => {
                self.m.w32(esp.wrapping_add(0x14), (1));
                pc = 0x52C2A8;
                continue;
            }
            0x52C2A8 => {
                ecx = self.m.r32(esp.wrapping_add(0x20));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x14));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C2B3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52C2B3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C2B3);
                ebx = (ebx & !0xFF) | (((eax & 0xFF)) & 0xFF);
                fl_a = (((ebx & 0xFF) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x52C185; continue; }
                pc = 0x52C2BD;
                continue;
            }
            0x52C2BD => {
                esi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C2C4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52c9b0(&mut r) { self.gen_bt.push(0x52C2C4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C2C4);
                edi = self.m.r32(esp.wrapping_add(0x20));
                eax = self.m.r32(edi);
                edx = self.m.r32(eax.wrapping_add(4));
                { let v = 0x5F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C2D3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52C2D3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C2D3);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x52C8E3; continue; }
                pc = 0x52C2DB;
                continue;
            }
            0x52C2DB => {
                eax = self.m.r32(edi);
                edx = self.m.r32(eax.wrapping_add(4));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C2E6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52C2E6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C2E6);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x52C8E3; continue; }
                pc = 0x52C2EE;
                continue;
            }
            0x52C2EE => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x7EA4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x52C8E3; continue; }
                pc = 0x52C301;
                continue;
            }
            0x52C301 => {
                ecx = self.m.r32(ebp.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0x24)); fl_b = 0;
                if fl_a != fl_b { pc = 0x52C356; continue; }
                pc = 0x52C30A;
                continue;
            }
            0x52C30A => {
                edx = self.m.r32(edi);
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C315);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52C315); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C315);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x52C8E3; continue; }
                pc = 0x52C31D;
                continue;
            }
            0x52C31D => {
                edx = self.m.r32(edi);
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 9; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C328);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52C328); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C328);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x52C8E3; continue; }
                pc = 0x52C330;
                continue;
            }
            0x52C330 => {
                edx = self.m.r32(edi);
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C33B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52C33B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C33B);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x52C8E3; continue; }
                pc = 0x52C343;
                continue;
            }
            0x52C343 => {
                edx = self.m.r32(edi);
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C34E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52C34E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C34E);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x52C8E3; continue; }
                pc = 0x52C356;
                continue;
            }
            0x52C356 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                ecx = ebp.wrapping_add(0x38C);
                self.m.w32(esp.wrapping_add(0x18), (esi));
                self.m.w32(esp.wrapping_add(0x24), (ecx));
                pc = 0x52C366;
                continue;
            }
            0x52C366 => {
                edx = self.m.r32(edi);
                edx = self.m.r32(edx.wrapping_add(8));
                eax = esi.wrapping_add(0x51);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C373);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52C373); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C373);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52C51F; continue; }
                pc = 0x52C37B;
                continue;
            }
            0x52C37B => {
                eax = self.m.r32(esp.wrapping_add(0x24));
                ebx = self.m.r32(eax);
                fl_a = ebx & ebx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (ebx));
                if (fl_a as i32) < 0 { pc = 0x52C51F; continue; }
                pc = 0x52C38D;
                continue;
            }
            0x52C38D => {
                fl_a = ebx; fl_b = 0x10;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x52C3D1; continue; }
                pc = 0x52C392;
                continue;
            }
            0x52C392 => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(ecx.wrapping_add(0x1C));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x18));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C3A3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52C3A3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C3A3);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52C51F; continue; }
                pc = 0x52C3AB;
                continue;
            }
            0x52C3AB => {
                edx = self.m.r32(edi);
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 0x5D; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C3B6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52C3B6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C3B6);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52C3D1; continue; }
                pc = 0x52C3BA;
                continue;
            }
            0x52C3BA => {
                eax = 1;
                { let v = (self.m.r32(ebp.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0x2B4)) ^ eax); self.m.w32(ebp.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0x2B4), v); }
                fl_a = self.m.r32(ebp.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0x2B4)); fl_b = 0;
                self.m.w32(ebp.wrapping_add(0x3F0), (eax));
                pc = 0x52C50F;
                continue;
            }
            0x52C3D1 => {
                esi = self.m.r32(ebp.wrapping_add(0x24));
                ecx = self.m.r32(esi.wrapping_add(0x24));
                self.m.w8(ecx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x28), (0) as u8);
                edx = self.m.r32(ebp.wrapping_add(0x24));
                eax = self.m.r32(edx.wrapping_add(0x20));
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x28;
                esi = esi.wrapping_add(0x28);
                fl_a = esi; fl_b = addo;
                { let v = 0x6520F4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x20), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C3F6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d654d(&mut r) { self.gen_bt.push(0x52C3F6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C3F6);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x52C428; continue; }
                pc = 0x52C3FD;
                continue;
            }
            0x52C3FD => {
                ecx = esi.wrapping_add(5);
                { let v = 0x20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C408);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d47b0(&mut r) { self.gen_bt.push(0x52C408); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C408);
                edi = eax;
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x52C428; continue; }
                pc = 0x52C411;
                continue;
            }
            0x52C411 => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                edx = esi;
                fl_a = edx; fl_b = edi;
                edx = edx.wrapping_sub(edi);
                let addo = edx;
                { let v = (self.m.r32(esp.wrapping_add(0x14)).wrapping_add(edx)); self.m.w32(esp.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = addo;
                if (fl_a as i32) >= 0 { pc = 0x52C475; continue; }
                pc = 0x52C41E;
                continue;
            }
            0x52C41E => {
                self.m.w32(esp.wrapping_add(0x14), (0));
                pc = 0x52C475;
                continue;
            }
            0x52C428 => {
                fl_a = (((self.m.r8(esi) as u32)) & 0xFF); fl_b = ((0x2F) & 0xFF);
                if fl_a != fl_b { pc = 0x52C46F; continue; }
                pc = 0x52C42D;
                continue;
            }
            0x52C42D => {
                edi = esi.wrapping_add(1);
                { let v = 0x20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C438);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d47b0(&mut r) { self.gen_bt.push(0x52C438); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C438);
                ebx = eax;
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x52C46F; continue; }
                pc = 0x52C441;
                continue;
            }
            0x52C441 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(ebx, (0) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C44A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_526210(&mut r) { self.gen_bt.push(0x52C44A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C44A);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x52C468; continue; }
                pc = 0x52C44E;
                continue;
            }
            0x52C44E => {
                edi = ebx.wrapping_add(1);
                eax = esi;
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                let addo = eax;
                { let v = (self.m.r32(esp.wrapping_add(0x14)).wrapping_add(eax)); self.m.w32(esp.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = addo;
                if (fl_a as i32) >= 0 { pc = 0x52C46A; continue; }
                pc = 0x52C45B;
                continue;
            }
            0x52C45B => {
                self.m.w32(esp.wrapping_add(0x14), (0));
                self.m.w8(ebx, (0x20) as u8);
                pc = 0x52C471;
                continue;
            }
            0x52C468 => {
                edi = esi;
                pc = 0x52C46A;
                continue;
            }
            0x52C46A => {
                self.m.w8(ebx, (0x20) as u8);
                pc = 0x52C471;
                continue;
            }
            0x52C46F => {
                edi = esi;
                pc = 0x52C471;
                continue;
            }
            0x52C471 => {
                ebx = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x52C475;
                continue;
            }
            0x52C475 => {
                fl_a = ebx; fl_b = 0x10;
                edx = esp.wrapping_add(0x40);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52C48D; continue; }
                pc = 0x52C47E;
                continue;
            }
            0x52C47E => {
                ecx = self.m.r32(ebx.wrapping_mul(4).wrapping_add(0x6A70C8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x664FE8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x52C4A3;
                continue;
            }
            0x52C48D => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ebx = ebx.wrapping_mul(0x68);
                ecx = self.m.r32(eax.wrapping_add(0x1C));
                eax = ebx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x28);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x664FF0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x52C4A3;
                continue;
            }
            0x52C4A3 => {
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C4A9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x52C4A9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C4A9);
                ebx = eax;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x44);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C4BA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d654d(&mut r) { self.gen_bt.push(0x52C4BA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C4BA);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x52C4C3; continue; }
                pc = 0x52C4C1;
                continue;
            }
            0x52C4C1 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x52C4C3;
                continue;
            }
            0x52C4C3 => {
                ecx = ebx;
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                eax = edi;
                edx = esp.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x40);
                pc = 0x52C4D0;
                continue;
            }
            0x52C4D0 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                self.m.w8(eax.wrapping_add(edx.wrapping_mul(1)), ((ecx & 0xFF)) as u8);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x52C4D0; continue; }
                pc = 0x52C4DC;
                continue;
            }
            0x52C4DC => {
                esi = self.m.r32(ebp.wrapping_add(0x24));
                edi = esp.wrapping_add(0x40);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C4E8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_564420(&mut r) { self.gen_bt.push(0x52C4E8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C4E8);
                edx = self.m.r32(esp.wrapping_add(0x14));
                esi = self.m.r32(ebp.wrapping_add(0x24));
                eax = ebx.wrapping_add(edx.wrapping_mul(1));
                fl_a = self.m.r32(esi.wrapping_add(0x20)); fl_b = eax;
                if fl_a == fl_b { pc = 0x52C50F; continue; }
                pc = 0x52C4F7;
                continue;
            }
            0x52C4F7 => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x52C50F; continue; }
                pc = 0x52C4FB;
                continue;
            }
            0x52C4FB => {
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x24));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x52C50F; continue; }
                pc = 0x52C500;
                continue;
            }
            0x52C500 => {
                self.m.w32(esi.wrapping_add(0x20), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C508);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5641e0(&mut r) { self.gen_bt.push(0x52C508); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C508);
                self.m.w32(esi.wrapping_add(0x18), (1));
                pc = 0x52C50F;
                continue;
            }
            0x52C50F => {
                esi = self.m.r32(esp.wrapping_add(0x18));
                edi = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(esp.wrapping_add(0x14), (1));
                pc = 0x52C51F;
                continue;
            }
            0x52C51F => {
                let addo = 4;
                { let v = (self.m.r32(esp.wrapping_add(0x24)).wrapping_add(4)); self.m.w32(esp.wrapping_add(0x24), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x24)); fl_b = addo;
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = 0xC;
                self.m.w32(esp.wrapping_add(0x18), (esi));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52C366; continue; }
                pc = 0x52C534;
                continue;
            }
            0x52C534 => {
                eax = self.m.r32(edi);
                edx = self.m.r32(eax.wrapping_add(8));
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C53F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52C53F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C53F);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52C56D; continue; }
                pc = 0x52C543;
                continue;
            }
            0x52C543 => {
                eax = self.m.r32(ebp.wrapping_add(0x24));
                ecx = self.m.r32(eax.wrapping_add(0x20));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x52C562; continue; }
                pc = 0x52C54D;
                continue;
            }
            0x52C54D => {
                let addo = 0xFFFFFFFF;
                ecx = ecx.wrapping_add(0xFFFFFFFF);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0x14));
                self.m.w32(eax.wrapping_add(0x20), (ecx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x52C55B; continue; }
                pc = 0x52C558;
                continue;
            }
            0x52C558 => {
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                pc = 0x52C55B;
                continue;
            }
            0x52C55B => {
                self.m.w32(eax.wrapping_add(0x18), (1));
                pc = 0x52C562;
                continue;
            }
            0x52C562 => {
                esi = 1;
                self.m.w32(esp.wrapping_add(0x14), (esi));
                pc = 0x52C571;
                continue;
            }
            0x52C56D => {
                esi = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x52C571;
                continue;
            }
            0x52C571 => {
                eax = self.m.r32(edi);
                edx = self.m.r32(eax.wrapping_add(8));
                { let v = 0x11; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C57C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52C57C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C57C);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52C5A6; continue; }
                pc = 0x52C580;
                continue;
            }
            0x52C580 => {
                esi = self.m.r32(ebp.wrapping_add(0x24));
                eax = self.m.r32(esi.wrapping_add(0x20));
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x24));
                if fl_a == fl_b { pc = 0x52C59D; continue; }
                pc = 0x52C58B;
                continue;
            }
            0x52C58B => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x20), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C596);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5641e0(&mut r) { self.gen_bt.push(0x52C596); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C596);
                self.m.w32(esi.wrapping_add(0x18), (1));
                pc = 0x52C59D;
                continue;
            }
            0x52C59D => {
                esi = 1;
                self.m.w32(esp.wrapping_add(0x14), (esi));
                pc = 0x52C5A6;
                continue;
            }
            0x52C5A6 => {
                eax = self.m.r32(edi);
                edx = self.m.r32(eax.wrapping_add(8));
                { let v = 0x13; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C5B1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52C5B1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C5B1);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52C5C4; continue; }
                pc = 0x52C5B5;
                continue;
            }
            0x52C5B5 => {
                eax = self.m.r32(ebp.wrapping_add(0x24));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C5BD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_564250(&mut r) { self.gen_bt.push(0x52C5BD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C5BD);
                esi = esi | 0xFFFFFFFF;
                fl_a = esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (esi));
                pc = 0x52C5C4;
                continue;
            }
            0x52C5C4 => {
                eax = self.m.r32(edi);
                edx = self.m.r32(eax.wrapping_add(8));
                { let v = 0x12; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C5CF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52C5CF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C5CF);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52C5E2; continue; }
                pc = 0x52C5D3;
                continue;
            }
            0x52C5D3 => {
                ecx = self.m.r32(ebp.wrapping_add(0x24));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C5DB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5642a0(&mut r) { self.gen_bt.push(0x52C5DB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C5DB);
                esi = esi | 0xFFFFFFFF;
                fl_a = esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (esi));
                pc = 0x52C5E2;
                continue;
            }
            0x52C5E2 => {
                eax = self.m.r32(edi);
                edx = self.m.r32(eax.wrapping_add(8));
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C5ED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52C5ED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C5ED);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52C611; continue; }
                pc = 0x52C5F1;
                continue;
            }
            0x52C5F1 => {
                eax = self.m.r32(ebp.wrapping_add(0x24));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0x20)); fl_b = ecx;
                if fl_a == fl_b { pc = 0x52C608; continue; }
                pc = 0x52C5FB;
                continue;
            }
            0x52C5FB => {
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                self.m.w32(eax.wrapping_add(0x20), (ecx));
                self.m.w32(eax.wrapping_add(0x18), (1));
                pc = 0x52C608;
                continue;
            }
            0x52C608 => {
                esi = 1;
                self.m.w32(esp.wrapping_add(0x14), (esi));
                pc = 0x52C611;
                continue;
            }
            0x52C611 => {
                eax = self.m.r32(edi);
                edx = self.m.r32(eax.wrapping_add(8));
                { let v = 0x15; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C61C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52C61C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C61C);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52C643; continue; }
                pc = 0x52C620;
                continue;
            }
            0x52C620 => {
                esi = self.m.r32(ebp.wrapping_add(0x24));
                eax = self.m.r32(esi.wrapping_add(0x24));
                fl_a = self.m.r32(esi.wrapping_add(0x20)); fl_b = eax;
                if fl_a == fl_b { pc = 0x52C63A; continue; }
                pc = 0x52C62B;
                continue;
            }
            0x52C62B => {
                self.m.w32(esi.wrapping_add(0x20), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C633);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5641e0(&mut r) { self.gen_bt.push(0x52C633); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C633);
                self.m.w32(esi.wrapping_add(0x18), (1));
                pc = 0x52C63A;
                continue;
            }
            0x52C63A => {
                esi = 1;
                self.m.w32(esp.wrapping_add(0x14), (esi));
                pc = 0x52C643;
                continue;
            }
            0x52C643 => {
                eax = self.m.r32(edi);
                edx = self.m.r32(eax.wrapping_add(8));
                { let v = 0x17; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C64E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52C64E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C64E);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52C663; continue; }
                pc = 0x52C652;
                continue;
            }
            0x52C652 => {
                eax = self.m.r32(ebp.wrapping_add(0x24));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C65A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5642e0(&mut r) { self.gen_bt.push(0x52C65A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C65A);
                esi = 1;
                self.m.w32(esp.wrapping_add(0x14), (esi));
                pc = 0x52C663;
                continue;
            }
            0x52C663 => {
                eax = self.m.r32(edi);
                edx = self.m.r32(eax.wrapping_add(8));
                { let v = 0x18; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C66E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52C66E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C66E);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52C683; continue; }
                pc = 0x52C672;
                continue;
            }
            0x52C672 => {
                eax = self.m.r32(ebp.wrapping_add(0x24));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C67A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_564320(&mut r) { self.gen_bt.push(0x52C67A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C67A);
                esi = 1;
                self.m.w32(esp.wrapping_add(0x14), (esi));
                pc = 0x52C683;
                continue;
            }
            0x52C683 => {
                eax = self.m.r32(edi);
                edx = self.m.r32(eax.wrapping_add(8));
                { let v = 0x1A; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C68E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52C68E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C68E);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52C6A1; continue; }
                pc = 0x52C692;
                continue;
            }
            0x52C692 => {
                eax = self.m.r32(ebp.wrapping_add(0x24));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C69A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5643b0(&mut r) { self.gen_bt.push(0x52C69A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C69A);
                esi = esi | 0xFFFFFFFF;
                fl_a = esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (esi));
                pc = 0x52C6A1;
                continue;
            }
            0x52C6A1 => {
                eax = self.m.r32(edi);
                edx = self.m.r32(eax.wrapping_add(8));
                { let v = 0x19; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C6AC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52C6AC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C6AC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52C6BF; continue; }
                pc = 0x52C6B0;
                continue;
            }
            0x52C6B0 => {
                eax = self.m.r32(ebp.wrapping_add(0x24));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C6B8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_564360(&mut r) { self.gen_bt.push(0x52C6B8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C6B8);
                esi = esi | 0xFFFFFFFF;
                fl_a = esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (esi));
                pc = 0x52C6BF;
                continue;
            }
            0x52C6BF => {
                eax = self.m.r32(edi);
                edx = self.m.r32(eax.wrapping_add(8));
                { let v = 0x16; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C6CA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52C6CA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C6CA);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52C849; continue; }
                pc = 0x52C6D2;
                continue;
            }
            0x52C6D2 => {
                ebx = self.m.r32(0x61A5A8);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C6DC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52C6DC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C6DC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52C849; continue; }
                pc = 0x52C6E4;
                continue;
            }
            0x52C6E4 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A5AC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C6EC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52C6EC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C6EC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52C849; continue; }
                pc = 0x52C6F4;
                continue;
            }
            0x52C6F4 => {
                { let v = 0xD; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C6F8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52C6F8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C6F8);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52C79F; continue; }
                pc = 0x52C700;
                continue;
            }
            0x52C700 => {
                { let v = 0xD; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A5A0);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C708);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52C708); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C708);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (eax));
                if fl_a == 0 { pc = 0x52C83B; continue; }
                pc = 0x52C714;
                continue;
            }
            0x52C714 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A398);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C71B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52C71B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C71B);
                edi = eax;
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x52C83B; continue; }
                pc = 0x52C725;
                continue;
            }
            0x52C725 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r16(edi) as u32)) & 0xFFFF); fl_b = (((ebx & 0xFFFF)) & 0xFFFF);
                if fl_a == fl_b { pc = 0x52C795; continue; }
                pc = 0x52C72C;
                continue;
            }
            0x52C72C => {
                pc = 0x52C730;
                continue;
            }
            0x52C730 => {
                esi = (self.m.r16(eax) as u32);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C739);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5923d0(&mut r) { self.gen_bt.push(0x52C739); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C739);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = ((0xA) & 0xFFFF);
                self.m.w8(esp.wrapping_add(0x1C), ((eax & 0xFF)) as u8);
                if fl_a == fl_b { pc = 0x52C795; continue; }
                pc = 0x52C743;
                continue;
            }
            0x52C743 => {
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = ((0xD) & 0xFFFF);
                if fl_a == fl_b { pc = 0x52C795; continue; }
                pc = 0x52C749;
                continue;
            }
            0x52C749 => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(ecx.wrapping_add(4));
                esi = self.m.r32(esp.wrapping_add(0x1C));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x24));
                eax = esp.wrapping_add(0x30);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x38);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0x284));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C76F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52C76F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C76F);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52C788; continue; }
                pc = 0x52C773;
                continue;
            }
            0x52C773 => {
                eax = self.m.r32(ebp.wrapping_add(0x24));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C77C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5640f0(&mut r) { self.gen_bt.push(0x52C77C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C77C);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52C788; continue; }
                pc = 0x52C780;
                continue;
            }
            0x52C780 => {
                self.m.w32(esp.wrapping_add(0x14), (1));
                pc = 0x52C788;
                continue;
            }
            0x52C788 => {
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = (((self.m.r16(edi.wrapping_add(ebx.wrapping_mul(2))) as u32)) & 0xFFFF); fl_b = ((0) & 0xFFFF);
                eax = edi.wrapping_add(ebx.wrapping_mul(2));
                if fl_a != fl_b { pc = 0x52C730; continue; }
                pc = 0x52C795;
                continue;
            }
            0x52C795 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x52C835;
                continue;
            }
            0x52C79F => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A5A0);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C7A7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52C7A7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C7A7);
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x24), (esi));
                if fl_a == 0 { pc = 0x52C83B; continue; }
                pc = 0x52C7B5;
                continue;
            }
            0x52C7B5 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A398);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C7BC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52C7BC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C7BC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52C83B; continue; }
                pc = 0x52C7C0;
                continue;
            }
            0x52C7C0 => {
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x52C834; continue; }
                pc = 0x52C7C5;
                continue;
            }
            0x52C7C5 => {
                esi = eax;
                edi = 1;
                pc = 0x52C7D0;
                continue;
            }
            0x52C7D0 => {
                ebx = (ebx & !0xFF) | (((self.m.r8(esi) as u32)) & 0xFF);
                self.m.w8(esp.wrapping_add(0x18), ((ebx & 0xFF)) as u8);
                ecx = self.m.r32(esp.wrapping_add(0x18));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C7E0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_592380(&mut r) { self.gen_bt.push(0x52C7E0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C7E0);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = ((0xA) & 0xFF);
                self.m.w8(esp.wrapping_add(0x1C), ((eax & 0xFF)) as u8);
                if fl_a == fl_b { pc = 0x52C830; continue; }
                pc = 0x52C7E9;
                continue;
            }
            0x52C7E9 => {
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = ((0xD) & 0xFF);
                if fl_a == fl_b { pc = 0x52C830; continue; }
                pc = 0x52C7EE;
                continue;
            }
            0x52C7EE => {
                edx = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(edx.wrapping_add(4));
                ebx = self.m.r32(esp.wrapping_add(0x1C));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x24));
                edx = esp.wrapping_add(0x30);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x38);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebp.wrapping_add(0x284));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C814);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52C814); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C814);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52C829; continue; }
                pc = 0x52C818;
                continue;
            }
            0x52C818 => {
                eax = self.m.r32(ebp.wrapping_add(0x24));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C821);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5640f0(&mut r) { self.gen_bt.push(0x52C821); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C821);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52C829; continue; }
                pc = 0x52C825;
                continue;
            }
            0x52C825 => {
                self.m.w32(esp.wrapping_add(0x14), (edi));
                pc = 0x52C829;
                continue;
            }
            0x52C829 => {
                let addo = edi;
                esi = esi.wrapping_add(edi);
                fl_a = esi; fl_b = addo;
                fl_a = (((self.m.r8(esi) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x52C7D0; continue; }
                pc = 0x52C830;
                continue;
            }
            0x52C830 => {
                esi = self.m.r32(esp.wrapping_add(0x24));
                pc = 0x52C834;
                continue;
            }
            0x52C834 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x52C835;
                continue;
            }
            0x52C835 => {
                let tgt = self.m.r32(0x61A3A0);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C83B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52C83B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C83B);
                pc = 0x52C83B;
                continue;
            }
            0x52C83B => {
                let tgt = self.m.r32(0x61A5B4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C841);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52C841); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C841);
                esi = self.m.r32(esp.wrapping_add(0x14));
                edi = self.m.r32(esp.wrapping_add(0x20));
                pc = 0x52C849;
                continue;
            }
            0x52C849 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x52C860; continue; }
                pc = 0x52C84D;
                continue;
            }
            0x52C84D => {
                edx = self.m.r32(edi);
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 0x5E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C858);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52C858); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C858);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52C995; continue; }
                pc = 0x52C860;
                continue;
            }
            0x52C860 => {
                fl_a = self.m.r32(esp.wrapping_add(0x2C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x52C878; continue; }
                pc = 0x52C867;
                continue;
            }
            0x52C867 => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(4));
                self.m.w32(eax, (0));
                pc = 0x52C878;
                continue;
            }
            0x52C878 => {
                fl_a = esi; fl_b = 1;
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(ecx);
                self.m.w32(edx.wrapping_add(8), (0));
                if fl_a != fl_b { pc = 0x52C8B3; continue; }
                pc = 0x52C88C;
                continue;
            }
            0x52C88C => {
                eax = self.m.r32(ebp.wrapping_add(0x418));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x20074; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C8A6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_526270(&mut r) { self.gen_bt.push(0x52C8A6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C8A6);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x434;
                esp = esp.wrapping_add(0x434);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52C8B3 => {
                fl_a = esi; fl_b = 0xFFFFFFFF;
                if fl_a != fl_b { pc = 0x52C995; continue; }
                pc = 0x52C8BC;
                continue;
            }
            0x52C8BC => {
                ecx = self.m.r32(ebp.wrapping_add(0x418));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x20075; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C8D6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_526270(&mut r) { self.gen_bt.push(0x52C8D6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C8D6);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x434;
                esp = esp.wrapping_add(0x434);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52C8E3 => {
                edx = self.m.r32(ebp.wrapping_add(0x488));
                edi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(edx.wrapping_add(0x7EA4), (edi));
                pc = 0x52C8F1;
                continue;
            }
            0x52C8F1 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C900);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52C900); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C900);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x52C8F1; continue; }
                pc = 0x52C904;
                continue;
            }
            0x52C904 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x3F4)); fl_b = edi;
                esi = ebp.wrapping_add(0x3F4);
                self.m.w32(ebp.wrapping_add(0x410), (edi));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52C92C; continue; }
                pc = 0x52C918;
                continue;
            }
            0x52C918 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                let addo = 0x7718;
                eax = eax.wrapping_add(0x7718);
                fl_a = eax; fl_b = addo;
                edi = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C92A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_526000(&mut r) { self.gen_bt.push(0x52C92A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C92A);
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x52C92C;
                continue;
            }
            0x52C92C => {
                fl_a = self.m.r32(ebp.wrapping_add(0x3F8)); fl_b = edi;
                self.m.w32(esi, (0xFFFFFFFF));
                esi = ebp.wrapping_add(0x3F8);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52C954; continue; }
                pc = 0x52C940;
                continue;
            }
            0x52C940 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                let addo = 0x7650;
                eax = eax.wrapping_add(0x7650);
                fl_a = eax; fl_b = addo;
                edi = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C952);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_526000(&mut r) { self.gen_bt.push(0x52C952); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C140, 0x52C952);
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x52C954;
                continue;
            }
            0x52C954 => {
                fl_a = self.m.r32(esp.wrapping_add(0x2C)); fl_b = edi;
                self.m.w32(esi, (0xFFFFFFFF));
                self.m.w32(ebp.wrapping_add(0x40C), (edi));
                self.m.w32(ebp.wrapping_add(0x450), (edi));
                if fl_a == fl_b { pc = 0x52C979; continue; }
                pc = 0x52C96C;
                continue;
            }
            0x52C96C => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(4));
                self.m.w32(eax, (edi));
                pc = 0x52C979;
                continue;
            }
            0x52C979 => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(ecx);
                eax = 1;
                self.m.w32(edx.wrapping_add(8), (edi));
                self.m.w32(ebp.wrapping_add(0x404), (eax));
                self.m.w32(ebp.wrapping_add(0x3F0), (eax));
                pc = 0x52C995;
                continue;
            }
            0x52C995 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x434;
                esp = esp.wrapping_add(0x434);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x52c9b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_52c9b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x52C9B0, 0);
        let mut pc = 0x52C9B0u32;
        loop {
            match pc {
            0x52C9B0 => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x34;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(eax);
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x52C9D0; continue; }
                pc = 0x52C9C5;
                continue;
            }
            0x52C9C5 => {
                fl_a = self.m.r32(eax.wrapping_add(0x1C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x52C9D0; continue; }
                pc = 0x52C9CB;
                continue;
            }
            0x52C9CB => {
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = ((2) & 0xFF);
                if fl_a > fl_b { pc = 0x52CA29; continue; }
                pc = 0x52C9D0;
                continue;
            }
            0x52C9D0 => {
                eax = self.m.r32(edi);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 0x60; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C9DB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52C9DB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C9B0, 0x52C9DB);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52C9FF; continue; }
                pc = 0x52C9DF;
                continue;
            }
            0x52C9DF => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                self.m.w8(esi.wrapping_add(0x414), (1) as u8);
                ecx = self.m.r32(eax);
                self.m.w32(ecx.wrapping_add(8), (0));
                self.m.w32(esi.wrapping_add(0x404), (1));
                pc = 0x52C9FF;
                continue;
            }
            0x52C9FF => {
                edx = self.m.r32(edi);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 0x61; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52CA0A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52CA0A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C9B0, 0x52CA0A);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52CA29; continue; }
                pc = 0x52CA0E;
                continue;
            }
            0x52CA0E => {
                self.m.w8(esi.wrapping_add(0x414), (0) as u8);
                self.m.w32(esi.wrapping_add(0x404), (1));
                self.m.w32(esi.wrapping_add(0x450), (0));
                pc = 0x52CA29;
                continue;
            }
            0x52CA29 => {
                fl_a = self.m.r32(esi.wrapping_add(0x410)); fl_b = 0;
                if fl_a != fl_b { pc = 0x52CA3F; continue; }
                pc = 0x52CA32;
                continue;
            }
            0x52CA32 => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x414)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x52CAEA; continue; }
                pc = 0x52CA3F;
                continue;
            }
            0x52CA3F => {
                edx = self.m.r32(edi);
                eax = self.m.r32(edx.wrapping_add(8));
                { let v = 0x62; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52CA4A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52CA4A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C9B0, 0x52CA4A);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52CA93; continue; }
                pc = 0x52CA4E;
                continue;
            }
            0x52CA4E => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x410)); fl_b = ecx;
                ecx = (ecx & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                eax = esi.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x2A0);
                ecx = self.m.r32(eax);
                fl_a = ecx; fl_b = 0x20;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x52CA6C; continue; }
                pc = 0x52CA67;
                continue;
            }
            0x52CA67 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax, (ecx));
                pc = 0x52CA6C;
                continue;
            }
            0x52CA6C => {
                fl_a = self.m.r32(esi.wrapping_add(0x410)); fl_b = 0;
                self.m.w32(esi.wrapping_add(0x404), (1));
                if fl_a != fl_b { pc = 0x52CA93; continue; }
                pc = 0x52CA7F;
                continue;
            }
            0x52CA7F => {
                eax = self.m.r32(esi.wrapping_add(0x2A4));
                fl_a = self.m.r32(esi.wrapping_add(0x2A0)); fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x52CA93; continue; }
                pc = 0x52CA8D;
                continue;
            }
            0x52CA8D => {
                self.m.w32(esi.wrapping_add(0x2A0), (eax));
                pc = 0x52CA93;
                continue;
            }
            0x52CA93 => {
                edx = self.m.r32(edi);
                eax = self.m.r32(edx.wrapping_add(8));
                { let v = 0x63; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52CA9E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52CA9E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52C9B0, 0x52CA9E);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52CAEA; continue; }
                pc = 0x52CAA2;
                continue;
            }
            0x52CAA2 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x410)); fl_b = ecx;
                ecx = (ecx & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                eax = esi.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x2A0);
                ecx = self.m.r32(eax);
                fl_a = ecx; fl_b = self.m.r32(esi.wrapping_add(0x2A8));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x52CAC3; continue; }
                pc = 0x52CABE;
                continue;
            }
            0x52CABE => {
                let addo = 0xFFFFFFFF;
                ecx = ecx.wrapping_add(0xFFFFFFFF);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax, (ecx));
                pc = 0x52CAC3;
                continue;
            }
            0x52CAC3 => {
                fl_a = self.m.r32(esi.wrapping_add(0x410)); fl_b = 0;
                self.m.w32(esi.wrapping_add(0x404), (1));
                if fl_a == fl_b { pc = 0x52CAEA; continue; }
                pc = 0x52CAD6;
                continue;
            }
            0x52CAD6 => {
                eax = self.m.r32(esi.wrapping_add(0x2A0));
                fl_a = self.m.r32(esi.wrapping_add(0x2A4)); fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x52CAEA; continue; }
                pc = 0x52CAE4;
                continue;
            }
            0x52CAE4 => {
                self.m.w32(esi.wrapping_add(0x2A4), (eax));
                pc = 0x52CAEA;
                continue;
            }
            0x52CAEA => {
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

    /// WA 0x52caf0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_52caf0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x52CAF0, 0);
        let mut pc = 0x52CAF0u32;
        loop {
            match pc {
            0x52CAF0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi.wrapping_add(0x488));
                ebx = self.m.r32(eax);
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0x1C)); fl_b = ebp;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x52CB51; continue; }
                pc = 0x52CB06;
                continue;
            }
            0x52CB06 => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x491)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x52CB51; continue; }
                pc = 0x52CB0F;
                continue;
            }
            0x52CB0F => {
                fl_a = self.m.r32(esi.wrapping_add(0x410)); fl_b = ebp;
                if fl_a == fl_b { pc = 0x52CB4B; continue; }
                pc = 0x52CB17;
                continue;
            }
            0x52CB17 => {
                eax = self.m.r32(esi.wrapping_add(0x28));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52CB21);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52c140(&mut r) { self.gen_bt.push(0x52CB21); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52CAF0, 0x52CB21);
                eax = self.m.r32(esi.wrapping_add(0x28));
                fl_a = self.m.r32(eax.wrapping_add(0x18)); fl_b = ebp;
                if fl_a == fl_b { pc = 0x52D095; continue; }
                pc = 0x52CB2D;
                continue;
            }
            0x52CB2D => {
                ecx = self.m.r32(esi.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (((self.m.r8(edx.wrapping_add(0xD9DC)) as u32) as u8 as i8 as i32) as u32);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52CB45);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52b450(&mut r) { self.gen_bt.push(0x52CB45); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52CAF0, 0x52CB45);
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
            0x52CB4B => {
                self.m.w32(eax.wrapping_add(0x7EA4), (ebp));
                pc = 0x52CB51;
                continue;
            }
            0x52CB51 => {
                fl_a = self.m.r32(esi.wrapping_add(0x410)); fl_b = ebp;
                if fl_a == fl_b { pc = 0x52CB66; continue; }
                pc = 0x52CB59;
                continue;
            }
            0x52CB59 => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x52D095; continue; }
                pc = 0x52CB66;
                continue;
            }
            0x52CB66 => {
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52CB6F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52CB6F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52CAF0, 0x52CB6F);
                eax = self.m.r32(esi.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x1C)); fl_b = ebp;
                if fl_a != fl_b { pc = 0x52CB90; continue; }
                pc = 0x52CB7A;
                continue;
            }
            0x52CB7A => {
                eax = self.m.r32(eax);
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = ebp;
                if fl_a == fl_b { pc = 0x52CB90; continue; }
                pc = 0x52CB81;
                continue;
            }
            0x52CB81 => {
                self.m.w32(eax.wrapping_add(8), (ebp));
                ecx = self.m.r32(esi.wrapping_add(0x24));
                fl_a = ecx; fl_b = ebp;
                if fl_a == fl_b { pc = 0x52CB90; continue; }
                pc = 0x52CB8B;
                continue;
            }
            0x52CB8B => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52CB90);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5640b0(&mut r) { self.gen_bt.push(0x52CB90); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52CAF0, 0x52CB90);
                pc = 0x52CB90;
                continue;
            }
            0x52CB90 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52CB95);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52c9b0(&mut r) { self.gen_bt.push(0x52CB95); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52CAF0, 0x52CB95);
                ecx = self.m.r32(esi.wrapping_add(0x488));
                edx = self.m.r32(ecx);
                fl_a = self.m.r32(edx.wrapping_add(8)); fl_b = ebp;
                if fl_a != fl_b { pc = 0x52CFC3; continue; }
                pc = 0x52CBA6;
                continue;
            }
            0x52CBA6 => {
                eax = self.m.r32(ebx);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 0x5E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52CBB1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52CBB1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52CAF0, 0x52CBB1);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x52CFC3; continue; }
                pc = 0x52CBB9;
                continue;
            }
            0x52CBB9 => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = (((eax & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x52CBD3; continue; }
                pc = 0x52CBC1;
                continue;
            }
            0x52CBC1 => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x98AC)); fl_b = ebp;
                if fl_a == fl_b { pc = 0x52CEE3; continue; }
                pc = 0x52CBD3;
                continue;
            }
            0x52CBD3 => {
                ebp = 1;
                edi = ebp;
                pc = 0x52CBE0;
                continue;
            }
            0x52CBE0 => {
                edx = self.m.r32(ebx);
                edx = self.m.r32(edx.wrapping_add(0xC));
                eax = edi.wrapping_add(0x64);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52CBED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52CBED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52CAF0, 0x52CBED);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x52CBFD; continue; }
                pc = 0x52CBF1;
                continue;
            }
            0x52CBF1 => {
                let addo = ebp;
                edi = edi.wrapping_add(ebp);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = 9;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x52CBE0; continue; }
                pc = 0x52CBF8;
                continue;
            }
            0x52CBF8 => {
                pc = 0x52CCDA;
                continue;
            }
            0x52CBFD => {
                eax = self.m.r32(ebx);
                edx = self.m.r32(eax.wrapping_add(4));
                { let v = 0x64; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52CC08);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52CC08); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52CAF0, 0x52CC08);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52CC0F; continue; }
                pc = 0x52CC0C;
                continue;
            }
            0x52CC0C => {
                let addo = 9;
                edi = edi.wrapping_add(9);
                fl_a = edi; fl_b = addo;
                pc = 0x52CC0F;
                continue;
            }
            0x52CC0F => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x52CCDA; continue; }
                pc = 0x52CC17;
                continue;
            }
            0x52CC17 => {
                eax = self.m.r32(ebx);
                edx = self.m.r32(eax.wrapping_add(4));
                { let v = 0x33; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                fl_a = edi; fl_b = ebp;
                edi = edi.wrapping_sub(ebp);
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52CC24);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52CC24); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52CAF0, 0x52CC24);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52CC56; continue; }
                pc = 0x52CC28;
                continue;
            }
            0x52CC28 => {
                eax = (self.m.r16(edi.wrapping_mul(2).wrapping_add(0x6AD298)) as u32);
                ecx = self.m.r32(esi.wrapping_add(0x488));
                fl_c = ((eax as u64) >> (32 - 15)) as u32 & 1;
                eax = eax.wrapping_shl(0xF & 31);
                fl_a = eax; fl_b = 0;
                self.m.w32(ecx.wrapping_add(0x72D8), (eax));
                eax = self.m.r32(esi.wrapping_add(0x488));
                edx = self.m.r32(eax.wrapping_add(0x24));
                ecx = self.m.r32(edx.wrapping_add(0xD988));
                self.m.w32(eax.wrapping_add(0x72DC), (ecx));
                pc = 0x52CCAC;
                continue;
            }
            0x52CC56 => {
                edx = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x72D8), (0x10000));
                ebp = self.m.r32(esi.wrapping_add(0x488));
                eax = (self.m.r16(edi.wrapping_mul(2).wrapping_add(0x6AD298)) as u32);
                ecx = self.m.r32(ebp.wrapping_add(0x24));
                { let p = (eax as i32 as i64) * (self.m.r32(ecx.wrapping_add(0xD988)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52CC88);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db650(&mut r) { self.gen_bt.push(0x52CC88); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52CAF0, 0x52CC88);
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x52CCA1; continue; }
                pc = 0x52CC8C;
                continue;
            }
            0x52CC8C => {
                if (fl_a as i32) > 0 { pc = 0x52CC95; continue; }
                pc = 0x52CC8E;
                continue;
            }
            0x52CC8E => {
                fl_a = eax; fl_b = 0x7FFFFFFF;
                if fl_a <= fl_b { pc = 0x52CCA1; continue; }
                pc = 0x52CC95;
                continue;
            }
            0x52CC95 => {
                self.m.w32(ebp.wrapping_add(0x72DC), (0x7FFFFFFF));
                pc = 0x52CCA7;
                continue;
            }
            0x52CCA1 => {
                self.m.w32(ebp.wrapping_add(0x72DC), (eax));
                pc = 0x52CCA7;
                continue;
            }
            0x52CCA7 => {
                ebp = 1;
                pc = 0x52CCAC;
                continue;
            }
            0x52CCAC => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x52CCD0; continue; }
                pc = 0x52CCB8;
                continue;
            }
            0x52CCB8 => {
                ecx = self.m.r32(eax.wrapping_add(8));
                edi = self.m.r32(eax.wrapping_add(0x72DC));
                edx = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x72D8));
                edx = self.m.r32(edx.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52CCD0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52CCD0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52CAF0, 0x52CCD0);
                pc = 0x52CCD0;
                continue;
            }
            0x52CCD0 => {
                self.m.w32(esi.wrapping_add(0xEC), (0xFFFFFFFF));
                pc = 0x52CCDA;
                continue;
            }
            0x52CCDA => {
                eax = self.m.r32(ebx);
                edx = self.m.r32(eax.wrapping_add(8));
                { let v = 0x32; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52CCE5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52CCE5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52CAF0, 0x52CCE5);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52CCFE; continue; }
                pc = 0x52CCE9;
                continue;
            }
            0x52CCE9 => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = self.m.r32(eax.wrapping_add(0x5CC));
                self.m.w32(ecx.wrapping_add(0xF344), (edx));
                pc = 0x52CCFE;
                continue;
            }
            0x52CCFE => {
                eax = self.m.r32(ebx);
                edx = self.m.r32(eax.wrapping_add(8));
                { let v = 0x31; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52CD09);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52CD09); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52CAF0, 0x52CD09);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52CD4F; continue; }
                pc = 0x52CD0D;
                continue;
            }
            0x52CD0D => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(eax.wrapping_add(0x72D8), (ebp));
                ecx = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0x72DC), (ebp));
                eax = self.m.r32(esi.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x52CD49; continue; }
                pc = 0x52CD31;
                continue;
            }
            0x52CD31 => {
                ecx = self.m.r32(eax.wrapping_add(8));
                edi = self.m.r32(eax.wrapping_add(0x72DC));
                edx = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x72D8));
                edx = self.m.r32(edx.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52CD49);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52CD49); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52CAF0, 0x52CD49);
                pc = 0x52CD49;
                continue;
            }
            0x52CD49 => {
                let addo = ebp;
                { let v = (self.m.r32(esi.wrapping_add(0xEC)).wrapping_add(ebp)); self.m.w32(esi.wrapping_add(0xEC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xEC)); fl_b = addo;
                pc = 0x52CD4F;
                continue;
            }
            0x52CD4F => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x52CDB9; continue; }
                pc = 0x52CD58;
                continue;
            }
            0x52CD58 => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x491)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x52CDB9; continue; }
                pc = 0x52CD61;
                continue;
            }
            0x52CD61 => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x1C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x52CDB9; continue; }
                pc = 0x52CD6D;
                continue;
            }
            0x52CD6D => {
                ecx = self.m.r32(eax);
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 0x2F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52CD78);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52CD78); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52CAF0, 0x52CD78);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52CDB9; continue; }
                pc = 0x52CD7C;
                continue;
            }
            0x52CD7C => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(eax);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 0x33; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52CD8D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52CD8D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52CAF0, 0x52CD8D);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52CDA4; continue; }
                pc = 0x52CD91;
                continue;
            }
            0x52CD91 => {
                ecx = self.m.r32(esi.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                self.m.w32(edx.wrapping_add(0xF344), (0));
                pc = 0x52CDA4;
                continue;
            }
            0x52CDA4 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52CDAA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_534540(&mut r) { self.gen_bt.push(0x52CDAA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52CAF0, 0x52CDAA);
                ecx = self.m.r32(esi.wrapping_add(0x40));
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52CDB7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52CDB7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52CAF0, 0x52CDB7);
                pc = 0x52CE23;
                continue;
            }
            0x52CDB9 => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x98AC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x52CE23; continue; }
                pc = 0x52CDC8;
                continue;
            }
            0x52CDC8 => {
                fl_a = self.m.r32(eax.wrapping_add(0x98B0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x52CE23; continue; }
                pc = 0x52CDD1;
                continue;
            }
            0x52CDD1 => {
                eax = self.m.r32(eax);
                edx = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 0x2F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52CDDE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52CDDE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52CAF0, 0x52CDDE);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52CE23; continue; }
                pc = 0x52CDE2;
                continue;
            }
            0x52CDE2 => {
                ecx = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(ecx);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 0x33; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52CDF3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52CDF3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52CAF0, 0x52CDF3);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52CE0A; continue; }
                pc = 0x52CDF7;
                continue;
            }
            0x52CDF7 => {
                ecx = self.m.r32(esi.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                self.m.w32(edx.wrapping_add(0xF344), (0));
                pc = 0x52CE0A;
                continue;
            }
            0x52CE0A => {
                eax = self.m.r32(esi.wrapping_add(0xEC));
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x460), (ebp));
                if (fl_a as i32) < 0 { pc = 0x52CE23; continue; }
                pc = 0x52CE1A;
                continue;
            }
            0x52CE1A => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_add(0xEC), (eax));
                pc = 0x52CE23;
                continue;
            }
            0x52CE23 => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x52CE65; continue; }
                pc = 0x52CE2C;
                continue;
            }
            0x52CE2C => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x491)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x52CE65; continue; }
                pc = 0x52CE35;
                continue;
            }
            0x52CE35 => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x1C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x52CE65; continue; }
                pc = 0x52CE41;
                continue;
            }
            0x52CE41 => {
                ecx = self.m.r32(eax);
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 0x35; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52CE4C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52CE4C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52CAF0, 0x52CE4C);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52CE65; continue; }
                pc = 0x52CE50;
                continue;
            }
            0x52CE50 => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                self.m.w8(ecx.wrapping_add(0xF348), (1) as u8);
                pc = 0x52CEE8;
                continue;
            }
            0x52CE65 => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x98AC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x52CEE8; continue; }
                pc = 0x52CE74;
                continue;
            }
            0x52CE74 => {
                fl_a = self.m.r32(eax.wrapping_add(0x98B0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x52CEE8; continue; }
                pc = 0x52CE7D;
                continue;
            }
            0x52CE7D => {
                eax = self.m.r32(eax);
                edx = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 0x35; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52CE8A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52CE8A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52CAF0, 0x52CE8A);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52CEE8; continue; }
                pc = 0x52CE8E;
                continue;
            }
            0x52CE8E => {
                ecx = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0x98B0), (ebp));
                eax = self.m.r32(esi.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x52CEB2; continue; }
                pc = 0x52CEA6;
                continue;
            }
            0x52CEA6 => {
                eax = self.m.r32(eax.wrapping_add(8));
                edx = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(0x2C));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52CEB2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52CEB2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52CAF0, 0x52CEB2);
                pc = 0x52CEB2;
                continue;
            }
            0x52CEB2 => {
                ecx = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0x72D8), (0x10000));
                eax = self.m.r32(esi.wrapping_add(0x488));
                edx = self.m.r32(eax.wrapping_add(0x24));
                ecx = self.m.r32(edx.wrapping_add(0xD988));
                self.m.w32(eax.wrapping_add(0x72DC), (ecx));
                self.m.w32(esi.wrapping_add(0xEC), (0xFFFFFFFF));
                pc = 0x52CEE8;
                continue;
            }
            0x52CEE3 => {
                ebp = 1;
                pc = 0x52CEE8;
                continue;
            }
            0x52CEE8 => {
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(8));
                { let v = 0x25; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52CEF3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52CEF3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52CAF0, 0x52CEF3);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52CF43; continue; }
                pc = 0x52CEF7;
                continue;
            }
            0x52CEF7 => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                let addo = ebp;
                { let v = (self.m.r32(eax.wrapping_add(0x764C)).wrapping_add(ebp)); self.m.w32(eax.wrapping_add(0x764C), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x764C)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xF390)); fl_b = 0;
                if fl_a == fl_b { pc = 0x52CF24; continue; }
                pc = 0x52CF15;
                continue;
            }
            0x52CF15 => {
                fl_a = self.m.r32(eax.wrapping_add(0x764C)); fl_b = 3;
                if fl_a != fl_b { pc = 0x52CF24; continue; }
                pc = 0x52CF1E;
                continue;
            }
            0x52CF1E => {
                let addo = ebp;
                { let v = (self.m.r32(eax.wrapping_add(0x764C)).wrapping_add(ebp)); self.m.w32(eax.wrapping_add(0x764C), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x764C)); fl_b = addo;
                pc = 0x52CF24;
                continue;
            }
            0x52CF24 => {
                ecx = self.m.r32(esi.wrapping_add(0x488));
                eax = self.m.r32(ecx.wrapping_add(0x764C));
                fl_a = eax; fl_b = 5;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x52CF39; continue; }
                pc = 0x52CF35;
                continue;
            }
            0x52CF35 => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x52CF43; continue; }
                pc = 0x52CF39;
                continue;
            }
            0x52CF39 => {
                self.m.w32(ecx.wrapping_add(0x764C), (0));
                pc = 0x52CF43;
                continue;
            }
            0x52CF43 => {
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(8));
                { let v = 0x26; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52CF4E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52CF4E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52CAF0, 0x52CF4E);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52CF83; continue; }
                pc = 0x52CF52;
                continue;
            }
            0x52CF52 => {
                ecx = self.m.r32(esi.wrapping_add(0x488));
                eax = self.m.r32(ecx.wrapping_add(0x45D8));
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = ebp;
                { let v = (self.m.r32(ecx.wrapping_add(0x7640)).wrapping_add(ebp)); self.m.w32(ecx.wrapping_add(0x7640), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x7640)); fl_b = addo;
                ecx = self.m.r32(esi.wrapping_add(0x488));
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(ecx.wrapping_add(0x7640)); fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x52CF83; continue; }
                pc = 0x52CF79;
                continue;
            }
            0x52CF79 => {
                self.m.w32(ecx.wrapping_add(0x7640), (0));
                pc = 0x52CF83;
                continue;
            }
            0x52CF83 => {
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 0x29; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52CF8E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52CF8E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52CAF0, 0x52CF8E);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52CF9E; continue; }
                pc = 0x52CF92;
                continue;
            }
            0x52CF92 => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                { let v = (self.m.r32(eax.wrapping_add(0x7648)) ^ ebp); self.m.w32(eax.wrapping_add(0x7648), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x7648)); fl_b = 0;
                pc = 0x52CF9E;
                continue;
            }
            0x52CF9E => {
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 0x27; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52CFA9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52CFA9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52CAF0, 0x52CFA9);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52D095; continue; }
                pc = 0x52CFB1;
                continue;
            }
            0x52CFB1 => {
                esi = self.m.r32(esi.wrapping_add(0x488));
                { let v = (self.m.r32(esi.wrapping_add(0x7644)) ^ ebp); self.m.w32(esi.wrapping_add(0x7644), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x7644)); fl_b = 0;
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
            0x52CFC3 => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x1C)); fl_b = ebp;
                if fl_a != fl_b { pc = 0x52D00C; continue; }
                pc = 0x52CFCE;
                continue;
            }
            0x52CFCE => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x491)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x52D00C; continue; }
                pc = 0x52CFD7;
                continue;
            }
            0x52CFD7 => {
                fl_a = self.m.r32(esi.wrapping_add(0x410)); fl_b = ebp;
                if fl_a != fl_b { pc = 0x52D00C; continue; }
                pc = 0x52CFDF;
                continue;
            }
            0x52CFDF => {
                fl_a = self.m.r32(esi.wrapping_add(0x460)); fl_b = ebp;
                if fl_a != fl_b { pc = 0x52CFEF; continue; }
                pc = 0x52CFE7;
                continue;
            }
            0x52CFE7 => {
                fl_a = self.m.r32(eax.wrapping_add(0x98AC)); fl_b = ebp;
                if fl_a == fl_b { pc = 0x52D00C; continue; }
                pc = 0x52CFEF;
                continue;
            }
            0x52CFEF => {
                ecx = self.m.r32(esi.wrapping_add(0x418));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x78; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52D006);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_526270(&mut r) { self.gen_bt.push(0x52D006); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52CAF0, 0x52D006);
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
            0x52D00C => {
                edi = 1;
                self.m.w32(esi.wrapping_add(0x40C), (edi));
                pc = 0x52D020;
                continue;
            }
            0x52D020 => {
                edx = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(edx);
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x14));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52D02F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52D02F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52CAF0, 0x52D02F);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x52D020; continue; }
                pc = 0x52D033;
                continue;
            }
            0x52D033 => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = (((eax & 0xFF)) & 0xFF);
                self.m.w32(esi.wrapping_add(0x410), (edi));
                self.m.w32(esi.wrapping_add(0x404), (edi));
                self.m.w32(esi.wrapping_add(0x3F0), (edi));
                if fl_a != fl_b { pc = 0x52D095; continue; }
                pc = 0x52D04D;
                continue;
            }
            0x52D04D => {
                ecx = self.m.r32(esi.wrapping_add(0x488));
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x7718;
                ecx = ecx.wrapping_add(0x7718);
                fl_a = ecx; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52D060);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_525f50(&mut r) { self.gen_bt.push(0x52D060); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52CAF0, 0x52D060);
                self.m.w32(esi.wrapping_add(0x3F4), (eax));
                eax = self.m.r32(esi.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x1C)); fl_b = ebp;
                if fl_a != fl_b { pc = 0x52D095; continue; }
                pc = 0x52D071;
                continue;
            }
            0x52D071 => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x491)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x52D095; continue; }
                pc = 0x52D07A;
                continue;
            }
            0x52D07A => {
                fl_a = self.m.r32(esi.wrapping_add(0x3F8)); fl_b = ebp;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x52D095; continue; }
                pc = 0x52D082;
                continue;
            }
            0x52D082 => {
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax.wrapping_add(0x7650);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52D08F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_525f50(&mut r) { self.gen_bt.push(0x52D08F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52CAF0, 0x52D08F);
                self.m.w32(esi.wrapping_add(0x3F8), (eax));
                pc = 0x52D095;
                continue;
            }
            0x52D095 => {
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

    /// WA 0x52d190 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_52d190(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x52D190, 0);
        let mut pc = 0x52D190u32;
        loop {
            match pc {
            0x52D190 => {
                fl_a = esp; fl_b = 0x418;
                esp = esp.wrapping_sub(0x418);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x424));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(eax.wrapping_add(0x1C));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                eax = self.m.r32(eax.wrapping_add(8));
                fl_a = eax & eax; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                self.m.w32(esp.wrapping_add(0x14), (0));
                if (fl_a as i32) <= 0 { pc = 0x52D782; continue; }
                pc = 0x52D1C5;
                continue;
            }
            0x52D1C5 => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                eax = self.m.r32(esp.wrapping_add(0x18));
                ecx = edx;
                ecx = ecx.wrapping_mul(0x68);
                esi = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x24));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = ecx;
                if fl_a == fl_b { pc = 0x52D771; continue; }
                pc = 0x52D1E1;
                continue;
            }
            0x52D1E1 => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                ebx = self.m.r32(eax);
                edi = eax.wrapping_add(8);
                fl_a = edi; fl_b = ecx;
                if fl_a == fl_b { pc = 0x52D771; continue; }
                pc = 0x52D1F1;
                continue;
            }
            0x52D1F1 => {
                fl_a = ebx; fl_b = 0x40C;
                if fl_a > fl_b { pc = 0x52D771; continue; }
                pc = 0x52D1FD;
                continue;
            }
            0x52D1FD => {
                fl_a = ebx; fl_b = 4;
                ebx = ebx.wrapping_sub(4);
                if fl_a == fl_b { pc = 0x52D21A; continue; }
                pc = 0x52D202;
                continue;
            }
            0x52D202 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi.wrapping_add(4);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x28);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52D211);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x52D211); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52D190, 0x52D211);
                edx = self.m.r32(esp.wrapping_add(0x20));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x52D21A;
                continue;
            }
            0x52D21A => {
                edi = self.m.r32(edi);
                eax = edi.wrapping_sub(6);
                fl_a = eax; fl_b = 0x6E;
                if fl_a > fl_b { pc = 0x52D771; continue; }
                pc = 0x52D228;
                continue;
            }
            0x52D228 => {
                eax = (self.m.r8(eax.wrapping_add(0x52D7B8)) as u32);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x52D790));
                continue;
            }
            0x52D236 => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                fl_a = eax; fl_b = ecx;
                if fl_a == fl_b { pc = 0x52D25B; continue; }
                pc = 0x52D23D;
                continue;
            }
            0x52D23D => {
                eax = self.m.r32(eax.wrapping_add(4));
                fl_a = eax; fl_b = ecx;
                self.m.w32(esi.wrapping_add(0x14), (eax));
                if fl_a != fl_b { pc = 0x52D252; continue; }
                pc = 0x52D247;
                continue;
            }
            0x52D247 => {
                self.m.w32(esi.wrapping_add(0x10), (ecx));
                self.m.w32(esi.wrapping_add(0xC), (ecx));
                self.m.w32(esi.wrapping_add(8), (ecx));
                pc = 0x52D257;
                continue;
            }
            0x52D252 => {
                fl_a = eax; fl_b = self.m.r32(esi);
                eax = eax.wrapping_sub(self.m.r32(esi));
                self.m.w32(esi.wrapping_add(0xC), (eax));
                pc = 0x52D257;
                continue;
            }
            0x52D257 => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(esi.wrapping_add(0x18)).wrapping_add(0xFFFFFFFF)); self.m.w32(esi.wrapping_add(0x18), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x18)); fl_b = addo;
                pc = 0x52D25B;
                continue;
            }
            0x52D25B => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x491)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x52D2A0; continue; }
                pc = 0x52D264;
                continue;
            }
            0x52D264 => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = self.m.r32(ecx.wrapping_add(0x98AC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x52D2A0; continue; }
                pc = 0x52D273;
                continue;
            }
            0x52D273 => {
                eax = self.m.r32(ebp.wrapping_add(0x50));
                esi = ebx.wrapping_add(3);
                esi = esi & 0xFFFFFFFC;
                fl_a = esi; fl_b = 0;
                ecx = esi.wrapping_add(4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52D284);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9330(&mut r) { self.gen_bt.push(0x52D284); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52D190, 0x52D284);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52D2A0; continue; }
                pc = 0x52D288;
                continue;
            }
            0x52D288 => {
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(eax, (edi));
                if fl_a == 0 { pc = 0x52D2A0; continue; }
                pc = 0x52D28E;
                continue;
            }
            0x52D28E => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x24);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52D29D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x52D29D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52D190, 0x52D29D);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x52D2A0;
                continue;
            }
            0x52D2A0 => {
                eax = self.m.r32(esp.wrapping_add(0x24));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x18));
                ecx = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52D2B0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52e000(&mut r) { self.gen_bt.push(0x52D2B0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52D190, 0x52D2B0);
                pc = 0x52D1C5;
                continue;
            }
            0x52D2B5 => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                fl_a = eax; fl_b = ecx;
                if fl_a == fl_b { pc = 0x52D2DA; continue; }
                pc = 0x52D2BC;
                continue;
            }
            0x52D2BC => {
                eax = self.m.r32(eax.wrapping_add(4));
                fl_a = eax; fl_b = ecx;
                self.m.w32(esi.wrapping_add(0x14), (eax));
                if fl_a != fl_b { pc = 0x52D2D1; continue; }
                pc = 0x52D2C6;
                continue;
            }
            0x52D2C6 => {
                self.m.w32(esi.wrapping_add(0x10), (ecx));
                self.m.w32(esi.wrapping_add(0xC), (ecx));
                self.m.w32(esi.wrapping_add(8), (ecx));
                pc = 0x52D2D6;
                continue;
            }
            0x52D2D1 => {
                fl_a = eax; fl_b = self.m.r32(esi);
                eax = eax.wrapping_sub(self.m.r32(esi));
                self.m.w32(esi.wrapping_add(0xC), (eax));
                pc = 0x52D2D6;
                continue;
            }
            0x52D2D6 => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(esi.wrapping_add(0x18)).wrapping_add(0xFFFFFFFF)); self.m.w32(esi.wrapping_add(0x18), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x18)); fl_b = addo;
                pc = 0x52D2DA;
                continue;
            }
            0x52D2DA => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x491)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x52D31F; continue; }
                pc = 0x52D2E3;
                continue;
            }
            0x52D2E3 => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = self.m.r32(ecx.wrapping_add(0x98AC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x52D31F; continue; }
                pc = 0x52D2F2;
                continue;
            }
            0x52D2F2 => {
                eax = self.m.r32(ebp.wrapping_add(0x50));
                esi = ebx.wrapping_add(3);
                esi = esi & 0xFFFFFFFC;
                fl_a = esi; fl_b = 0;
                ecx = esi.wrapping_add(4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52D303);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9330(&mut r) { self.gen_bt.push(0x52D303); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52D190, 0x52D303);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52D31F; continue; }
                pc = 0x52D307;
                continue;
            }
            0x52D307 => {
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(eax, (edi));
                if fl_a == 0 { pc = 0x52D31F; continue; }
                pc = 0x52D30D;
                continue;
            }
            0x52D30D => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x24);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52D31C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x52D31C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52D190, 0x52D31C);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x52D31F;
                continue;
            }
            0x52D31F => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(esp.wrapping_add(0x14));
                self.m.w8(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x7DE3), (1) as u8);
                edx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x79;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52D1C5; continue; }
                pc = 0x52D347;
                continue;
            }
            0x52D347 => {
                ecx = self.m.r32(ebp.wrapping_add(8));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0xC));
                eax = esp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52D360);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52D360); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52D190, 0x52D360);
                pc = 0x52D1C5;
                continue;
            }
            0x52D365 => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                fl_a = eax; fl_b = ecx;
                if fl_a == fl_b { pc = 0x52D38A; continue; }
                pc = 0x52D36C;
                continue;
            }
            0x52D36C => {
                eax = self.m.r32(eax.wrapping_add(4));
                fl_a = eax; fl_b = ecx;
                self.m.w32(esi.wrapping_add(0x14), (eax));
                if fl_a != fl_b { pc = 0x52D381; continue; }
                pc = 0x52D376;
                continue;
            }
            0x52D376 => {
                self.m.w32(esi.wrapping_add(0x10), (ecx));
                self.m.w32(esi.wrapping_add(0xC), (ecx));
                self.m.w32(esi.wrapping_add(8), (ecx));
                pc = 0x52D386;
                continue;
            }
            0x52D381 => {
                fl_a = eax; fl_b = self.m.r32(esi);
                eax = eax.wrapping_sub(self.m.r32(esi));
                self.m.w32(esi.wrapping_add(0xC), (eax));
                pc = 0x52D386;
                continue;
            }
            0x52D386 => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(esi.wrapping_add(0x18)).wrapping_add(0xFFFFFFFF)); self.m.w32(esi.wrapping_add(0x18), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x18)); fl_b = addo;
                pc = 0x52D38A;
                continue;
            }
            0x52D38A => {
                fl_a = self.m.r32(ebp.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x128)); fl_b = ecx;
                if fl_a != fl_b { pc = 0x52D1C5; continue; }
                pc = 0x52D397;
                continue;
            }
            0x52D397 => {
                eax = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(ebp.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0xF4), (eax));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(ecx.wrapping_add(0x24));
                ecx = (self.m.r16(eax.wrapping_add(0xD788)) as u32);
                ecx = ecx.wrapping_mul(0x32);
                self.m.w32(ebp.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x15C), (ecx));
                self.m.w32(ebp.wrapping_add(0x3F0), (1));
                pc = 0x52D1C5;
                continue;
            }
            0x52D3CB => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                fl_a = eax; fl_b = ecx;
                if fl_a == fl_b { pc = 0x52D3F0; continue; }
                pc = 0x52D3D2;
                continue;
            }
            0x52D3D2 => {
                eax = self.m.r32(eax.wrapping_add(4));
                fl_a = eax; fl_b = ecx;
                self.m.w32(esi.wrapping_add(0x14), (eax));
                if fl_a != fl_b { pc = 0x52D3E7; continue; }
                pc = 0x52D3DC;
                continue;
            }
            0x52D3DC => {
                self.m.w32(esi.wrapping_add(0x10), (ecx));
                self.m.w32(esi.wrapping_add(0xC), (ecx));
                self.m.w32(esi.wrapping_add(8), (ecx));
                pc = 0x52D3EC;
                continue;
            }
            0x52D3E7 => {
                fl_a = eax; fl_b = self.m.r32(esi);
                eax = eax.wrapping_sub(self.m.r32(esi));
                self.m.w32(esi.wrapping_add(0xC), (eax));
                pc = 0x52D3EC;
                continue;
            }
            0x52D3EC => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(esi.wrapping_add(0x18)).wrapping_add(0xFFFFFFFF)); self.m.w32(esi.wrapping_add(0x18), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x18)); fl_b = addo;
                pc = 0x52D3F0;
                continue;
            }
            0x52D3F0 => {
                fl_a = self.m.r32(ebp.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x128)); fl_b = ecx;
                if fl_a != fl_b { pc = 0x52D1C5; continue; }
                pc = 0x52D3FD;
                continue;
            }
            0x52D3FD => {
                edx = self.m.r32(ebp.wrapping_add(0xC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52D407);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_532330(&mut r) { self.gen_bt.push(0x52D407); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52D190, 0x52D407);
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                eax = self.m.r32(ecx.wrapping_add(0xC));
                ecx = self.m.r32(ecx);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x52D429; continue; }
                pc = 0x52D417;
                continue;
            }
            0x52D417 => {
                edx = (self.m.r8(ecx) as u32);
                esi = esi.rotate_left(3 & 31);
                fl_a = esi; fl_b = 0;
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = edx;
                esi = esi.wrapping_add(edx);
                fl_a = esi; fl_b = addo;
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x52D417; continue; }
                pc = 0x52D429;
                continue;
            }
            0x52D429 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x20));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x48));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52D439);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52D439); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52D190, 0x52D439);
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                esi = self.m.r32(esp.wrapping_add(0x20));
                fl_a = esi; fl_b = eax;
                if fl_a == fl_b { pc = 0x52D489; continue; }
                pc = 0x52D443;
                continue;
            }
            0x52D443 => {
                edi = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(ebp.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0x128), (0xFFFFFFFF));
                self.m.w32(ebp.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0x190), (ebx));
                eax = self.m.r32(ebp.wrapping_add(0x50));
                ecx = 0xC;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52D466);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9330(&mut r) { self.gen_bt.push(0x52D466); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52D190, 0x52D466);
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x52D476; continue; }
                pc = 0x52D46A;
                continue;
            }
            0x52D46A => {
                self.m.w32(eax, (0x6B));
                self.m.w32(eax.wrapping_add(4), (esi));
                self.m.w32(eax.wrapping_add(8), (edi));
                pc = 0x52D476;
                continue;
            }
            0x52D476 => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52D484);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52D484); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52D190, 0x52D484);
                pc = 0x52D1C5;
                continue;
            }
            0x52D489 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(ebp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x128), (1));
                self.m.w32(ebp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x190), (ebx));
                pc = 0x52D1C5;
                continue;
            }
            0x52D4A4 => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                fl_a = eax; fl_b = ecx;
                if fl_a == fl_b { pc = 0x52D4C9; continue; }
                pc = 0x52D4AB;
                continue;
            }
            0x52D4AB => {
                eax = self.m.r32(eax.wrapping_add(4));
                fl_a = eax; fl_b = ecx;
                self.m.w32(esi.wrapping_add(0x14), (eax));
                if fl_a != fl_b { pc = 0x52D4C0; continue; }
                pc = 0x52D4B5;
                continue;
            }
            0x52D4B5 => {
                self.m.w32(esi.wrapping_add(0x10), (ecx));
                self.m.w32(esi.wrapping_add(0xC), (ecx));
                self.m.w32(esi.wrapping_add(8), (ecx));
                pc = 0x52D4C5;
                continue;
            }
            0x52D4C0 => {
                fl_a = eax; fl_b = self.m.r32(esi);
                eax = eax.wrapping_sub(self.m.r32(esi));
                self.m.w32(esi.wrapping_add(0xC), (eax));
                pc = 0x52D4C5;
                continue;
            }
            0x52D4C5 => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(esi.wrapping_add(0x18)).wrapping_add(0xFFFFFFFF)); self.m.w32(esi.wrapping_add(0x18), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x18)); fl_b = addo;
                pc = 0x52D4C9;
                continue;
            }
            0x52D4C9 => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x491)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x52D50D; continue; }
                pc = 0x52D4D2;
                continue;
            }
            0x52D4D2 => {
                edx = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = self.m.r32(edx.wrapping_add(0x98AC)); fl_b = ecx;
                if fl_a != fl_b { pc = 0x52D50D; continue; }
                pc = 0x52D4E0;
                continue;
            }
            0x52D4E0 => {
                eax = self.m.r32(ebp.wrapping_add(0x50));
                esi = ebx.wrapping_add(3);
                esi = esi & 0xFFFFFFFC;
                fl_a = esi; fl_b = 0;
                ecx = esi.wrapping_add(4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52D4F1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9330(&mut r) { self.gen_bt.push(0x52D4F1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52D190, 0x52D4F1);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52D50D; continue; }
                pc = 0x52D4F5;
                continue;
            }
            0x52D4F5 => {
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(eax, (edi));
                if fl_a == 0 { pc = 0x52D50D; continue; }
                pc = 0x52D4FB;
                continue;
            }
            0x52D4FB => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x24);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52D50A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x52D50A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52D190, 0x52D50A);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x52D50D;
                continue;
            }
            0x52D50D => {
                edx = self.m.r32(esp.wrapping_add(0x24));
                eax = self.m.r32(esp.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52D51D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52e180(&mut r) { self.gen_bt.push(0x52D51D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52D190, 0x52D51D);
                pc = 0x52D1C5;
                continue;
            }
            0x52D522 => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                fl_a = eax; fl_b = ecx;
                if fl_a == fl_b { pc = 0x52D547; continue; }
                pc = 0x52D529;
                continue;
            }
            0x52D529 => {
                eax = self.m.r32(eax.wrapping_add(4));
                fl_a = eax; fl_b = ecx;
                self.m.w32(esi.wrapping_add(0x14), (eax));
                if fl_a != fl_b { pc = 0x52D53E; continue; }
                pc = 0x52D533;
                continue;
            }
            0x52D533 => {
                self.m.w32(esi.wrapping_add(0x10), (ecx));
                self.m.w32(esi.wrapping_add(0xC), (ecx));
                self.m.w32(esi.wrapping_add(8), (ecx));
                pc = 0x52D543;
                continue;
            }
            0x52D53E => {
                fl_a = eax; fl_b = self.m.r32(esi);
                eax = eax.wrapping_sub(self.m.r32(esi));
                self.m.w32(esi.wrapping_add(0xC), (eax));
                pc = 0x52D543;
                continue;
            }
            0x52D543 => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(esi.wrapping_add(0x18)).wrapping_add(0xFFFFFFFF)); self.m.w32(esi.wrapping_add(0x18), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x18)); fl_b = addo;
                pc = 0x52D547;
                continue;
            }
            0x52D547 => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x491)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x52D58B; continue; }
                pc = 0x52D550;
                continue;
            }
            0x52D550 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x98AC)); fl_b = ecx;
                if fl_a != fl_b { pc = 0x52D58B; continue; }
                pc = 0x52D55E;
                continue;
            }
            0x52D55E => {
                eax = self.m.r32(ebp.wrapping_add(0x50));
                esi = ebx.wrapping_add(3);
                esi = esi & 0xFFFFFFFC;
                fl_a = esi; fl_b = 0;
                ecx = esi.wrapping_add(4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52D56F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9330(&mut r) { self.gen_bt.push(0x52D56F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52D190, 0x52D56F);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52D58B; continue; }
                pc = 0x52D573;
                continue;
            }
            0x52D573 => {
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(eax, (edi));
                if fl_a == 0 { pc = 0x52D58B; continue; }
                pc = 0x52D579;
                continue;
            }
            0x52D579 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x24);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52D588);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x52D588); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52D190, 0x52D588);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x52D58B;
                continue;
            }
            0x52D58B => {
                eax = self.m.r32(esp.wrapping_add(0x24));
                edi = self.m.r32(esp.wrapping_add(0x14));
                edx = esp.wrapping_add(0x28);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52D5A0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52e410(&mut r) { self.gen_bt.push(0x52D5A0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52D190, 0x52D5A0);
                pc = 0x52D1C5;
                continue;
            }
            0x52D5A5 => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                fl_a = eax; fl_b = ecx;
                if fl_a == fl_b { pc = 0x52D5CA; continue; }
                pc = 0x52D5AC;
                continue;
            }
            0x52D5AC => {
                eax = self.m.r32(eax.wrapping_add(4));
                fl_a = eax; fl_b = ecx;
                self.m.w32(esi.wrapping_add(0x14), (eax));
                if fl_a != fl_b { pc = 0x52D5C1; continue; }
                pc = 0x52D5B6;
                continue;
            }
            0x52D5B6 => {
                self.m.w32(esi.wrapping_add(0x10), (ecx));
                self.m.w32(esi.wrapping_add(0xC), (ecx));
                self.m.w32(esi.wrapping_add(8), (ecx));
                pc = 0x52D5C6;
                continue;
            }
            0x52D5C1 => {
                fl_a = eax; fl_b = self.m.r32(esi);
                eax = eax.wrapping_sub(self.m.r32(esi));
                self.m.w32(esi.wrapping_add(0xC), (eax));
                pc = 0x52D5C6;
                continue;
            }
            0x52D5C6 => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(esi.wrapping_add(0x18)).wrapping_add(0xFFFFFFFF)); self.m.w32(esi.wrapping_add(0x18), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x18)); fl_b = addo;
                pc = 0x52D5CA;
                continue;
            }
            0x52D5CA => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x491)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x52D60F; continue; }
                pc = 0x52D5D3;
                continue;
            }
            0x52D5D3 => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = self.m.r32(ecx.wrapping_add(0x98AC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x52D60F; continue; }
                pc = 0x52D5E2;
                continue;
            }
            0x52D5E2 => {
                eax = self.m.r32(ebp.wrapping_add(0x50));
                esi = ebx.wrapping_add(3);
                esi = esi & 0xFFFFFFFC;
                fl_a = esi; fl_b = 0;
                ecx = esi.wrapping_add(4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52D5F3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9330(&mut r) { self.gen_bt.push(0x52D5F3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52D190, 0x52D5F3);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52D60F; continue; }
                pc = 0x52D5F7;
                continue;
            }
            0x52D5F7 => {
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(eax, (edi));
                if fl_a == 0 { pc = 0x52D60F; continue; }
                pc = 0x52D5FD;
                continue;
            }
            0x52D5FD => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x24);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52D60C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x52D60C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52D190, 0x52D60C);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x52D60F;
                continue;
            }
            0x52D60F => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 0xD;
                if fl_a >= fl_b { pc = 0x52D1C5; continue; }
                pc = 0x52D61A;
                continue;
            }
            0x52D61A => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = eax.wrapping_add(eax.wrapping_mul(4));
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 5;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0x67D;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52D644);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978f0(&mut r) { self.gen_bt.push(0x52D644); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52D190, 0x52D644);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x52D647;
                continue;
            }
            0x52D647 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0x298));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52D657);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52acb0(&mut r) { self.gen_bt.push(0x52D657); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52D190, 0x52D657);
                pc = 0x52D1C5;
                continue;
            }
            0x52D65C => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                fl_a = eax; fl_b = ecx;
                if fl_a == fl_b { pc = 0x52D681; continue; }
                pc = 0x52D663;
                continue;
            }
            0x52D663 => {
                eax = self.m.r32(eax.wrapping_add(4));
                fl_a = eax; fl_b = ecx;
                self.m.w32(esi.wrapping_add(0x14), (eax));
                if fl_a != fl_b { pc = 0x52D678; continue; }
                pc = 0x52D66D;
                continue;
            }
            0x52D66D => {
                self.m.w32(esi.wrapping_add(0x10), (ecx));
                self.m.w32(esi.wrapping_add(0xC), (ecx));
                self.m.w32(esi.wrapping_add(8), (ecx));
                pc = 0x52D67D;
                continue;
            }
            0x52D678 => {
                fl_a = eax; fl_b = self.m.r32(esi);
                eax = eax.wrapping_sub(self.m.r32(esi));
                self.m.w32(esi.wrapping_add(0xC), (eax));
                pc = 0x52D67D;
                continue;
            }
            0x52D67D => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(esi.wrapping_add(0x18)).wrapping_add(0xFFFFFFFF)); self.m.w32(esi.wrapping_add(0x18), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x18)); fl_b = addo;
                pc = 0x52D681;
                continue;
            }
            0x52D681 => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x491)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x52D6C6; continue; }
                pc = 0x52D68A;
                continue;
            }
            0x52D68A => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = self.m.r32(ecx.wrapping_add(0x98AC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x52D6C6; continue; }
                pc = 0x52D699;
                continue;
            }
            0x52D699 => {
                eax = self.m.r32(ebp.wrapping_add(0x50));
                esi = ebx.wrapping_add(3);
                esi = esi & 0xFFFFFFFC;
                fl_a = esi; fl_b = 0;
                ecx = esi.wrapping_add(4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52D6AA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9330(&mut r) { self.gen_bt.push(0x52D6AA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52D190, 0x52D6AA);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52D6C6; continue; }
                pc = 0x52D6AE;
                continue;
            }
            0x52D6AE => {
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(eax, (edi));
                if fl_a == 0 { pc = 0x52D6C6; continue; }
                pc = 0x52D6B4;
                continue;
            }
            0x52D6B4 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x24);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52D6C3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x52D6C3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52D190, 0x52D6C3);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x52D6C6;
                continue;
            }
            0x52D6C6 => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 0xD;
                if fl_a >= fl_b { pc = 0x52D1C5; continue; }
                pc = 0x52D6D1;
                continue;
            }
            0x52D6D1 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = eax.wrapping_add(eax.wrapping_mul(4));
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(4);
                edx = self.m.r32(esp.wrapping_add(0x24));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 5;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0x67B;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52D703);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978f0(&mut r) { self.gen_bt.push(0x52D703); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52D190, 0x52D703);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                pc = 0x52D647;
                continue;
            }
            0x52D70B => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                fl_a = eax; fl_b = ecx;
                if fl_a == fl_b { pc = 0x52D730; continue; }
                pc = 0x52D712;
                continue;
            }
            0x52D712 => {
                eax = self.m.r32(eax.wrapping_add(4));
                fl_a = eax; fl_b = ecx;
                self.m.w32(esi.wrapping_add(0x14), (eax));
                if fl_a != fl_b { pc = 0x52D727; continue; }
                pc = 0x52D71C;
                continue;
            }
            0x52D71C => {
                self.m.w32(esi.wrapping_add(0x10), (ecx));
                self.m.w32(esi.wrapping_add(0xC), (ecx));
                self.m.w32(esi.wrapping_add(8), (ecx));
                pc = 0x52D72C;
                continue;
            }
            0x52D727 => {
                fl_a = eax; fl_b = self.m.r32(esi);
                eax = eax.wrapping_sub(self.m.r32(esi));
                self.m.w32(esi.wrapping_add(0xC), (eax));
                pc = 0x52D72C;
                continue;
            }
            0x52D72C => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(esi.wrapping_add(0x18)).wrapping_add(0xFFFFFFFF)); self.m.w32(esi.wrapping_add(0x18), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x18)); fl_b = addo;
                pc = 0x52D730;
                continue;
            }
            0x52D730 => {
                eax = self.m.r32(ebp.wrapping_add(0x28));
                esi = ebx.wrapping_add(3);
                esi = esi & 0xFFFFFFFC;
                fl_a = esi; fl_b = 0;
                ecx = esi.wrapping_add(4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52D741);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9330(&mut r) { self.gen_bt.push(0x52D741); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52D190, 0x52D741);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52D75D; continue; }
                pc = 0x52D745;
                continue;
            }
            0x52D745 => {
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(eax, (edi));
                if fl_a == 0 { pc = 0x52D75D; continue; }
                pc = 0x52D74B;
                continue;
            }
            0x52D74B => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x24);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52D75A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x52D75A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52D190, 0x52D75A);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x52D75D;
                continue;
            }
            0x52D75D => {
                edx = self.m.r32(ebp.wrapping_add(0x28));
                eax = self.m.r32(esp.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52D76C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52b450(&mut r) { self.gen_bt.push(0x52D76C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52D190, 0x52D76C);
                pc = 0x52D1C5;
                continue;
            }
            0x52D771 => {
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                self.m.w32(esp.wrapping_add(0x14), (edx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52D1C5; continue; }
                pc = 0x52D782;
                continue;
            }
            0x52D782 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x418;
                esp = esp.wrapping_add(0x418);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x52d830 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_52d830(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x52D830, 0);
        let mut pc = 0x52D830u32;
        loop {
            match pc {
            0x52D830 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                eax = self.m.r32(edi.wrapping_add(0x488));
                ebx = self.m.r32(eax.wrapping_add(0x1C));
                fl_a = self.m.r32(ebx.wrapping_add(0xC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x52D84A; continue; }
                pc = 0x52D845;
                continue;
            }
            0x52D845 => {
                ebp = self.m.r32(ebx.wrapping_add(8));
                pc = 0x52D84F;
                continue;
            }
            0x52D84A => {
                ebp = 1;
                pc = 0x52D84F;
                continue;
            }
            0x52D84F => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebp & ebp; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x52D87E; continue; }
                pc = 0x52D855;
                continue;
            }
            0x52D855 => {
                let addo = 0x1C4;
                edi = edi.wrapping_add(0x1C4);
                fl_a = edi; fl_b = addo;
                pc = 0x52D860;
                continue;
            }
            0x52D860 => {
                fl_a = self.m.r32(edi); fl_b = 1;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x52D874; continue; }
                pc = 0x52D865;
                continue;
            }
            0x52D865 => {
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(0x10));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52D86F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52D86F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52D830, 0x52D86F);
                fl_a = eax; fl_b = 0x46;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x52D885; continue; }
                pc = 0x52D874;
                continue;
            }
            0x52D874 => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                fl_a = esi; fl_b = ebp;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52D860; continue; }
                pc = 0x52D87E;
                continue;
            }
            0x52D87E => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | ((1) & 0xFF);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52D885 => {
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
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x52d890 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_52d890(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x52D890, 0);
        let mut pc = 0x52D890u32;
        loop {
            match pc {
            0x52D890 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax.wrapping_add(0x488));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ecx.wrapping_add(0x1C));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebx.wrapping_add(0xC)); fl_b = ecx;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0xC), (ecx));
                if fl_a != fl_b { pc = 0x52D8AD; continue; }
                pc = 0x52D8A8;
                continue;
            }
            0x52D8A8 => {
                ebp = self.m.r32(ebx.wrapping_add(8));
                pc = 0x52D8B2;
                continue;
            }
            0x52D8AD => {
                ebp = 1;
                pc = 0x52D8B2;
                continue;
            }
            0x52D8B2 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebp & ebp; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x52D911; continue; }
                pc = 0x52D8B8;
                continue;
            }
            0x52D8B8 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax.wrapping_add(0x190);
                pc = 0x52D8C0;
                continue;
            }
            0x52D8C0 => {
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52D8CA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52D8CA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52D890, 0x52D8CA);
                fl_a = eax; fl_b = 0x28;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x52D8EB; continue; }
                pc = 0x52D8CF;
                continue;
            }
            0x52D8CF => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(esi.wrapping_add(0x34)).wrapping_add(0xFFFFFFFF)); self.m.w32(esi.wrapping_add(0x34), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x34)); fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(0x34)); fl_b = 0;
                self.m.w32(esi, (1));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x52D905; continue; }
                pc = 0x52D8DF;
                continue;
            }
            0x52D8DF => {
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52D8EB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52D8EB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52D890, 0x52D8EB);
                pc = 0x52D8EB;
                continue;
            }
            0x52D8EB => {
                self.m.w32(esi, (0));
                pc = 0x52D8F1;
                continue;
            }
            0x52D8F1 => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                fl_a = edi; fl_b = ebp;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52D8C0; continue; }
                pc = 0x52D8FB;
                continue;
            }
            0x52D8FB => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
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
            0x52D905 => {
                fl_a = eax; fl_b = 0x46;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x52D8F1; continue; }
                pc = 0x52D90A;
                continue;
            }
            0x52D90A => {
                let addo = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_add(1)); self.m.w32(esp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = addo;
                pc = 0x52D8F1;
                continue;
            }
            0x52D911 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ecx;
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

    /// WA 0x52d920 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_52d920(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x52D920, 0);
        let mut pc = 0x52D920u32;
        loop {
            match pc {
            0x52D920 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                eax = self.m.r32(edi.wrapping_add(0x488));
                ebp = self.m.r32(eax.wrapping_add(0x1C));
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x52D93A; continue; }
                pc = 0x52D935;
                continue;
            }
            0x52D935 => {
                ebx = self.m.r32(ebp.wrapping_add(8));
                pc = 0x52D93F;
                continue;
            }
            0x52D93A => {
                ebx = 1;
                pc = 0x52D93F;
                continue;
            }
            0x52D93F => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x52D96E; continue; }
                pc = 0x52D945;
                continue;
            }
            0x52D945 => {
                let addo = 0x15C;
                edi = edi.wrapping_add(0x15C);
                fl_a = edi; fl_b = addo;
                pc = 0x52D950;
                continue;
            }
            0x52D950 => {
                edx = self.m.r32(ebp);
                eax = self.m.r32(edx.wrapping_add(0x24));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52D95B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52D95B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52D920, 0x52D95B);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52D964; continue; }
                pc = 0x52D95F;
                continue;
            }
            0x52D95F => {
                fl_a = self.m.r32(edi); fl_b = 0;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x52D975; continue; }
                pc = 0x52D964;
                continue;
            }
            0x52D964 => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                fl_a = esi; fl_b = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52D950; continue; }
                pc = 0x52D96E;
                continue;
            }
            0x52D96E => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | ((1) & 0xFF);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52D975 => {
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
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x52d980 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_52d980(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x52D980, 0);
        let mut pc = 0x52D980u32;
        loop {
            match pc {
            0x52D980 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ecx.wrapping_add(0x488));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(eax.wrapping_add(0x1C));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebx.wrapping_add(0xC)); fl_b = eax;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0xC), (eax));
                if fl_a != fl_b { pc = 0x52D99D; continue; }
                pc = 0x52D998;
                continue;
            }
            0x52D998 => {
                ebp = self.m.r32(ebx.wrapping_add(8));
                pc = 0x52D9A2;
                continue;
            }
            0x52D99D => {
                ebp = 1;
                pc = 0x52D9A2;
                continue;
            }
            0x52D9A2 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebp & ebp; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x52D9EB; continue; }
                pc = 0x52D9A8;
                continue;
            }
            0x52D9A8 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx.wrapping_add(0x15C);
                pc = 0x52D9B0;
                continue;
            }
            0x52D9B0 => {
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(0x24));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52D9BA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52D9BA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52D980, 0x52D9BA);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52D9DC; continue; }
                pc = 0x52D9BE;
                continue;
            }
            0x52D9BE => {
                eax = self.m.r32(edi);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x52D9D0; continue; }
                pc = 0x52D9C4;
                continue;
            }
            0x52D9C4 => {
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                let addo = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_add(1)); self.m.w32(esp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = addo;
                self.m.w32(edi, (eax));
                pc = 0x52D9DC;
                continue;
            }
            0x52D9D0 => {
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52D9DC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52D9DC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52D980, 0x52D9DC);
                pc = 0x52D9DC;
                continue;
            }
            0x52D9DC => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                fl_a = esi; fl_b = ebp;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52D9B0; continue; }
                pc = 0x52D9E6;
                continue;
            }
            0x52D9E6 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x52D9EB;
                continue;
            }
            0x52D9EB => {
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

    /// WA 0x52d9f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_52d9f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x52D9F0, 0);
        let mut pc = 0x52D9F0u32;
        loop {
            match pc {
            0x52D9F0 => {
                fl_a = self.m.r32(esi.wrapping_add(0xF0)); fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x52DAAD; continue; }
                pc = 0x52DA00;
                continue;
            }
            0x52DA00 => {
                ecx = self.m.r32(esi.wrapping_add(0xC));
                eax = self.m.r32(esi.wrapping_add(0x488));
                ebp = self.m.r32(eax.wrapping_add(0x1C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52DA13);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_532330(&mut r) { self.gen_bt.push(0x52DA13); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52D9F0, 0x52DA13);
                ecx = self.m.r32(esi.wrapping_add(0xC));
                eax = self.m.r32(ecx.wrapping_add(0xC));
                ecx = self.m.r32(ecx);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x52DA33; continue; }
                pc = 0x52DA21;
                continue;
            }
            0x52DA21 => {
                edx = (self.m.r8(ecx) as u32);
                ebx = ebx.rotate_left(3 & 31);
                fl_a = ebx; fl_b = 0;
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = edx;
                ebx = ebx.wrapping_add(edx);
                fl_a = ebx; fl_b = addo;
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x52DA21; continue; }
                pc = 0x52DA33;
                continue;
            }
            0x52DA33 => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x20));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x48));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52DA43);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52DA43); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52D9F0, 0x52DA43);
                edi = eax;
                eax = self.m.r32(esi.wrapping_add(0x3C));
                ecx = 8;
                let addo = ebx;
                edi = edi.wrapping_add(ebx);
                fl_a = edi; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52DA54);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9330(&mut r) { self.gen_bt.push(0x52DA54); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52D9F0, 0x52DA54);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52DA61; continue; }
                pc = 0x52DA58;
                continue;
            }
            0x52DA58 => {
                self.m.w32(eax, (9));
                self.m.w32(eax.wrapping_add(4), (edi));
                pc = 0x52DA61;
                continue;
            }
            0x52DA61 => {
                edx = self.m.r32(ebp);
                eax = self.m.r32(esi.wrapping_add(0x3C));
                edx = self.m.r32(edx.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52DA6F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52DA6F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52D9F0, 0x52DA6F);
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52DA76);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53e380(&mut r) { self.gen_bt.push(0x52DA76); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52D9F0, 0x52DA76);
                self.m.w32(ebp.wrapping_add(0x1C), (0x64));
                eax = self.m.r32(esi.wrapping_add(0x50));
                ecx = 8;
                self.m.w32(esi.wrapping_add(0xF0), (0));
                self.m.w32(esi.wrapping_add(0x268), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52DA9A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9330(&mut r) { self.gen_bt.push(0x52DA9A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52D9F0, 0x52DA9A);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52DAA7; continue; }
                pc = 0x52DA9E;
                continue;
            }
            0x52DA9E => {
                self.m.w32(eax, (9));
                self.m.w32(eax.wrapping_add(4), (edi));
                pc = 0x52DAA7;
                continue;
            }
            0x52DAA7 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52DAAD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52e5a0(&mut r) { self.gen_bt.push(0x52DAAD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52D9F0, 0x52DAAD);
                pc = 0x52DAAD;
                continue;
            }
            0x52DAAD => {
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
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x52db60 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_52db60(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x52DB60, 0);
        let mut pc = 0x52DB60u32;
        loop {
            match pc {
            0x52DB60 => {
                ecx = self.m.r32(eax.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x1C));
                ecx = self.m.r32(edx.wrapping_add(8));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x52DB87; continue; }
                pc = 0x52DB72;
                continue;
            }
            0x52DB72 => {
                let addo = 0x128;
                eax = eax.wrapping_add(0x128);
                fl_a = eax; fl_b = addo;
                pc = 0x52DB77;
                continue;
            }
            0x52DB77 => {
                fl_a = self.m.r32(eax); fl_b = 0;
                if fl_a != fl_b { pc = 0x52DB7F; continue; }
                pc = 0x52DB7C;
                continue;
            }
            0x52DB7C => {
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                pc = 0x52DB7F;
                continue;
            }
            0x52DB7F => {
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x52DB77; continue; }
                pc = 0x52DB87;
                continue;
            }
            0x52DB87 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx & edx; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a == 0) as u32) & 0xFF);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x52db90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_52db90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x52DB90, 0);
        let mut pc = 0x52DB90u32;
        loop {
            match pc {
            0x52DB90 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x20)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x52DBC5; continue; }
                pc = 0x52DB98;
                continue;
            }
            0x52DB98 => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                eax = self.m.r32(eax.wrapping_add(0x77D4));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = 0x96;
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x52DBAA)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x52DBB8; continue; }
                pc = 0x52DBB0;
                continue;
            }
            0x52DBB0 => {
                fl_a = self.m.r32(esi.wrapping_add(0x3F0)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x52DBC5; continue; }
                pc = 0x52DBB8;
                continue;
            }
            0x52DBB8 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52DBBF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5332b0(&mut r) { self.gen_bt.push(0x52DBBF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52DB90, 0x52DBBF);
                self.m.w32(esi.wrapping_add(0x3F0), (ebx));
                pc = 0x52DBC5;
                continue;
            }
            0x52DBC5 => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x1C)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x52DC60; continue; }
                pc = 0x52DBD4;
                continue;
            }
            0x52DBD4 => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x52DC60; continue; }
                pc = 0x52DBE0;
                continue;
            }
            0x52DBE0 => {
                eax = self.m.r32(eax);
                edx = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 0x5F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52DBED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52DBED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52DB90, 0x52DBED);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52DC60; continue; }
                pc = 0x52DBF1;
                continue;
            }
            0x52DBF1 => {
                ecx = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(ecx);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52DC00);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52DC00); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52DB90, 0x52DC00);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x52DBF1; continue; }
                pc = 0x52DC04;
                continue;
            }
            0x52DC04 => {
                fl_a = self.m.r32(esi.wrapping_add(0x3F4)); fl_b = ebx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi.wrapping_add(0x3F4);
                self.m.w32(esi.wrapping_add(0x410), (ebx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52DC29; continue; }
                pc = 0x52DC19;
                continue;
            }
            0x52DC19 => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                let addo = 0x7718;
                eax = eax.wrapping_add(0x7718);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52DC29);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_526000(&mut r) { self.gen_bt.push(0x52DC29); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52DB90, 0x52DC29);
                pc = 0x52DC29;
                continue;
            }
            0x52DC29 => {
                fl_a = self.m.r32(esi.wrapping_add(0x3F8)); fl_b = ebx;
                self.m.w32(edi, (0xFFFFFFFF));
                edi = esi.wrapping_add(0x3F8);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52DC4D; continue; }
                pc = 0x52DC3D;
                continue;
            }
            0x52DC3D => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                let addo = 0x7650;
                eax = eax.wrapping_add(0x7650);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52DC4D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_526000(&mut r) { self.gen_bt.push(0x52DC4D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52DB90, 0x52DC4D);
                pc = 0x52DC4D;
                continue;
            }
            0x52DC4D => {
                self.m.w32(edi, (0xFFFFFFFF));
                self.m.w32(esi.wrapping_add(0x40C), (ebx));
                self.m.w32(esi.wrapping_add(0x450), (ebx));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x52DC60;
                continue;
            }
            0x52DC60 => {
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

    /// WA 0x52dc70 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_52dc70(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x52DC70, 0);
        let mut pc = 0x52DC70u32;
        loop {
            match pc {
            0x52DC70 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52DC78);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52d830(&mut r) { self.gen_bt.push(0x52DC78); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52DC70, 0x52DC78);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x52DC80; continue; }
                pc = 0x52DC7C;
                continue;
            }
            0x52DC7C => {
                eax = (eax & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52DC80 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52DC87);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52d920(&mut r) { self.gen_bt.push(0x52DC87); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52DC70, 0x52DC87);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x52DC7C; continue; }
                pc = 0x52DC8B;
                continue;
            }
            0x52DC8B => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52DC92);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52db60(&mut r) { self.gen_bt.push(0x52DC92); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52DC70, 0x52DC92);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52DC7C; continue; }
                pc = 0x52DC96;
                continue;
            }
            0x52DC96 => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x7264)); fl_b = 0;
                if fl_a != fl_b { pc = 0x52DCA9; continue; }
                pc = 0x52DCA5;
                continue;
            }
            0x52DCA5 => {
                eax = (eax & !0xFF) | ((1) & 0xFF);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52DCA9 => {
                eax = self.m.r32(eax.wrapping_add(0x726C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52DCB7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52e880(&mut r) { self.gen_bt.push(0x52DCB7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52DC70, 0x52DCB7);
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

    /// WA 0x52dcc0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_52dcc0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x52DCC0, 0);
        let mut pc = 0x52DCC0u32;
        loop {
            match pc {
            0x52D0A0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi.wrapping_add(0x3C));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax.wrapping_add(0x18), (ebx));
                self.m.w32(eax.wrapping_add(0x14), (ebx));
                self.m.w32(eax.wrapping_add(0x10), (ebx));
                self.m.w32(eax.wrapping_add(0xC), (ebx));
                self.m.w32(eax.wrapping_add(8), (ebx));
                eax = self.m.r32(esi.wrapping_add(0x488));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(eax.wrapping_add(0x7268));
                eax = self.m.r32(esi.wrapping_add(0x3C));
                ecx = ebx.wrapping_add(8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52D0D2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9330(&mut r) { self.gen_bt.push(0x52D0D2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52DCC0, 0x52D0D2);
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x52D0DF; continue; }
                pc = 0x52D0D6;
                continue;
            }
            0x52D0D6 => {
                self.m.w32(eax, (0x2B));
                self.m.w32(eax.wrapping_add(4), (edi));
                pc = 0x52D0DF;
                continue;
            }
            0x52D0DF => {
                eax = self.m.r32(esi.wrapping_add(0x3C));
                ecx = 4;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52D0EC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9330(&mut r) { self.gen_bt.push(0x52D0EC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52DCC0, 0x52D0EC);
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x52D0F6; continue; }
                pc = 0x52D0F0;
                continue;
            }
            0x52D0F0 => {
                self.m.w32(eax, (2));
                pc = 0x52D0F6;
                continue;
            }
            0x52D0F6 => {
                ecx = self.m.r32(esi.wrapping_add(0x3C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52D0FF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5307a0(&mut r) { self.gen_bt.push(0x52D0FF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52DCC0, 0x52D0FF);
                edx = self.m.r32(esi.wrapping_add(0x488));
                ebp = edi;
                ebp = ebp.wrapping_mul(0x51C);
                fl_a = self.m.r32(edx.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(0x4620)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x52D189; continue; }
                pc = 0x52D116;
                continue;
            }
            0x52D116 => {
                eax = self.m.r32(esi.wrapping_add(0x3C));
                edx = self.m.r32(eax.wrapping_add(8));
                ecx = self.m.r32(eax.wrapping_add(0xC));
                fl_a = edx; fl_b = ecx;
                edi = edx.wrapping_add(0xC);
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x52D12C; continue; }
                pc = 0x52D126;
                continue;
            }
            0x52D126 => {
                fl_a = edi; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x52D171; continue; }
                pc = 0x52D12A;
                continue;
            }
            0x52D12A => {
                pc = 0x52D138;
                continue;
            }
            0x52D12C => {
                fl_a = edi; fl_b = self.m.r32(eax.wrapping_add(4));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52D138; continue; }
                pc = 0x52D131;
                continue;
            }
            0x52D131 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = 0xC;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x52D171; continue; }
                pc = 0x52D138;
                continue;
            }
            0x52D138 => {
                ecx = self.m.r32(eax);
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                self.m.w32(ecx, (4));
                self.m.w32(ecx.wrapping_add(4), (ebx));
                edi = self.m.r32(eax.wrapping_add(0x10));
                fl_a = edi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x52D14F; continue; }
                pc = 0x52D14C;
                continue;
            }
            0x52D14C => {
                self.m.w32(edi.wrapping_add(4), (ecx));
                pc = 0x52D14F;
                continue;
            }
            0x52D14F => {
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = ebx;
                self.m.w32(eax.wrapping_add(0x10), (ecx));
                if fl_a != fl_b { pc = 0x52D15A; continue; }
                pc = 0x52D157;
                continue;
            }
            0x52D157 => {
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                pc = 0x52D15A;
                continue;
            }
            0x52D15A => {
                let addo = 1;
                { let v = (self.m.r32(eax.wrapping_add(0x18)).wrapping_add(1)); self.m.w32(eax.wrapping_add(0x18), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x18)); fl_b = addo;
                let addo = 0xC;
                edx = edx.wrapping_add(0xC);
                fl_a = edx; fl_b = addo;
                self.m.w32(eax.wrapping_add(8), (edx));
                eax = ecx.wrapping_add(8);
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x52D171; continue; }
                pc = 0x52D16B;
                continue;
            }
            0x52D16B => {
                self.m.w32(eax, (2));
                pc = 0x52D171;
                continue;
            }
            0x52D171 => {
                eax = self.m.r32(esi.wrapping_add(0x3C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52D17A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5307a0(&mut r) { self.gen_bt.push(0x52D17A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52DCC0, 0x52D17A);
                ecx = self.m.r32(esi.wrapping_add(0x488));
                fl_a = self.m.r32(ecx.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(0x4620)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x52D116; continue; }
                pc = 0x52D189;
                continue;
            }
            0x52D189 => {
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
            0x52DAC0 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                ecx = self.m.r32(eax.wrapping_add(0x488));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ecx.wrapping_add(0x1C));
                edx = self.m.r32(ebx.wrapping_add(0xC));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(ebx.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebp & ebp; fl_b = 0;
                self.m.w32(esp.wrapping_add(0xC), (ecx));
                self.m.w32(esp.wrapping_add(0x10), (edx));
                if (fl_a as i32) <= 0 { pc = 0x52DB4C; continue; }
                pc = 0x52DAE5;
                continue;
            }
            0x52DAE5 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax.wrapping_add(0x15C);
                pc = 0x52DAF0;
                continue;
            }
            0x52DAF0 => {
                fl_a = self.m.r32(edi.wrapping_sub(0x34)); fl_b = 0;
                if fl_a != fl_b { pc = 0x52DB36; continue; }
                pc = 0x52DAF6;
                continue;
            }
            0x52DAF6 => {
                eax = self.m.r32(ebx);
                edx = self.m.r32(eax.wrapping_add(0x18));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52DB00);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52DB00); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52DCC0, 0x52DB00);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x52DB0D; continue; }
                pc = 0x52DB04;
                continue;
            }
            0x52DB04 => {
                self.m.w32(edi.wrapping_sub(0x34), (0xFFFFFFFF));
                pc = 0x52DB36;
                continue;
            }
            0x52DB0D => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 0;
                if fl_a == fl_b { pc = 0x52DB18; continue; }
                pc = 0x52DB14;
                continue;
            }
            0x52DB14 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x52DB36; continue; }
                pc = 0x52DB18;
                continue;
            }
            0x52DB18 => {
                eax = self.m.r32(edi);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x52DB2A; continue; }
                pc = 0x52DB1E;
                continue;
            }
            0x52DB1E => {
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                let addo = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_add(1)); self.m.w32(esp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = addo;
                self.m.w32(edi, (eax));
                pc = 0x52DB36;
                continue;
            }
            0x52DB2A => {
                eax = self.m.r32(ebx);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52DB36);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52DB36); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52DCC0, 0x52DB36);
                pc = 0x52DB36;
                continue;
            }
            0x52DB36 => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                fl_a = esi; fl_b = ebp;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52DAF0; continue; }
                pc = 0x52DB40;
                continue;
            }
            0x52DB40 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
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
            0x52DB4C => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ecx;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52DCC0 => {
                eax = self.m.r32(edi.wrapping_add(0x488));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(eax.wrapping_add(0x1C));
                ebx = self.m.r32(ebp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52DCD6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52d9f0(&mut r) { self.gen_bt.push(0x52DCD6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52DCC0, 0x52DCD6);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52DCDC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52d190(&mut r) { self.gen_bt.push(0x52DCDC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52DCC0, 0x52DCDC);
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebx; fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x52DD20; continue; }
                pc = 0x52DCE2;
                continue;
            }
            0x52DCE2 => {
                eax = edi.wrapping_add(0x1C4);
                pc = 0x52DCE8;
                continue;
            }
            0x52DCE8 => {
                fl_a = self.m.r32(eax.wrapping_sub(0x34)); fl_b = esi;
                if fl_a != fl_b { pc = 0x52DD18; continue; }
                pc = 0x52DCED;
                continue;
            }
            0x52DCED => {
                ecx = self.m.r32(edi.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                ecx = (self.m.r16(edx.wrapping_add(0xD78A)) as u32);
                ecx = ecx.wrapping_mul(0x32);
                self.m.w32(eax, (ecx));
                edx = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(edx.wrapping_add(0x24));
                edx = (self.m.r16(ecx.wrapping_add(0xD78A)) as u32);
                edx = edx.wrapping_mul(0x32);
                self.m.w32(eax.wrapping_add(0x34), (edx));
                pc = 0x52DD18;
                continue;
            }
            0x52DD18 => {
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                fl_a = ebx; fl_b = 1;
                ebx = ebx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x52DCE8; continue; }
                pc = 0x52DD20;
                continue;
            }
            0x52DD20 => {
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52DD27);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52d890(&mut r) { self.gen_bt.push(0x52DD27); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52DCC0, 0x52DD27);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x52DF2F; continue; }
                pc = 0x52DD2F;
                continue;
            }
            0x52DD2F => {
                fl_a = self.m.r32(edi.wrapping_add(0x410)); fl_b = esi;
                if fl_a == fl_b { pc = 0x52DDA2; continue; }
                pc = 0x52DD37;
                continue;
            }
            0x52DD37 => {
                fl_a = self.m.r32(edi.wrapping_add(0x484)); fl_b = 2;
                if fl_a == fl_b { pc = 0x52DDA2; continue; }
                pc = 0x52DD40;
                continue;
            }
            0x52DD40 => {
                eax = self.m.r32(edi.wrapping_add(0x28));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52DD4A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52c140(&mut r) { self.gen_bt.push(0x52DD4A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52DCC0, 0x52DD4A);
                eax = self.m.r32(edi.wrapping_add(0x28));
                fl_a = self.m.r32(eax.wrapping_add(0x18)); fl_b = esi;
                if fl_a == fl_b { pc = 0x52DDA2; continue; }
                pc = 0x52DD52;
                continue;
            }
            0x52DD52 => {
                esi = self.m.r32(edi.wrapping_add(0x3C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52DD5A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f93a0(&mut r) { self.gen_bt.push(0x52DD5A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52DCC0, 0x52DD5A);
                edx = self.m.r32(ebp);
                eax = self.m.r32(edi.wrapping_add(0x3C));
                edx = self.m.r32(edx.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52DD68);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52DD68); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52DCC0, 0x52DD68);
                eax = self.m.r32(edi.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x7260)); fl_b = 0;
                if fl_a != fl_b { pc = 0x52DD85; continue; }
                pc = 0x52DD77;
                continue;
            }
            0x52DD77 => {
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52DD7E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53e380(&mut r) { self.gen_bt.push(0x52DD7E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52DCC0, 0x52DD7E);
                self.m.w32(ebp.wrapping_add(0x1C), (0x64));
                pc = 0x52DD85;
                continue;
            }
            0x52DD85 => {
                ecx = self.m.r32(edi.wrapping_add(0x28));
                edx = self.m.r32(edi.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = (((self.m.r8(eax.wrapping_add(0xD9DC)) as u32) as u8 as i8 as i32) as u32);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52DDA0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52b450(&mut r) { self.gen_bt.push(0x52DDA0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52DCC0, 0x52DDA0);
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x52DDA2;
                continue;
            }
            0x52DDA2 => {
                edx = self.m.r32(edi.wrapping_add(0x488));
                ecx = edi;
                self.m.w32(edx.wrapping_add(0x7EA4), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52DDB5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52d980(&mut r) { self.gen_bt.push(0x52DDB5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52DCC0, 0x52DDB5);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x52DF2F; continue; }
                pc = 0x52DDBD;
                continue;
            }
            0x52DDBD => {
                ebx = self.m.r32(edi.wrapping_add(0x488));
                eax = self.m.r32(ebx.wrapping_add(0x1C));
                ecx = self.m.r32(eax.wrapping_add(8));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x52DDF2; continue; }
                pc = 0x52DDCF;
                continue;
            }
            0x52DDCF => {
                eax = edi.wrapping_add(0x128);
                pc = 0x52DDD5;
                continue;
            }
            0x52DDD5 => {
                fl_a = self.m.r32(eax); fl_b = esi;
                if fl_a != fl_b { pc = 0x52DDDC; continue; }
                pc = 0x52DDD9;
                continue;
            }
            0x52DDD9 => {
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                pc = 0x52DDDC;
                continue;
            }
            0x52DDDC => {
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x52DDD5; continue; }
                pc = 0x52DDE4;
                continue;
            }
            0x52DDE4 => {
                fl_a = edx; fl_b = esi;
                if fl_a == fl_b { pc = 0x52DDF2; continue; }
                pc = 0x52DDE8;
                continue;
            }
            0x52DDE8 => {
                eax = edi;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x52DAC0;
                continue;
            }
            0x52DDF2 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x7264)); fl_b = esi;
                if fl_a != fl_b { pc = 0x52DE31; continue; }
                pc = 0x52DDFA;
                continue;
            }
            0x52DDFA => {
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52DE01);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5305e0(&mut r) { self.gen_bt.push(0x52DE01); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52DCC0, 0x52DE01);
                ecx = self.m.r32(edi.wrapping_add(0x488));
                fl_a = self.m.r32(ecx.wrapping_add(0x7260)); fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x52DEE3; continue; }
                pc = 0x52DE13;
                continue;
            }
            0x52DE13 => {
                eax = self.m.r32(edi.wrapping_add(0x40));
                esi = self.m.r32(edi.wrapping_add(0x3C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52DE1E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f93a0(&mut r) { self.gen_bt.push(0x52DE1E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52DCC0, 0x52DE1E);
                edx = self.m.r32(ebp);
                eax = self.m.r32(edi.wrapping_add(0x3C));
                edx = self.m.r32(edx.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52DE2C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52DE2C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52DCC0, 0x52DE2C);
                pc = 0x52DEE1;
                continue;
            }
            0x52DE31 => {
                fl_a = self.m.r32(edi.wrapping_add(0x270)); fl_b = esi;
                if fl_a == fl_b { pc = 0x52DE43; continue; }
                pc = 0x52DE39;
                continue;
            }
            0x52DE39 => {
                self.m.w32(edi.wrapping_add(0x270), (0xFFFFFFFF));
                pc = 0x52DE43;
                continue;
            }
            0x52DE43 => {
                eax = self.m.r32(edi.wrapping_add(0x40));
                self.m.w32(edi.wrapping_add(0xE0), (esi));
                esi = self.m.r32(ebx.wrapping_add(0x726C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52DE5A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52e9b0(&mut r) { self.gen_bt.push(0x52DE5A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52DCC0, 0x52DE5A);
                ecx = self.m.r32(edi.wrapping_add(0x40));
                fl_a = self.m.r32(ecx.wrapping_add(0x18)); fl_b = 0;
                if fl_a != fl_b { pc = 0x52DED6; continue; }
                pc = 0x52DE63;
                continue;
            }
            0x52DE63 => {
                ebx = 1;
                let addo = ebx;
                { let v = (self.m.r32(edi.wrapping_add(0x278)).wrapping_add(ebx)); self.m.w32(edi.wrapping_add(0x278), v); }
                fl_a = self.m.r32(edi.wrapping_add(0x278)); fl_b = addo;
                edx = self.m.r32(ebp);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52DE79);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52DE79); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52DCC0, 0x52DE79);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x52DE87; continue; }
                pc = 0x52DE7D;
                continue;
            }
            0x52DE7D => {
                eax = edi;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x52D0A0;
                continue;
            }
            0x52DE87 => {
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(edi.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x190), (ebx));
                if fl_a == 0 { pc = 0x52DEA8; continue; }
                pc = 0x52DE92;
                continue;
            }
            0x52DE92 => {
                ecx = self.m.r32(edi.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(0xD9DC)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x52DF2F; continue; }
                pc = 0x52DEA8;
                continue;
            }
            0x52DEA8 => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(edi.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x1F8)).wrapping_add(0xFFFFFFFF)); self.m.w32(edi.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x1F8), v); }
                fl_a = self.m.r32(edi.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x1F8)); fl_b = addo;
                fl_a = self.m.r32(edi.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x1F8)); fl_b = 0;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x52DF2F; continue; }
                pc = 0x52DEBA;
                continue;
            }
            0x52DEBA => {
                self.m.w32(edi.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x190), (0));
                eax = self.m.r32(ebp);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52DED2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52DED2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52DCC0, 0x52DED2);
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
            0x52DED6 => {
                self.m.w32(edi.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x190), (0));
                pc = 0x52DEE1;
                continue;
            }
            0x52DEE1 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x52DEE3;
                continue;
            }
            0x52DEE3 => {
                eax = self.m.r32(edi.wrapping_add(0x44));
                fl_a = eax; fl_b = esi;
                if fl_a == fl_b { pc = 0x52DF1A; continue; }
                pc = 0x52DEEA;
                continue;
            }
            0x52DEEA => {
                fl_a = self.m.r32(eax.wrapping_add(0x18)); fl_b = esi;
                if fl_a == fl_b { pc = 0x52DF1A; continue; }
                pc = 0x52DEEF;
                continue;
            }
            0x52DEEF => {
                edx = self.m.r32(ebp);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(8));
                ecx = ebp;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52DEFA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52DEFA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52DCC0, 0x52DEFA);
                eax = self.m.r32(edi.wrapping_add(0x44));
                self.m.w32(eax.wrapping_add(0x18), (esi));
                self.m.w32(eax.wrapping_add(0x14), (esi));
                self.m.w32(eax.wrapping_add(0x10), (esi));
                self.m.w32(eax.wrapping_add(0xC), (esi));
                self.m.w32(eax.wrapping_add(8), (esi));
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52DF13);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53e380(&mut r) { self.gen_bt.push(0x52DF13); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52DCC0, 0x52DF13);
                self.m.w32(ebp.wrapping_add(0x1C), (0x64));
                pc = 0x52DF1A;
                continue;
            }
            0x52DF1A => {
                ecx = self.m.r32(edi.wrapping_add(0x40));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52DF25);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5307a0(&mut r) { self.gen_bt.push(0x52DF25); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52DCC0, 0x52DF25);
                self.m.w32(edi.wrapping_add(0x278), (0));
                pc = 0x52DF2F;
                continue;
            }
            0x52DF2F => {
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

    /// WA 0x52df40 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_52df40(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x52DF40, 0);
        let mut pc = 0x52DF40u32;
        loop {
            match pc {
            0x52DF40 => {
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0xB;
                if fl_a > fl_b { pc = 0x52DFC1; continue; }
                pc = 0x52DF48;
                continue;
            }
            0x52DF48 => {
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x52DFC8));
                continue;
            }
            0x52DF4F => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(esp.wrapping_add(4)) as u32)) & 0xFF); fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                let addo = 0x684;
                eax = eax.wrapping_add(0x684);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(4), (eax));
                pc = 0x593180;
                continue;
            }
            0x52DF66 => {
                self.m.w32(esp.wrapping_add(4), (0x686));
                pc = 0x593180;
                continue;
            }
            0x52DF73 => {
                self.m.w32(esp.wrapping_add(4), (0x687));
                pc = 0x593180;
                continue;
            }
            0x52DF80 => {
                self.m.w32(esp.wrapping_add(4), (0x688));
                pc = 0x593180;
                continue;
            }
            0x52DF8D => {
                self.m.w32(esp.wrapping_add(4), (0x689));
                pc = 0x593180;
                continue;
            }
            0x52DF9A => {
                self.m.w32(esp.wrapping_add(4), (0x68A));
                pc = 0x593180;
                continue;
            }
            0x52DFA7 => {
                self.m.w32(esp.wrapping_add(4), (0x68B));
                pc = 0x593180;
                continue;
            }
            0x52DFB4 => {
                self.m.w32(esp.wrapping_add(4), (0x68C));
                pc = 0x593180;
                continue;
            }
            0x52DFC1 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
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

    /// WA 0x52e000 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_52e000(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x52E000, 0);
        let mut pc = 0x52E000u32;
        loop {
            match pc {
            0x52E000 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                ecx = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(ecx.wrapping_add(0x24));
                edx = (edx & !0xFF) | (((self.m.r8(ecx) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x52E154; continue; }
                pc = 0x52E01D;
                continue;
            }
            0x52E01D => {
                edx = (edx & 0xFF);
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x52E154; continue; }
                pc = 0x52E028;
                continue;
            }
            0x52E028 => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x52E053; continue; }
                pc = 0x52E02C;
                continue;
            }
            0x52E02C => {
                edx = (((self.m.r8(ecx.wrapping_add(0xD9DD)) as u32) as u8 as i8 as i32) as u32);
                fl_a = eax; fl_b = edx;
                if fl_a == fl_b { pc = 0x52E154; continue; }
                pc = 0x52E03B;
                continue;
            }
            0x52E03B => {
                edx = (edx & !0xFF) | (((self.m.r8(edi.wrapping_add(0x490)) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                esi = self.m.r32(ecx.wrapping_add(0xD778));
                if fl_a == 0 { pc = 0x52E081; continue; }
                pc = 0x52E04B;
                continue;
            }
            0x52E04B => {
                ebx = self.m.r32(edi.wrapping_add(0x4A0));
                pc = 0x52E086;
                continue;
            }
            0x52E053 => {
                fl_a = self.m.r32(edi.wrapping_add(0x49C)); fl_b = 7;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x52E154; continue; }
                pc = 0x52E060;
                continue;
            }
            0x52E060 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x67C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52E06C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x52E06C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E000, 0x52E06C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi.wrapping_add(0x298));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52E07A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52acb0(&mut r) { self.gen_bt.push(0x52E07A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E000, 0x52E07A);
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
            0x52E081 => {
                ebx = 0x14;
                pc = 0x52E086;
                continue;
            }
            0x52E086 => {
                fl_a = esi; fl_b = 0x11;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x52E0AC; continue; }
                pc = 0x52E08B;
                continue;
            }
            0x52E08B => {
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x52E0C1; continue; }
                pc = 0x52E08F;
                continue;
            }
            0x52E08F => {
                fl_a = ebx; fl_b = 7;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52E0C1; continue; }
                pc = 0x52E094;
                continue;
            }
            0x52E094 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebx; fl_b = 0xA;
                ecx = (ecx & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                let addo = 0xB;
                ecx = ecx.wrapping_add(0xB);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52E0A5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52e180(&mut r) { self.gen_bt.push(0x52E0A5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E000, 0x52E0A5);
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
            0x52E0AC => {
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a != 0 { pc = 0x52E0D3; continue; }
                pc = 0x52E0B0;
                continue;
            }
            0x52E0B0 => {
                edx = eax.wrapping_add(eax.wrapping_mul(4));
                fl_c = ((edx as u64) >> (32 - 4)) as u32 & 1;
                edx = edx.wrapping_shl(4 & 31);
                fl_a = edx; fl_b = 0;
                fl_a = self.m.r32(edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x48)); fl_b = 0x11;
                if fl_a != fl_b { pc = 0x52E154; continue; }
                pc = 0x52E0C1;
                continue;
            }
            0x52E0C1 => {
                ecx = 6;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52E0CC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52e180(&mut r) { self.gen_bt.push(0x52E0CC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E000, 0x52E0CC);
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
            0x52E0D3 => {
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x52E0F0; continue; }
                pc = 0x52E0D7;
                continue;
            }
            0x52E0D7 => {
                ecx = ebp;
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x52E154; continue; }
                pc = 0x52E0DE;
                continue;
            }
            0x52E0DE => {
                ecx = 6;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52E0E9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52e180(&mut r) { self.gen_bt.push(0x52E0E9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E000, 0x52E0E9);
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
            0x52E0F0 => {
                ecx = ebp.wrapping_add(1);
                fl_a = ecx; fl_b = 6;
                if fl_a > fl_b { pc = 0x52E154; continue; }
                pc = 0x52E0F8;
                continue;
            }
            0x52E0F8 => {
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x52E15C));
                continue;
            }
            0x52E0FF => {
                fl_a = ebx; fl_b = 7;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52E154; continue; }
                pc = 0x52E104;
                continue;
            }
            0x52E104 => {
                ecx = 1;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52E10F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52e180(&mut r) { self.gen_bt.push(0x52E10F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E000, 0x52E10F);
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
            0x52E116 => {
                fl_a = ebx; fl_b = 7;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52E154; continue; }
                pc = 0x52E11B;
                continue;
            }
            0x52E11B => {
                ecx = 7;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52E126);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52e180(&mut r) { self.gen_bt.push(0x52E126); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E000, 0x52E126);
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
            0x52E12D => {
                fl_a = ebx; fl_b = 7;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52E154; continue; }
                pc = 0x52E132;
                continue;
            }
            0x52E132 => {
                ecx = 8;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52E13D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52e180(&mut r) { self.gen_bt.push(0x52E13D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E000, 0x52E13D);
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
            0x52E144 => {
                fl_a = ebx; fl_b = 0xA;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52E154; continue; }
                pc = 0x52E149;
                continue;
            }
            0x52E149 => {
                ecx = 9;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52E154);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52e180(&mut r) { self.gen_bt.push(0x52E154); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E000, 0x52E154);
                pc = 0x52E154;
                continue;
            }
            0x52E154 => {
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

    /// WA 0x52e180 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_52e180(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x52E180, 0);
        let mut pc = 0x52E180u32;
        loop {
            match pc {
            0x52E180 => {
                fl_a = esp; fl_b = 0x2C;
                esp = esp.wrapping_sub(0x2C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                fl_a = esi; fl_b = 0xD;
                if fl_a >= fl_b { pc = 0x52E3DD; continue; }
                pc = 0x52E191;
                continue;
            }
            0x52E191 => {
                ebx = self.m.r32(esp.wrapping_add(0x3C));
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x52E3DD; continue; }
                pc = 0x52E19D;
                continue;
            }
            0x52E19D => {
                eax = self.m.r32(edi.wrapping_add(0x488));
                edx = self.m.r32(eax.wrapping_add(0x24));
                ecx = esi.wrapping_add(esi.wrapping_mul(4));
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                fl_a = ebx; fl_b = 9;
                ebp = edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4);
                self.m.w32(esp.wrapping_add(0x10), (ebp));
                if fl_a != fl_b { pc = 0x52E1D4; continue; }
                pc = 0x52E1B9;
                continue;
            }
            0x52E1B9 => {
                eax = 5;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0x67D;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52E1CC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978f0(&mut r) { self.gen_bt.push(0x52E1CC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E180, 0x52E1CC);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x52E3CD;
                continue;
            }
            0x52E1D4 => {
                fl_a = self.m.r32(eax.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x7D88)); fl_b = 0;
                if fl_a == fl_b { pc = 0x52E1E8; continue; }
                pc = 0x52E1DE;
                continue;
            }
            0x52E1DE => {
                fl_a = ebx; fl_b = 1;
                if fl_a == fl_b { pc = 0x52E1EF; continue; }
                pc = 0x52E1E3;
                continue;
            }
            0x52E1E3 => {
                fl_a = ebx; fl_b = 2;
                if fl_a == fl_b { pc = 0x52E1EF; continue; }
                pc = 0x52E1E8;
                continue;
            }
            0x52E1E8 => {
                self.m.w32(eax.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x7D88), (ebx));
                pc = 0x52E1EF;
                continue;
            }
            0x52E1EF => {
                fl_a = self.m.r32(edi.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x22C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x52E201; continue; }
                pc = 0x52E1F9;
                continue;
            }
            0x52E1F9 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52E201);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_532ca0(&mut r) { self.gen_bt.push(0x52E201); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E180, 0x52E201);
                pc = 0x52E201;
                continue;
            }
            0x52E201 => {
                eax = ebx.wrapping_sub(1);
                fl_a = eax; fl_b = 0xB;
                if fl_a > fl_b { pc = 0x52E2C7; continue; }
                pc = 0x52E20D;
                continue;
            }
            0x52E20D => {
                ecx = (self.m.r8(eax.wrapping_add(0x52E3F8)) as u32);
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x52E3E8));
                continue;
            }
            0x52E21B => {
                fl_a = (((self.m.r8(edi.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x52E243; continue; }
                pc = 0x52E224;
                continue;
            }
            0x52E224 => {
                fl_a = self.m.r32(edi.wrapping_add(0x4A0)); fl_b = 0x12;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52E243; continue; }
                pc = 0x52E22D;
                continue;
            }
            0x52E22D => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x52E243; continue; }
                pc = 0x52E231;
                continue;
            }
            0x52E231 => {
                eax = self.m.r32(edi.wrapping_add(0x488));
                edx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(0xD9DD)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x52E2B5; continue; }
                pc = 0x52E243;
                continue;
            }
            0x52E243 => {
                fl_a = esi & esi; fl_b = 0;
                eax = self.m.r32(edi.wrapping_add(0x488));
                self.m.w8(eax.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x7DBC), (0) as u8);
                if fl_a != 0 { pc = 0x52E2AF; continue; }
                pc = 0x52E255;
                continue;
            }
            0x52E255 => {
                ecx = self.m.r32(edi.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = 1;
                fl_a = (((self.m.r8(edx) as u32)) & 0xFF); fl_b = (((eax & 0xFF)) & 0xFF);
                if fl_a <= fl_b { pc = 0x52E291; continue; }
                pc = 0x52E267;
                continue;
            }
            0x52E267 => {
                pc = 0x52E270;
                continue;
            }
            0x52E270 => {
                ecx = self.m.r32(edi.wrapping_add(0x488));
                self.m.w8(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x7DBC), (0) as u8);
                edx = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(edx.wrapping_add(0x24));
                edx = (self.m.r8(ecx) as u32);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52E270; continue; }
                pc = 0x52E291;
                continue;
            }
            0x52E291 => {
                eax = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                ecx = (ecx & !0xFF) | (((self.m.r8(ecx.wrapping_add(0xD9DD)) as u32)) & 0xFF);
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if (fl_a as u8 as i8) < 0 { pc = 0x52E2AF; continue; }
                pc = 0x52E2A4;
                continue;
            }
            0x52E2A4 => {
                edx = (((ecx & 0xFF) as u8 as i8 as i32) as u32);
                self.m.w8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x7DBC), (1) as u8);
                pc = 0x52E2AF;
                continue;
            }
            0x52E2AF => {
                eax = self.m.r32(edi.wrapping_add(0x488));
                pc = 0x52E2B5;
                continue;
            }
            0x52E2B5 => {
                self.m.w8(eax.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x7DC9), (0) as u8);
                self.m.w32(edi.wrapping_add(0x3F0), (1));
                pc = 0x52E2C7;
                continue;
            }
            0x52E2C7 => {
                fl_a = ebx; fl_b = 6;
                if fl_a != fl_b { pc = 0x52E2FB; continue; }
                pc = 0x52E2CC;
                continue;
            }
            0x52E2CC => {
                ecx = self.m.r32(edi.wrapping_add(0x488));
                fl_a = (((self.m.r8(ecx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x7DE3)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x52E3DD; continue; }
                pc = 0x52E2E0;
                continue;
            }
            0x52E2E0 => {
                eax = 5;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0x67E;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52E2F3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978f0(&mut r) { self.gen_bt.push(0x52E2F3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E180, 0x52E2F3);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x52E3C9;
                continue;
            }
            0x52E2FB => {
                eax = self.m.r32(edi.wrapping_add(0x488));
                edx = (self.m.r8(eax.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x7DF0)) as u32);
                ebx = self.m.r32(eax.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x7D88));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52E318);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52df40(&mut r) { self.gen_bt.push(0x52E318); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E180, 0x52E318);
                fl_a = ebx; fl_b = 3;
                ecx = self.m.r32(esp.wrapping_add(0x3C));
                ebp = eax;
                if fl_a == fl_b { pc = 0x52E364; continue; }
                pc = 0x52E323;
                continue;
            }
            0x52E323 => {
                fl_a = ecx; fl_b = 2;
                if fl_a != fl_b { pc = 0x52E364; continue; }
                pc = 0x52E328;
                continue;
            }
            0x52E328 => {
                edx = self.m.r32(esp.wrapping_add(0x10));
                eax = ecx.wrapping_add(9);
                ecx = esp.wrapping_add(0x14);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esp.wrapping_add(0x28);
                ebx = 5;
                self.m.w32(esp.wrapping_add(0x30), (edx));
                edx = eax;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x20), (0x683));
                self.m.w32(esp.wrapping_add(0x24), (ebx));
                self.m.w32(esp.wrapping_add(0x28), (ebp));
                self.m.w32(esp.wrapping_add(0x2C), (0x67F));
                self.m.w32(esp.wrapping_add(0x30), (ebx));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x52E3BA;
                continue;
            }
            0x52E364 => {
                eax = (eax & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = 3;
                ebx = 5;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52E376; continue; }
                pc = 0x52E370;
                continue;
            }
            0x52E370 => {
                fl_a = ecx; fl_b = ebx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x52E376; continue; }
                pc = 0x52E374;
                continue;
            }
            0x52E374 => {
                eax = (eax & !0xFF) | ((1) & 0xFF);
                pc = 0x52E376;
                continue;
            }
            0x52E376 => {
                edx = self.m.r32(esp.wrapping_add(0x10));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                ecx = (ecx & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x680;
                ecx = ecx.wrapping_add(0x680);
                fl_a = ecx; fl_b = addo;
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52E394);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978f0(&mut r) { self.gen_bt.push(0x52E394); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E180, 0x52E394);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x52E3C9; continue; }
                pc = 0x52E39B;
                continue;
            }
            0x52E39B => {
                edx = esp.wrapping_add(0x2C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0xB;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x38), (0x683));
                self.m.w32(esp.wrapping_add(0x3C), (ebx));
                self.m.w32(esp.wrapping_add(0x40), (ebp));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x52E3BA;
                continue;
            }
            0x52E3BA => {
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x664FFC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52E3C6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x52E3C6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E180, 0x52E3C6);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                pc = 0x52E3C9;
                continue;
            }
            0x52E3C9 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52E3DD; continue; }
                pc = 0x52E3CD;
                continue;
            }
            0x52E3CD => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi.wrapping_add(0x298));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52E3DD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52acb0(&mut r) { self.gen_bt.push(0x52E3DD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E180, 0x52E3DD);
                pc = 0x52E3DD;
                continue;
            }
            0x52E3DD => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x2C;
                esp = esp.wrapping_add(0x2C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x52e410 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_52e410(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x52E410, 0);
        let mut pc = 0x52E410u32;
        loop {
            match pc {
            0x52E410 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0xC));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi.wrapping_add(0x488));
                eax = self.m.r32(eax.wrapping_add(0x24));
                edx = (self.m.r8(eax) as u32);
                fl_a = edi; fl_b = edx;
                if fl_a >= fl_b { pc = 0x52E4A0; continue; }
                pc = 0x52E42D;
                continue;
            }
            0x52E42D => {
                ecx = edi.wrapping_add(edi.wrapping_mul(4));
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                ecx = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4);
                eax = (self.m.r8(ebx) as u32);
                fl_a = eax; fl_b = 2;
                eax = eax.wrapping_sub(2);
                if fl_a == fl_b { pc = 0x52E49B; continue; }
                pc = 0x52E43F;
                continue;
            }
            0x52E43F => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x52E496; continue; }
                pc = 0x52E444;
                continue;
            }
            0x52E444 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x52E4A0; continue; }
                pc = 0x52E449;
                continue;
            }
            0x52E449 => {
                fl_a = ebp; fl_b = 0xA;
                pc = 0x52E44C;
                continue;
            }
            0x52E44C => {
                if fl_a < fl_b { pc = 0x52E4A0; continue; }
                pc = 0x52E44E;
                continue;
            }
            0x52E44E => {
                eax = (((self.m.r8(ebx.wrapping_add(1)) as u32) as u8 as i8 as i32) as u32);
                fl_a = eax; fl_b = edx;
                if fl_a >= fl_b { pc = 0x52E4A0; continue; }
                pc = 0x52E456;
                continue;
            }
            0x52E456 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52E462);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52edf0(&mut r) { self.gen_bt.push(0x52E462); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E410, 0x52E462);
                ecx = self.m.r32(esi.wrapping_add(0x288));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52E472);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52acb0(&mut r) { self.gen_bt.push(0x52E472); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E410, 0x52E472);
                esi = self.m.r32(esi.wrapping_add(0x488));
                edx = self.m.r32(esi.wrapping_add(0x24));
                eax = (eax & !0xFF) | (((self.m.r8(ebx.wrapping_add(1)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = (((self.m.r8(edx.wrapping_add(0xD9DD)) as u32)) & 0xFF);
                if fl_a != fl_b { pc = 0x52E48E; continue; }
                pc = 0x52E486;
                continue;
            }
            0x52E486 => {
                self.m.w8(esi.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x7DF0), (1) as u8);
                pc = 0x52E48E;
                continue;
            }
            0x52E48E => {
                eax = 0;
                fl_a = 0; fl_b = 0;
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
            0x52E496 => {
                fl_a = ebp; fl_b = 0xE;
                pc = 0x52E44C;
                continue;
            }
            0x52E49B => {
                fl_a = ebp; fl_b = 0x12;
                if fl_a >= fl_b { pc = 0x52E44E; continue; }
                pc = 0x52E4A0;
                continue;
            }
            0x52E4A0 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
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

    /// WA 0x52e4b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_52e4b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x52E4B0, 0);
        let mut pc = 0x52E4B0u32;
        loop {
            match pc {
            0x52E4B0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0x40C;
                esp = esp.wrapping_sub(0x40C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ebp.wrapping_add(8));
                ecx = self.m.r32(ebx.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(ebp.wrapping_add(0xC));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = (((self.m.r8(edx.wrapping_add(0xD9DC)) as u32) as u8 as i8 as i32) as u32);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52E4E0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52e410(&mut r) { self.gen_bt.push(0x52E4E0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E4B0, 0x52E4E0);
                eax = self.m.r32(ebx.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = (((self.m.r8(ecx.wrapping_add(0xD9DC)) as u32) as u8 as i8 as i32) as u32);
                eax = self.m.r32(ebp.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x20);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                self.m.w32(esp.wrapping_add(0x20), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52E507);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x52E507); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E4B0, 0x52E507);
                esi = self.m.r32(esp.wrapping_add(0x20));
                eax = self.m.r32(ebx.wrapping_add(0x50));
                let addo = 0xB;
                esi = esi.wrapping_add(0xB);
                fl_a = esi; fl_b = addo;
                esi = esi & 0xFFFFFFFC;
                fl_a = esi; fl_b = 0;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                ecx = esi.wrapping_add(4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52E51F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9330(&mut r) { self.gen_bt.push(0x52E51F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E4B0, 0x52E51F);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52E53F; continue; }
                pc = 0x52E523;
                continue;
            }
            0x52E523 => {
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(eax, (0x70));
                if fl_a == 0 { pc = 0x52E53F; continue; }
                pc = 0x52E52D;
                continue;
            }
            0x52E52D => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x14);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52E53C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x52E53C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E4B0, 0x52E53C);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x52E53F;
                continue;
            }
            0x52E53F => {
                eax = self.m.r32(ebx.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x1C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x52E590; continue; }
                pc = 0x52E54B;
                continue;
            }
            0x52E54B => {
                eax = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x79;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52E590; continue; }
                pc = 0x52E557;
                continue;
            }
            0x52E557 => {
                eax = self.m.r32(ebx.wrapping_add(0x44));
                ecx = esi.wrapping_add(4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52E562);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9330(&mut r) { self.gen_bt.push(0x52E562); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E4B0, 0x52E562);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52E582; continue; }
                pc = 0x52E566;
                continue;
            }
            0x52E566 => {
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(eax, (0x70));
                if fl_a == 0 { pc = 0x52E582; continue; }
                pc = 0x52E570;
                continue;
            }
            0x52E570 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x14);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52E57F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x52E57F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E4B0, 0x52E57F);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x52E582;
                continue;
            }
            0x52E582 => {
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
            0x52E590 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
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

    /// WA 0x52e5a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_52e5a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x52E5A0, 0);
        let mut pc = 0x52E5A0u32;
        loop {
            match pc {
            0x52E5A0 => {
                fl_a = esp; fl_b = 0x858;
                esp = esp.wrapping_sub(0x858);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x538);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x105; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(esp.wrapping_add(0x140), (6) as u8);
                let tgt = self.m.r32(0x61A318);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52E5C5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52E5C5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E5A0, 0x52E5C5);
                { let v = 0x105; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x34);
                self.m.w8(esp.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x53C), (0x5C) as u8);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                let tgt = self.m.r32(0x61A390);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52E5E6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52E5E6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E5A0, 0x52E5E6);
                ebp = eax;
                fl_a = ebp & ebp; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (ebp));
                if fl_a == 0 { pc = 0x52E624; continue; }
                pc = 0x52E5F0;
                continue;
            }
            0x52E5F0 => {
                edx = esp.wrapping_add(0x30);
                { let v = 0x5C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52E5FC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d4770(&mut r) { self.gen_bt.push(0x52E5FC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E5A0, 0x52E5FC);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52E618; continue; }
                pc = 0x52E603;
                continue;
            }
            0x52E603 => {
                self.m.w8(eax.wrapping_add(1), (0) as u8);
                ecx = esp.wrapping_add(0x30);
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                ebp = eax;
                pc = 0x52E624;
                continue;
            }
            0x52E618 => {
                self.m.w32(esp.wrapping_add(0x14), (0));
                ebp = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x52E624;
                continue;
            }
            0x52E624 => {
                edx = self.m.r32(esp.wrapping_add(0x86C));
                ecx = self.m.r32(edx.wrapping_add(0x488));
                eax = self.m.r32(ecx.wrapping_add(0x24));
                esi = self.m.r32(eax.wrapping_add(0xD774));
                eax = 0xAF286BCB;
                { let p = (eax as u64) * (esi as u64); eax = p as u32; edx = (p >> 32) as u32; fl_a = (edx != 0) as u32; fl_b = 0; }
                eax = esi;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (eax >> (1 - 1)) & 1;
                eax = (eax >> (1 & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (eax >> (4 - 1)) & 1;
                eax = (eax >> (4 & 31));
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_mul(0x13);
                ebx = esi;
                esi = esi.wrapping_mul(0x19660D);
                fl_a = ebx; fl_b = eax;
                ebx = ebx.wrapping_sub(eax);
                let addo = 0x3C6EF35F;
                esi = esi.wrapping_add(0x3C6EF35F);
                fl_a = esi; fl_b = addo;
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x52E68A; continue; }
                pc = 0x52E665;
                continue;
            }
            0x52E665 => {
                pc = 0x52E670;
                continue;
            }
            0x52E670 => {
                self.m.w32(esp.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x139), (esi));
                esi = esi.wrapping_mul(0x19660D);
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                let addo = 0x3C6EF35F;
                esi = esi.wrapping_add(0x3C6EF35F);
                fl_a = esi; fl_b = addo;
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52E670; continue; }
                pc = 0x52E68A;
                continue;
            }
            0x52E68A => {
                ecx = self.m.r32(ecx.wrapping_add(0x1C));
                fl_a = ecx & ecx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x24), (esi));
                edi = ebx;
                if fl_a == 0 { pc = 0x52E6A6; continue; }
                pc = 0x52E697;
                continue;
            }
            0x52E697 => {
                ecx = self.m.r32(ecx.wrapping_add(0xD74));
                fl_a = ecx; fl_b = 2;
                ecx = ecx.wrapping_sub(2);
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                pc = 0x52E6AE;
                continue;
            }
            0x52E6A6 => {
                self.m.w32(esp.wrapping_add(0x18), (0x3FD));
                pc = 0x52E6AE;
                continue;
            }
            0x52E6AE => {
                let tgt = self.m.r32(0x61A2C0);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52E6B4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52E6B4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E5A0, 0x52E6B4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52E6BC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5effb6(&mut r) { self.gen_bt.push(0x52E6BC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E5A0, 0x52E6BC);
                ecx = esp.wrapping_add(0x640);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x24), (eax));
                self.m.w32(esp.wrapping_add(0x648), (0x224));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52E6D9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5effb0(&mut r) { self.gen_bt.push(0x52E6D9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E5A0, 0x52E6D9);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52E867; continue; }
                pc = 0x52E6E1;
                continue;
            }
            0x52E6E1 => {
                edx = self.m.r32(esp.wrapping_add(0x20));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x53C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x768);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52E6FB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d463c(&mut r) { self.gen_bt.push(0x52E6FB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E5A0, 0x52E6FB);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52E728; continue; }
                pc = 0x52E702;
                continue;
            }
            0x52E702 => {
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x52E7DC; continue; }
                pc = 0x52E70A;
                continue;
            }
            0x52E70A => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x34);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x768);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52E71D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d463c(&mut r) { self.gen_bt.push(0x52E71D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E5A0, 0x52E71D);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x52E7DC; continue; }
                pc = 0x52E728;
                continue;
            }
            0x52E728 => {
                eax = esp.wrapping_add(0x760);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52E734);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_591730(&mut r) { self.gen_bt.push(0x52E734); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E5A0, 0x52E734);
                ecx = self.m.r32(esp.wrapping_add(0x18));
                ebp = eax;
                eax = esi;
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                eax = eax.wrapping_mul(0x19660D);
                let addo = esi;
                ebp = ebp.wrapping_add(esi);
                fl_a = ebp; fl_b = addo;
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                let addo = 0xFFFFFFF0;
                ecx = ecx.wrapping_add(0xFFFFFFF0);
                fl_a = ecx; fl_b = addo;
                fl_a = edi; fl_b = ecx;
                self.m.w32(esp.wrapping_add(0x2C), (edx));
                esi = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x52E7C7; continue; }
                pc = 0x52E763;
                continue;
            }
            0x52E763 => {
                fl_a = self.m.r32(0x7A0EC4); fl_b = 0;
                if fl_a != fl_b { pc = 0x52E77B; continue; }
                pc = 0x52E76C;
                continue;
            }
            0x52E76C => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52E771);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_591580(&mut r) { self.gen_bt.push(0x52E771); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E5A0, 0x52E771);
                self.m.w32(0x7A0EC4, (1));
                pc = 0x52E77B;
                continue;
            }
            0x52E77B => {
                eax = edi;
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                ecx = esp.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x139);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52E78B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5916e0(&mut r) { self.gen_bt.push(0x52E78B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E5A0, 0x52E78B);
                ecx = self.m.r32(esp.wrapping_add(0x86C));
                edx = !edx;
                self.m.w32(esp.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x13D), (edx));
                eax = !eax;
                edx = esp.wrapping_add(0x138);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x13D), (eax));
                eax = edi.wrapping_add(9);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52E7B5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52e4b0(&mut r) { self.gen_bt.push(0x52E7B5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E5A0, 0x52E7B5);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52E858; continue; }
                pc = 0x52E7BD;
                continue;
            }
            0x52E7BD => {
                esi = self.m.r32(esp.wrapping_add(0x24));
                edx = self.m.r32(esp.wrapping_add(0x2C));
                edi = ebx;
                pc = 0x52E7C7;
                continue;
            }
            0x52E7C7 => {
                self.m.w32(esp.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x139), (ebp));
                ebp = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(esp.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x13D), (edx));
                let addo = 8;
                edi = edi.wrapping_add(8);
                fl_a = edi; fl_b = addo;
                pc = 0x52E7DC;
                continue;
            }
            0x52E7DC => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                edx = esp.wrapping_add(0x640);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52E7EE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5effaa(&mut r) { self.gen_bt.push(0x52E7EE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E5A0, 0x52E7EE);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x52E6E1; continue; }
                pc = 0x52E7F6;
                continue;
            }
            0x52E7F6 => {
                fl_a = edi; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x52E867; continue; }
                pc = 0x52E7FA;
                continue;
            }
            0x52E7FA => {
                fl_a = self.m.r32(0x7A0EC4); fl_b = eax;
                if fl_a != fl_b { pc = 0x52E811; continue; }
                pc = 0x52E802;
                continue;
            }
            0x52E802 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52E807);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_591580(&mut r) { self.gen_bt.push(0x52E807); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E5A0, 0x52E807);
                self.m.w32(0x7A0EC4, (1));
                pc = 0x52E811;
                continue;
            }
            0x52E811 => {
                eax = edi;
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                ecx = esp.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x139);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52E821);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5916e0(&mut r) { self.gen_bt.push(0x52E821); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E5A0, 0x52E821);
                edx = !edx;
                eax = !eax;
                ecx = esp.wrapping_add(0x138);
                self.m.w32(esp.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x13D), (edx));
                edx = self.m.r32(esp.wrapping_add(0x86C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x13D), (eax));
                eax = edi.wrapping_add(9);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52E84B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52e4b0(&mut r) { self.gen_bt.push(0x52E84B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E5A0, 0x52E84B);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x858;
                esp = esp.wrapping_add(0x858);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52E858 => {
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
                let addo = 0x858;
                esp = esp.wrapping_add(0x858);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52E867 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x858;
                esp = esp.wrapping_add(0x858);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x52e880 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_52e880(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x52E880, 0);
        let mut pc = 0x52E880u32;
        loop {
            match pc {
            0x52E880 => {
                fl_a = esp; fl_b = 0x420;
                esp = esp.wrapping_sub(0x420);
                edx = self.m.r32(esp.wrapping_add(0x424));
                ecx = self.m.r32(eax.wrapping_add(0x488));
                edx = edx.wrapping_mul(0x68);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ecx.wrapping_add(0x1C));
                eax = self.m.r32(edx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x24));
                ecx = self.m.r32(eax.wrapping_add(0xC));
                ebp = edx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x24);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(eax.wrapping_add(0x18));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi; fl_b = ebx;
                eax = edi;
                self.m.w8(esp.wrapping_add(0x13), ((ebx & 0xFF)) as u8);
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                self.m.w32(esp.wrapping_add(0x20), (eax));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x52E90C; continue; }
                pc = 0x52E8C6;
                continue;
            }
            0x52E8C6 => {
                eax = self.m.r32(esp.wrapping_add(0x434));
                ecx = esp.wrapping_add(0x28);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x30);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52E8E1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53e300(&mut r) { self.gen_bt.push(0x52E8E1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E880, 0x52E8E1);
                ecx = self.m.r32(esp.wrapping_add(0x14));
                eax = ecx.wrapping_sub(6);
                fl_a = eax; fl_b = 0x6E;
                if fl_a > fl_b { pc = 0x52E8FB; continue; }
                pc = 0x52E8ED;
                continue;
            }
            0x52E8ED => {
                eax = (self.m.r8(eax.wrapping_add(0x52E940)) as u32);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x52E938));
                continue;
            }
            0x52E8FB => {
                self.m.w8(esp.wrapping_add(0x13), (1) as u8);
                pc = 0x52E900;
                continue;
            }
            0x52E900 => {
                fl_a = ecx; fl_b = 2;
                if fl_a == fl_b { pc = 0x52E90C; continue; }
                pc = 0x52E905;
                continue;
            }
            0x52E905 => {
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52E8C6; continue; }
                pc = 0x52E90C;
                continue;
            }
            0x52E90C => {
                eax = self.m.r32(ebp);
                ecx = self.m.r32(esp.wrapping_add(0x18));
                edx = self.m.r32(esp.wrapping_add(0x1C));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax.wrapping_add(0x14), (edx));
                self.m.w32(eax.wrapping_add(0x18), (ecx));
                eax = (eax & !0xFF) | (((self.m.r8(esp.wrapping_add(7)) as u32)) & 0xFF);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x420;
                esp = esp.wrapping_add(0x420);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x52e9b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_52e9b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x52E9B0, 0);
        let mut pc = 0x52E9B0u32;
        loop {
            match pc {
            0x52E9B0 => {
                fl_a = esp; fl_b = 0x7B8;
                esp = esp.wrapping_sub(0x7B8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x7C4));
                edx = ebx;
                edx = edx.wrapping_mul(0x68);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x7C4));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x1C));
                eax = self.m.r32(edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x24));
                eax = self.m.r32(eax.wrapping_add(0x18));
                fl_a = eax & eax; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x24), (ecx));
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                self.m.w32(esp.wrapping_add(0x20), (0));
                if (fl_a as i32) <= 0 { pc = 0x52ECA0; continue; }
                pc = 0x52E9F5;
                continue;
            }
            0x52E9F5 => {
                pc = 0x52E9FB;
                continue;
            }
            0x52E9F7 => {
                ecx = self.m.r32(esp.wrapping_add(0x24));
                pc = 0x52E9FB;
                continue;
            }
            0x52E9FB => {
                edx = esp.wrapping_add(0x28);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x20);
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52EA11);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53e300(&mut r) { self.gen_bt.push(0x52EA11); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E9B0, 0x52EA11);
                edi = self.m.r32(esp.wrapping_add(0x18));
                eax = edi.wrapping_sub(6);
                fl_a = eax; fl_b = 0x6E;
                if fl_a > fl_b { pc = 0x52EC4F; continue; }
                pc = 0x52EA21;
                continue;
            }
            0x52EA21 => {
                ecx = (self.m.r8(eax.wrapping_add(0x52ECD8)) as u32);
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x52ECB0));
                continue;
            }
            0x52EA2F => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x491)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x52EA59; continue; }
                pc = 0x52EA38;
                continue;
            }
            0x52EA38 => {
                edx = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = self.m.r32(edx.wrapping_add(0x98AC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x52EA59; continue; }
                pc = 0x52EA47;
                continue;
            }
            0x52EA47 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                eax = esp.wrapping_add(0x28);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0x50));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52EA59);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x52EA59); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E9B0, 0x52EA59);
                pc = 0x52EA59;
                continue;
            }
            0x52EA59 => {
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                ecx = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52EA67);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52e000(&mut r) { self.gen_bt.push(0x52EA67); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E9B0, 0x52EA67);
                pc = 0x52EC84;
                continue;
            }
            0x52EA6C => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x491)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x52EA96; continue; }
                pc = 0x52EA75;
                continue;
            }
            0x52EA75 => {
                edx = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = self.m.r32(edx.wrapping_add(0x98AC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x52EA96; continue; }
                pc = 0x52EA84;
                continue;
            }
            0x52EA84 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                eax = esp.wrapping_add(0x28);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0x50));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52EA96);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x52EA96); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E9B0, 0x52EA96);
                pc = 0x52EA96;
                continue;
            }
            0x52EA96 => {
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                edi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52EAA4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52e180(&mut r) { self.gen_bt.push(0x52EAA4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E9B0, 0x52EAA4);
                edi = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x52EC84;
                continue;
            }
            0x52EAAD => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x491)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x52EAD7; continue; }
                pc = 0x52EAB6;
                continue;
            }
            0x52EAB6 => {
                edx = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = self.m.r32(edx.wrapping_add(0x98AC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x52EAD7; continue; }
                pc = 0x52EAC5;
                continue;
            }
            0x52EAC5 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                eax = esp.wrapping_add(0x28);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0x50));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52EAD7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x52EAD7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E9B0, 0x52EAD7);
                pc = 0x52EAD7;
                continue;
            }
            0x52EAD7 => {
                edx = self.m.r32(esp.wrapping_add(0x2C));
                ecx = esp.wrapping_add(0x30);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebx;
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52EAEA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52e410(&mut r) { self.gen_bt.push(0x52EAEA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E9B0, 0x52EAEA);
                edi = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x52EC84;
                continue;
            }
            0x52EAF3 => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x491)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x52EB1D; continue; }
                pc = 0x52EAFC;
                continue;
            }
            0x52EAFC => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x98AC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x52EB1D; continue; }
                pc = 0x52EB0B;
                continue;
            }
            0x52EB0B => {
                eax = self.m.r32(ebp.wrapping_add(0x50));
                ecx = esp.wrapping_add(0x28);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x18));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52EB1D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x52EB1D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E9B0, 0x52EB1D);
                pc = 0x52EB1D;
                continue;
            }
            0x52EB1D => {
                { let v = 9; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                edi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52EB28);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52e180(&mut r) { self.gen_bt.push(0x52EB28); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E9B0, 0x52EB28);
                edi = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x52EC84;
                continue;
            }
            0x52EB31 => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x491)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x52EB5B; continue; }
                pc = 0x52EB3A;
                continue;
            }
            0x52EB3A => {
                edx = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = self.m.r32(edx.wrapping_add(0x98AC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x52EB5B; continue; }
                pc = 0x52EB49;
                continue;
            }
            0x52EB49 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                eax = esp.wrapping_add(0x28);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0x50));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52EB5B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x52EB5B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E9B0, 0x52EB5B);
                pc = 0x52EB5B;
                continue;
            }
            0x52EB5B => {
                fl_a = ebx; fl_b = 0xD;
                if fl_a >= fl_b { pc = 0x52EC84; continue; }
                pc = 0x52EB64;
                continue;
            }
            0x52EB64 => {
                edx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                edx = self.m.r32(esp.wrapping_add(0x2C));
                ecx = ebx.wrapping_add(ebx.wrapping_mul(4));
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                eax = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 5;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0x67B;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52EB92);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978f0(&mut r) { self.gen_bt.push(0x52EB92); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E9B0, 0x52EB92);
                ecx = self.m.r32(ebp.wrapping_add(0x298));
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52EBA5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52acb0(&mut r) { self.gen_bt.push(0x52EBA5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E9B0, 0x52EBA5);
                pc = 0x52EC84;
                continue;
            }
            0x52EBAA => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x491)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x52EBD4; continue; }
                pc = 0x52EBB3;
                continue;
            }
            0x52EBB3 => {
                edx = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = self.m.r32(edx.wrapping_add(0x98AC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x52EBD4; continue; }
                pc = 0x52EBC2;
                continue;
            }
            0x52EBC2 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                eax = esp.wrapping_add(0x28);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0x50));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52EBD4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x52EBD4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E9B0, 0x52EBD4);
                pc = 0x52EBD4;
                continue;
            }
            0x52EBD4 => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w8(ebx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x7DE3), (1) as u8);
                edx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x79;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52EC84; continue; }
                pc = 0x52EBF8;
                continue;
            }
            0x52EBF8 => {
                ecx = self.m.r32(ebp.wrapping_add(8));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0xC));
                eax = esp.wrapping_add(0x430);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52EC14);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52EC14); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E9B0, 0x52EC14);
                pc = 0x52EC84;
                continue;
            }
            0x52EC16 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                eax = esp.wrapping_add(0x28);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0x28));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52EC28);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x52EC28); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E9B0, 0x52EC28);
                ecx = self.m.r32(ebp.wrapping_add(0x28));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52EC33);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52b450(&mut r) { self.gen_bt.push(0x52EC33); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E9B0, 0x52EC33);
                pc = 0x52EC84;
                continue;
            }
            0x52EC35 => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a != 0 { pc = 0x52EC4F; continue; }
                pc = 0x52EC39;
                continue;
            }
            0x52EC39 => {
                edx = self.m.r32(ebp.wrapping_add(0x488));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esp.wrapping_add(0x2C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52EC49);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_540130(&mut r) { self.gen_bt.push(0x52EC49); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E9B0, 0x52EC49);
                self.m.w32(esp.wrapping_add(0x18), (eax));
                edi = eax;
                pc = 0x52EC4F;
                continue;
            }
            0x52EC4F => {
                esi = self.m.r32(esp.wrapping_add(0x14));
                eax = self.m.r32(esp.wrapping_add(0x7D4));
                let addo = 3;
                esi = esi.wrapping_add(3);
                fl_a = esi; fl_b = addo;
                esi = esi & 0xFFFFFFFC;
                fl_a = esi; fl_b = 0;
                ecx = esi.wrapping_add(4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52EC68);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9330(&mut r) { self.gen_bt.push(0x52EC68); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E9B0, 0x52EC68);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52EC84; continue; }
                pc = 0x52EC6C;
                continue;
            }
            0x52EC6C => {
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(eax, (edi));
                if fl_a == 0 { pc = 0x52EC84; continue; }
                pc = 0x52EC72;
                continue;
            }
            0x52EC72 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x2C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52EC81);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x52EC81); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52E9B0, 0x52EC81);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x52EC84;
                continue;
            }
            0x52EC84 => {
                fl_a = edi; fl_b = 2;
                eax = self.m.r32(esp.wrapping_add(0x1C));
                if fl_a == fl_b { pc = 0x52ECA0; continue; }
                pc = 0x52EC8D;
                continue;
            }
            0x52EC8D => {
                ecx = self.m.r32(esp.wrapping_add(0x20));
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = eax;
                self.m.w32(esp.wrapping_add(0x20), (ecx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52E9F7; continue; }
                pc = 0x52ECA0;
                continue;
            }
            0x52ECA0 => {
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
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x52ed50 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_52ed50(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x52ED50, 0);
        let mut pc = 0x52ED50u32;
        loop {
            match pc {
            0x52ED50 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = self.m.r32(esp.wrapping_add(8)); fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x20));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x52ED9E; continue; }
                pc = 0x52ED60;
                continue;
            }
            0x52ED60 => {
                fl_a = eax; fl_b = ecx;
                if fl_a == fl_b { pc = 0x52ED89; continue; }
                pc = 0x52ED64;
                continue;
            }
            0x52ED64 => {
                esi = self.m.r32(esi);
                edx = eax;
                fl_a = edx; fl_b = ecx;
                edx = edx.wrapping_sub(ecx);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = 0;
                fl_a = 0; fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52ED7E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x52ED7E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52ED50, 0x52ED7E);
                let addo = 0x20;
                esp = esp.wrapping_add(0x20);
                fl_a = esp; fl_b = addo;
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
            0x52ED89 => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x20));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x52ED99; continue; }
                pc = 0x52ED94;
                continue;
            }
            0x52ED94 => {
                esi = self.m.r32(esi.wrapping_add(4));
                pc = 0x52EDCC;
                continue;
            }
            0x52ED99 => {
                esi = self.m.r32(esi.wrapping_add(8));
                pc = 0x52EDCC;
                continue;
            }
            0x52ED9E => {
                fl_a = eax; fl_b = ecx;
                if fl_a == fl_b { pc = 0x52EDC8; continue; }
                pc = 0x52EDA2;
                continue;
            }
            0x52EDA2 => {
                esi = self.m.r32(esi.wrapping_add(0xC));
                edx = eax;
                fl_a = edx; fl_b = ecx;
                edx = edx.wrapping_sub(ecx);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = 0;
                fl_a = 0; fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52EDBD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x52EDBD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52ED50, 0x52EDBD);
                let addo = 0x20;
                esp = esp.wrapping_add(0x20);
                fl_a = esp; fl_b = addo;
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
            0x52EDC8 => {
                esi = self.m.r32(esi.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x52EDCC;
                continue;
            }
            0x52EDCC => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52EDD7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x52EDD7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52ED50, 0x52EDD7);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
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

    /// WA 0x52edf0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_52edf0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x52EDF0, 0);
        let mut pc = 0x52EDF0u32;
        loop {
            match pc {
            0x52EDF0 => {
                fl_a = esp; fl_b = 0x1C;
                esp = esp.wrapping_sub(0x1C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x28));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x15), (eax));
                self.m.w32(esp.wrapping_add(0x19), (eax));
                self.m.w16(esp.wrapping_add(0x1D), ((eax & 0xFFFF)) as u16);
                self.m.w8(esp.wrapping_add(0x1F), ((eax & 0xFF)) as u8);
                self.m.w8(esp.wrapping_add(0x20), ((eax & 0xFF)) as u8);
                self.m.w32(esp.wrapping_add(0x21), (eax));
                self.m.w32(esp.wrapping_add(0x25), (eax));
                self.m.w16(esp.wrapping_add(0x29), ((eax & 0xFFFF)) as u16);
                self.m.w8(esp.wrapping_add(0x2B), ((eax & 0xFF)) as u8);
                eax = (((self.m.r8(edi.wrapping_add(1)) as u32) as u8 as i8 as i32) as u32);
                esi = eax.wrapping_add(eax.wrapping_mul(4));
                self.m.w8(esp.wrapping_add(0x14), (0) as u8);
                ecx = self.m.r32(edx.wrapping_add(0x24));
                fl_c = ((esi as u64) >> (32 - 4)) as u32 & 1;
                esi = esi.wrapping_shl(4 & 31);
                fl_a = esi; fl_b = 0;
                fl_a = (((self.m.r8(edi) as u32)) & 0xFF); fl_b = ((4) & 0xFF);
                esi = esi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4);
                self.m.w32(esp.wrapping_add(0x10), (esi));
                if fl_a != fl_b { pc = 0x52EF60; continue; }
                pc = 0x52EE4E;
                continue;
            }
            0x52EE4E => {
                ecx = (((self.m.r8(ecx.wrapping_add(0xD9DD)) as u32) as u8 as i8 as i32) as u32);
                fl_a = self.m.r32(esp.wrapping_add(0x34)); fl_b = ecx;
                esi = self.m.r32(edi.wrapping_add(2));
                if fl_a != fl_b { pc = 0x52EF28; continue; }
                pc = 0x52EE62;
                continue;
            }
            0x52EE62 => {
                fl_a = eax; fl_b = self.m.r32(edx.wrapping_add(0x726C));
                if fl_a != fl_b { pc = 0x52EF28; continue; }
                pc = 0x52EE6E;
                continue;
            }
            0x52EE6E => {
                edx = self.m.r32(edx.wrapping_add(0x5CC));
                fl_a = self.m.r32(ebp.wrapping_add(0x264)); fl_b = edx;
                if fl_a != fl_b { pc = 0x52EED2; continue; }
                pc = 0x52EE7C;
                continue;
            }
            0x52EE7C => {
                fl_a = edx; fl_b = esi;
                if fl_a != fl_b { pc = 0x52EE9D; continue; }
                pc = 0x52EE80;
                continue;
            }
            0x52EE80 => {
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                fl_a = 0; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x665000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52EE90);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x52EE90); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52EDF0, 0x52EE90);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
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
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52EE9D => {
                edx = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(edx.wrapping_add(0x5CC));
                eax = ecx;
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 0;
                fl_a = 0; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x665024; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52EEC5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x52EEC5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52EDF0, 0x52EEC5);
                let addo = 0x20;
                esp = esp.wrapping_add(0x20);
                fl_a = esp; fl_b = addo;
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
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52EED2 => {
                fl_a = edx; fl_b = esi;
                if fl_a != fl_b { pc = 0x52EEF3; continue; }
                pc = 0x52EED6;
                continue;
            }
            0x52EED6 => {
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                fl_a = 0; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x665058; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52EEE6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x52EEE6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52EDF0, 0x52EEE6);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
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
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52EEF3 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x5CC));
                eax = ecx;
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 0;
                fl_a = 0; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6650A0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52EF1B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x52EF1B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52EDF0, 0x52EF1B);
                let addo = 0x20;
                esp = esp.wrapping_add(0x20);
                fl_a = esp; fl_b = addo;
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
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52EF28 => {
                ecx = self.m.r32(edi.wrapping_add(6));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x18);
                { let v = 0x6650E4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x40), (0x6650DC));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52EF43);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x52EF43); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52EDF0, 0x52EF43);
                eax = self.m.r32(0x6650EC);
                ecx = self.m.r32(0x6650F0);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x20), (eax));
                self.m.w32(esp.wrapping_add(0x24), (ecx));
                ebx = esi;
                pc = 0x52F05B;
                continue;
            }
            0x52EF60 => {
                edx = self.m.r32(edi.wrapping_add(6));
                esi = self.m.r32(edi.wrapping_add(0xA));
                ebx = self.m.r32(edi.wrapping_add(2));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x24);
                { let v = 0x6650E4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52EF79);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x52EF79); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52EDF0, 0x52EF79);
                eax = self.m.r32(ebp.wrapping_add(0x488));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = (((self.m.r8(edi) as u32)) & 0xFF); fl_b = ((2) & 0xFF);
                if fl_a != fl_b { pc = 0x52EFF6; continue; }
                pc = 0x52EF87;
                continue;
            }
            0x52EF87 => {
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = (((self.m.r8(ecx.wrapping_add(0xD9DD)) as u32) as u8 as i8 as i32) as u32);
                fl_a = self.m.r32(esp.wrapping_add(0x34)); fl_b = edx;
                if fl_a != fl_b { pc = 0x52EFD6; continue; }
                pc = 0x52EF97;
                continue;
            }
            0x52EF97 => {
                ecx = (((self.m.r8(edi.wrapping_add(1)) as u32) as u8 as i8 as i32) as u32);
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0x726C));
                if fl_a != fl_b { pc = 0x52EFD6; continue; }
                pc = 0x52EFA3;
                continue;
            }
            0x52EFA3 => {
                edx = self.m.r32(edi.wrapping_add(6));
                eax = self.m.r32(eax.wrapping_add(0x5CC));
                ecx = self.m.r32(ebp.wrapping_add(0x268));
                { let v = 0x649470; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(0x264)); fl_b = eax;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = (edx & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                ecx = ebx;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52EFCC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52ed50(&mut r) { self.gen_bt.push(0x52EFCC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52EDF0, 0x52EFCC);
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
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52EFD6 => {
                eax = self.m.r32(edi.wrapping_add(0xE));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x18);
                { let v = 0x6650E4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x40), (0x6650F4));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52EFF1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x52EFF1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52EDF0, 0x52EFF1);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x52F05B;
                continue;
            }
            0x52EFF6 => {
                edx = self.m.r32(eax.wrapping_add(0x24));
                ecx = (((self.m.r8(edx.wrapping_add(0xD9DD)) as u32) as u8 as i8 as i32) as u32);
                fl_a = self.m.r32(esp.wrapping_add(0x34)); fl_b = ecx;
                if fl_a != fl_b { pc = 0x52F040; continue; }
                pc = 0x52F006;
                continue;
            }
            0x52F006 => {
                edx = (((self.m.r8(edi.wrapping_add(1)) as u32) as u8 as i8 as i32) as u32);
                fl_a = edx; fl_b = self.m.r32(eax.wrapping_add(0x726C));
                if fl_a != fl_b { pc = 0x52F040; continue; }
                pc = 0x52F012;
                continue;
            }
            0x52F012 => {
                ecx = self.m.r32(edi.wrapping_add(6));
                edx = self.m.r32(ebp.wrapping_add(0x268));
                eax = self.m.r32(eax.wrapping_add(0x5CC));
                { let v = 0x649484; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebp.wrapping_add(0x270));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52F036);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52ed50(&mut r) { self.gen_bt.push(0x52F036); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52EDF0, 0x52F036);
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
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52F040 => {
                edx = self.m.r32(0x6650EC);
                eax = self.m.r32(0x6650F0);
                self.m.w32(esp.wrapping_add(0x34), (0x665100));
                self.m.w32(esp.wrapping_add(0x14), (edx));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                pc = 0x52F05B;
                continue;
            }
            0x52F05B => {
                fl_a = (((self.m.r8(esp.wrapping_add(0x3C)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x52F074; continue; }
                pc = 0x52F062;
                continue;
            }
            0x52F062 => {
                ecx = self.m.r32(esp.wrapping_add(0x38));
                self.m.w32(esp.wrapping_add(0x3C), (0x66510C));
                self.m.w32(esp.wrapping_add(0x30), (ecx));
                pc = 0x52F081;
                continue;
            }
            0x52F074 => {
                eax = 0x643F2B;
                self.m.w32(esp.wrapping_add(0x3C), (eax));
                self.m.w32(esp.wrapping_add(0x30), (eax));
                pc = 0x52F081;
                continue;
            }
            0x52F081 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 5;
                ebp = 0;
                fl_a = 0; fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x4C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = eax;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x48));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x54));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x66511C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52F0B2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x52F0B2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52EDF0, 0x52F0B2);
                let addo = 0x30;
                esp = esp.wrapping_add(0x30);
                fl_a = esp; fl_b = addo;
                fl_a = ebx; fl_b = esi;
                edi = eax;
                if fl_a == fl_b { pc = 0x52F0D0; continue; }
                pc = 0x52F0BB;
                continue;
            }
            0x52F0BB => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x665148; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52F0CD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_597970(&mut r) { self.gen_bt.push(0x52F0CD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52EDF0, 0x52F0CD);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x52F0D0;
                continue;
            }
            0x52F0D0 => {
                eax = edi;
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
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x52f0e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_52f0e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x52F0E0, 0);
        let mut pc = 0x52F0E0u32;
        loop {
            match pc {
            0x52F0E0 => {
                fl_a = esp; fl_b = 0x410;
                esp = esp.wrapping_sub(0x410);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x420));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                eax = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x1C));
                eax = self.m.r32(esp.wrapping_add(0x420));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52F10D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52e4b0(&mut r) { self.gen_bt.push(0x52F10D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52F0E0, 0x52F10D);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x52F241; continue; }
                pc = 0x52F117;
                continue;
            }
            0x52F117 => {
                eax = self.m.r32(edi.wrapping_add(0x488));
                edx = self.m.r32(eax.wrapping_add(0x24));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(edx.wrapping_add(0xD9DC)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                ecx = (ecx & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi; fl_b = ebx;
                edx = (edx & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                fl_a = ecx; fl_b = edx;
                if fl_a != fl_b { pc = 0x52F142; continue; }
                pc = 0x52F136;
                continue;
            }
            0x52F136 => {
                fl_a = (((self.m.r8(eax.wrapping_add(0x7E1F)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x52F241; continue; }
                pc = 0x52F142;
                continue;
            }
            0x52F142 => {
                eax = esi.wrapping_add(0x40);
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = self.m.r32(edi.wrapping_add(0x488));
                self.m.w32(esp.wrapping_add(0x18), (0xFFFFFFFF));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = (((self.m.r8(ecx.wrapping_add(0xD9DC)) as u32) as u8 as i8 as i32) as u32);
                self.m.w32(esp.wrapping_add(0x10), (edx));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                eax = (((self.m.r8(ecx.wrapping_add(0xD9DC)) as u32) as u8 as i8 as i32) as u32);
                edx = eax.wrapping_add(eax.wrapping_mul(4));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((edx as u64) >> (32 - 4)) as u32 & 1;
                edx = edx.wrapping_shl(4 & 31);
                fl_a = edx; fl_b = 0;
                ecx = edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52F184);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52edf0(&mut r) { self.gen_bt.push(0x52F184); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52F0E0, 0x52F184);
                { let v = 0x118; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x24);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52F194);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d34f0(&mut r) { self.gen_bt.push(0x52F194); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52F0E0, 0x52F194);
                eax = self.m.r32(edi.wrapping_add(0x3C));
                self.m.w8(esp.wrapping_add(0x140), ((ebx & 0xFF)) as u8);
                self.m.w32(eax.wrapping_add(0x18), (ebx));
                self.m.w32(eax.wrapping_add(0x14), (ebx));
                self.m.w32(eax.wrapping_add(0x10), (ebx));
                self.m.w32(eax.wrapping_add(0xC), (ebx));
                self.m.w32(eax.wrapping_add(8), (ebx));
                eax = self.m.r32(edi.wrapping_add(0x3C));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                ecx = 0x12C;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52F1BD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9330(&mut r) { self.gen_bt.push(0x52F1BD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52F0E0, 0x52F1BD);
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x52F1DD; continue; }
                pc = 0x52F1C1;
                continue;
            }
            0x52F1C1 => {
                { let v = 0x128; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x14);
                self.m.w32(eax, (0xF));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52F1DA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x52F1DA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52F0E0, 0x52F1DA);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x52F1DD;
                continue;
            }
            0x52F1DD => {
                ebp = self.m.r32(esp.wrapping_add(0xC));
                edx = self.m.r32(ebp);
                eax = self.m.r32(edi.wrapping_add(0x3C));
                edx = self.m.r32(edx.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52F1EF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52F1EF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52F0E0, 0x52F1EF);
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52F1F6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53e380(&mut r) { self.gen_bt.push(0x52F1F6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52F0E0, 0x52F1F6);
                ecx = self.m.r32(esp.wrapping_add(0x18));
                edx = self.m.r32(esp.wrapping_add(0x14));
                eax = esp.wrapping_add(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_add(0x1C), (0x64));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52F215);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52af70(&mut r) { self.gen_bt.push(0x52F215); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52F0E0, 0x52F215);
                fl_a = (((self.m.r8(edi.wrapping_add(0x491)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x52F245; continue; }
                pc = 0x52F21D;
                continue;
            }
            0x52F21D => {
                eax = self.m.r32(edi.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x98AC)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x52F245; continue; }
                pc = 0x52F22B;
                continue;
            }
            0x52F22B => {
                eax = self.m.r32(edi.wrapping_add(0x50));
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x128;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52F23F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x52F23F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52F0E0, 0x52F23F);
                pc = 0x52F245;
                continue;
            }
            0x52F241 => {
                ebp = self.m.r32(esp.wrapping_add(0xC));
                pc = 0x52F245;
                continue;
            }
            0x52F245 => {
                self.m.w32(edi.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x190), (ebx));
                edx = self.m.r32(ebp);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52F259);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52F259); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52F0E0, 0x52F259);
                edi = self.m.r32(edi.wrapping_add(0x40));
                self.m.w32(edi.wrapping_add(0x18), (ebx));
                self.m.w32(edi.wrapping_add(0x14), (ebx));
                self.m.w32(edi.wrapping_add(0x10), (ebx));
                self.m.w32(edi.wrapping_add(0xC), (ebx));
                self.m.w32(edi.wrapping_add(8), (ebx));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x410;
                esp = esp.wrapping_add(0x410);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x52f280 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_52f280(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x52F280, 0);
        let mut pc = 0x52F280u32;
        loop {
            match pc {
            0x52F280 => {
                fl_a = esp; fl_b = 0x408;
                esp = esp.wrapping_sub(0x408);
                fl_a = self.m.r32(edi.wrapping_add(0x270)); fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x410));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x52F2E8; continue; }
                pc = 0x52F298;
                continue;
            }
            0x52F298 => {
                fl_a = (((self.m.r8(edi.wrapping_add(0x491)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x52F2E8; continue; }
                pc = 0x52F2A1;
                continue;
            }
            0x52F2A1 => {
                eax = self.m.r32(edi.wrapping_add(0x264));
                ecx = self.m.r32(edi.wrapping_add(0x268));
                esi = edx;
                let addo = 3;
                esi = esi.wrapping_add(3);
                fl_a = esi; fl_b = addo;
                self.m.w32(esp.wrapping_add(8), (eax));
                eax = self.m.r32(edi.wrapping_add(0x50));
                self.m.w32(esp.wrapping_add(0xC), (ecx));
                esi = esi & 0xFFFFFFFC;
                fl_a = esi; fl_b = 0;
                ecx = esi.wrapping_add(4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52F2C8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9330(&mut r) { self.gen_bt.push(0x52F2C8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52F280, 0x52F2C8);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52F2E8; continue; }
                pc = 0x52F2CC;
                continue;
            }
            0x52F2CC => {
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(eax, (8));
                if fl_a == 0 { pc = 0x52F2E8; continue; }
                pc = 0x52F2D6;
                continue;
            }
            0x52F2D6 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0xC);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52F2E5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x52F2E5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52F280, 0x52F2E5);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x52F2E8;
                continue;
            }
            0x52F2E8 => {
                edx = self.m.r32(edi.wrapping_add(0x270));
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x52F322; continue; }
                pc = 0x52F2F2;
                continue;
            }
            0x52F2F2 => {
                eax = self.m.r32(ebp);
                fl_a = eax; fl_b = self.m.r32(edi.wrapping_add(0x264));
                if fl_a != fl_b { pc = 0x52F322; continue; }
                pc = 0x52F2FD;
                continue;
            }
            0x52F2FD => {
                ecx = self.m.r32(ebp.wrapping_add(4));
                fl_a = ecx; fl_b = self.m.r32(edi.wrapping_add(0x268));
                if fl_a != fl_b { pc = 0x52F322; continue; }
                pc = 0x52F308;
                continue;
            }
            0x52F308 => {
                self.m.w32(edi.wrapping_add(0x270), (0));
                eax = 1;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x408;
                esp = esp.wrapping_add(0x408);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52F322 => {
                fl_a = edx & edx; fl_b = 0;
                esi = self.m.r32(ebp);
                eax = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x726C));
                self.m.w32(esp.wrapping_add(0xA), (esi));
                esi = self.m.r32(ebp.wrapping_add(4));
                self.m.w8(esp.wrapping_add(9), ((ecx & 0xFF)) as u8);
                self.m.w32(esp.wrapping_add(0xE), (esi));
                if fl_a != 0 { pc = 0x52F35A; continue; }
                pc = 0x52F344;
                continue;
            }
            0x52F344 => {
                edx = self.m.r32(eax.wrapping_add(0x5CC));
                self.m.w8(esp.wrapping_add(8), (3) as u8);
                self.m.w32(esp.wrapping_add(0x12), (edx));
                eax = 0xE;
                pc = 0x52F382;
                continue;
            }
            0x52F35A => {
                eax = self.m.r32(edi.wrapping_add(0x264));
                edx = self.m.r32(edi.wrapping_add(0x268));
                self.m.w32(esp.wrapping_add(0x12), (eax));
                self.m.w32(edi.wrapping_add(0x270), (0));
                self.m.w8(esp.wrapping_add(8), (2) as u8);
                self.m.w32(esp.wrapping_add(0x16), (edx));
                eax = 0x12;
                pc = 0x52F382;
                continue;
            }
            0x52F382 => {
                edx = esp.wrapping_add(8);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52F391);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52f0e0(&mut r) { self.gen_bt.push(0x52F391); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52F280, 0x52F391);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebp = self.m.r32(esp);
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

    /// WA 0x52f3a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_52f3a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x52F3A0, 0);
        let mut pc = 0x52F3A0u32;
        loop {
            match pc {
            0x52F3A0 => {
                fl_a = esp; fl_b = 0x2C;
                esp = esp.wrapping_sub(0x2C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x38));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(0x270)); fl_b = edx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(eax.wrapping_add(0x5CC));
                self.m.w32(esp.wrapping_add(0x10), (edi));
                self.m.w32(esp.wrapping_add(0x40), (edx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52F3D6; continue; }
                pc = 0x52F3C9;
                continue;
            }
            0x52F3C9 => {
                self.m.w32(esp.wrapping_add(0x40), (1));
                pc = 0x52F4E5;
                continue;
            }
            0x52F3D6 => {
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xDB0C)) as u32)) & 0xFF); fl_b = (((edx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x52F3F6; continue; }
                pc = 0x52F3E1;
                continue;
            }
            0x52F3E1 => {
                fl_a = self.m.r32(eax.wrapping_add(0x725C)); fl_b = edx;
                if fl_a != fl_b { pc = 0x52F3F6; continue; }
                pc = 0x52F3E9;
                continue;
            }
            0x52F3E9 => {
                self.m.w32(esp.wrapping_add(0x40), (1));
                pc = 0x52F4E5;
                continue;
            }
            0x52F3F6 => {
                fl_a = self.m.r32(eax.wrapping_add(0x7258)); fl_b = edx;
                if fl_a == fl_b { pc = 0x52F4E5; continue; }
                pc = 0x52F402;
                continue;
            }
            0x52F402 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(ecx) as u32)) & 0xFF);
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x52F4E5; continue; }
                pc = 0x52F40C;
                continue;
            }
            0x52F40C => {
                fl_a = self.m.r32(ebp.wrapping_add(0x49C)); fl_b = 9;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x52F4E5; continue; }
                pc = 0x52F419;
                continue;
            }
            0x52F419 => {
                ebx = self.m.r32(eax.wrapping_add(0x726C));
                eax = self.m.r32(ebp.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0x22C));
                fl_a = eax; fl_b = 0xFFFFFFFF;
                if fl_a != fl_b { pc = 0x52F438; continue; }
                pc = 0x52F42B;
                continue;
            }
            0x52F42B => {
                self.m.w32(esp.wrapping_add(0x40), (1));
                pc = 0x52F4E5;
                continue;
            }
            0x52F438 => {
                fl_a = eax; fl_b = edx;
                if fl_a != fl_b { pc = 0x52F4DA; continue; }
                pc = 0x52F440;
                continue;
            }
            0x52F440 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x52F46C; continue; }
                pc = 0x52F446;
                continue;
            }
            0x52F446 => {
                ecx = ebp.wrapping_add(0x22C);
                pc = 0x52F450;
                continue;
            }
            0x52F450 => {
                self.m.w32(ecx, (0xFFFFFFFF));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(edx.wrapping_add(0x24));
                edx = (self.m.r8(edx) as u32);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52F450; continue; }
                pc = 0x52F46C;
                continue;
            }
            0x52F46C => {
                self.m.w32(ebp.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0x22C), (1));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                self.m.w8(ecx.wrapping_add(0xD9DD), ((ebx & 0xFF)) as u8);
                eax = self.m.r32(ebp.wrapping_add(0x488));
                edi = (((ebx & 0xFF) as u8 as i8 as i32) as u32);
                let addo = 0x4628;
                eax = eax.wrapping_add(0x4628);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52F499);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_522030(&mut r) { self.gen_bt.push(0x52F499); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52F3A0, 0x52F499);
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = ebx.wrapping_add(ebx.wrapping_mul(4));
                fl_c = ((edx as u64) >> (32 - 4)) as u32 & 1;
                edx = edx.wrapping_shl(4 & 31);
                fl_a = edx; fl_b = 0;
                eax = edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 5;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0x68E;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52F4BF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978f0(&mut r) { self.gen_bt.push(0x52F4BF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52F3A0, 0x52F4BF);
                ecx = self.m.r32(ebp.wrapping_add(0x294));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52F4D2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52acb0(&mut r) { self.gen_bt.push(0x52F4D2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52F3A0, 0x52F4D2);
                edi = self.m.r32(esp.wrapping_add(0x10));
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x52F4E5;
                continue;
            }
            0x52F4DA => {
                self.m.w32(ebp.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0x22C), (1));
                pc = 0x52F4E5;
                continue;
            }
            0x52F4E5 => {
                fl_a = self.m.r32(esp.wrapping_add(0x40)); fl_b = edx;
                self.m.w32(ebp.wrapping_add(0x270), (edx));
                if fl_a == fl_b { pc = 0x52F607; continue; }
                pc = 0x52F4F5;
                continue;
            }
            0x52F4F5 => {
                eax = self.m.r32(ebp.wrapping_add(0x49C));
                fl_a = eax; fl_b = 1;
                if fl_a != fl_b { pc = 0x52F568; continue; }
                pc = 0x52F500;
                continue;
            }
            0x52F500 => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 3;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x52F568; continue; }
                pc = 0x52F512;
                continue;
            }
            0x52F512 => {
                eax = self.m.r32(esp.wrapping_add(0x44));
                fl_a = self.m.r32(eax); fl_b = 0x5A7;
                if fl_a != fl_b { pc = 0x52F5AB; continue; }
                pc = 0x52F522;
                continue;
            }
            0x52F522 => {
                fl_a = edi; fl_b = 0x5A7;
                eax = 0x6644A0;
                if fl_a == fl_b { pc = 0x52F534; continue; }
                pc = 0x52F52F;
                continue;
            }
            0x52F52F => {
                eax = 0x665160;
                pc = 0x52F534;
                continue;
            }
            0x52F534 => {
                ecx = esp.wrapping_add(0x14);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x18), (eax));
                eax = 0xC;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x665168; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x28), (edx));
                self.m.w32(esp.wrapping_add(0x2C), (edi));
                self.m.w32(esp.wrapping_add(0x30), (edx));
                self.m.w32(esp.wrapping_add(0x34), (0x5A7));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52F563);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x52F563); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52F3A0, 0x52F563);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x52F5A5;
                continue;
            }
            0x52F568 => {
                ecx = self.m.r32(esp.wrapping_add(0x44));
                ecx = self.m.r32(ecx);
                fl_a = ecx; fl_b = self.m.r32(ebp.wrapping_add(0x264));
                if fl_a != fl_b { pc = 0x52F5AB; continue; }
                pc = 0x52F576;
                continue;
            }
            0x52F576 => {
                ecx = self.m.r32(esp.wrapping_add(0x44));
                ecx = self.m.r32(ecx.wrapping_add(4));
                fl_a = ecx; fl_b = self.m.r32(ebp.wrapping_add(0x268));
                if fl_a != fl_b { pc = 0x52F5AB; continue; }
                pc = 0x52F585;
                continue;
            }
            0x52F585 => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = self.m.r32(ecx.wrapping_add(0x7264)); fl_b = edx;
                if fl_a == fl_b { pc = 0x52F5AB; continue; }
                pc = 0x52F593;
                continue;
            }
            0x52F593 => {
                let addo = 0xFFFFFFF4;
                eax = eax.wrapping_add(0xFFFFFFF4);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 5;
                if fl_a >= fl_b { pc = 0x52F5AB; continue; }
                pc = 0x52F59B;
                continue;
            }
            0x52F59B => {
                eax = 0x6651AC;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52F5A5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_594220(&mut r) { self.gen_bt.push(0x52F5A5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52F3A0, 0x52F5A5);
                pc = 0x52F5A5;
                continue;
            }
            0x52F5A5 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x52F5ED; continue; }
                pc = 0x52F5A9;
                continue;
            }
            0x52F5A9 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x52F5AB;
                continue;
            }
            0x52F5AB => {
                eax = self.m.r32(esp.wrapping_add(0x44));
                ecx = self.m.r32(eax);
                fl_a = edi; fl_b = ecx;
                eax = 0x6644A0;
                if fl_a == fl_b { pc = 0x52F5BF; continue; }
                pc = 0x52F5BA;
                continue;
            }
            0x52F5BA => {
                eax = 0x665160;
                pc = 0x52F5BF;
                continue;
            }
            0x52F5BF => {
                self.m.w32(esp.wrapping_add(0x38), (ecx));
                ecx = esp.wrapping_add(0x28);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                eax = 0xC;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6651C8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x3C), (edx));
                self.m.w32(esp.wrapping_add(0x40), (edi));
                self.m.w32(esp.wrapping_add(0x44), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52F5EA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x52F5EA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52F3A0, 0x52F5EA);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x52F5ED;
                continue;
            }
            0x52F5ED => {
                ecx = self.m.r32(ebp.wrapping_add(0x298));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52F5FD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52acb0(&mut r) { self.gen_bt.push(0x52F5FD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52F3A0, 0x52F5FD);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x2C;
                esp = esp.wrapping_add(0x2C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52F607 => {
                esi = self.m.r32(esp.wrapping_add(0x44));
                ebx = self.m.r32(esi);
                fl_a = edi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x52F671; continue; }
                pc = 0x52F611;
                continue;
            }
            0x52F611 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x6651E8;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 5;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x665204; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52F62F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x52F62F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52F3A0, 0x52F62F);
                edx = self.m.r32(ebp.wrapping_add(0x488));
                esi = eax;
                eax = self.m.r32(edx.wrapping_add(0x24));
                let addo = 0x20;
                esp = esp.wrapping_add(0x20);
                fl_a = esp; fl_b = addo;
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x1D;
                if fl_a != fl_b { pc = 0x52F657; continue; }
                pc = 0x52F646;
                continue;
            }
            0x52F646 => {
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x52F657; continue; }
                pc = 0x52F64B;
                continue;
            }
            0x52F64B => {
                ecx = 0x66520C;
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52F657);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5942b0(&mut r) { self.gen_bt.push(0x52F657); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52F3A0, 0x52F657);
                pc = 0x52F657;
                continue;
            }
            0x52F657 => {
                eax = self.m.r32(ebp.wrapping_add(0x298));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52F667);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52acb0(&mut r) { self.gen_bt.push(0x52F667); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52F3A0, 0x52F667);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x2C;
                esp = esp.wrapping_add(0x2C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52F671 => {
                eax = self.m.r32(esi.wrapping_add(4));
                fl_a = self.m.r32(ebp.wrapping_add(0x268)); fl_b = eax;
                if fl_a == fl_b { pc = 0x52F738; continue; }
                pc = 0x52F680;
                continue;
            }
            0x52F680 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x26C)); fl_b = eax;
                if fl_a != fl_b { pc = 0x52F6E2; continue; }
                pc = 0x52F688;
                continue;
            }
            0x52F688 => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w8(ecx.wrapping_add(0x7E20), (1) as u8);
                edx = self.m.r32(ebp.wrapping_add(0x26C));
                eax = 0x665240;
                self.m.w32(ebp.wrapping_add(0x268), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52F6AB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_594220(&mut r) { self.gen_bt.push(0x52F6AB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52F3A0, 0x52F6AB);
                edi = eax;
                eax = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x725C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x52F6C8; continue; }
                pc = 0x52F6BC;
                continue;
            }
            0x52F6BC => {
                ecx = 0x66526C;
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52F6C8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5942b0(&mut r) { self.gen_bt.push(0x52F6C8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52F3A0, 0x52F6C8);
                pc = 0x52F6C8;
                continue;
            }
            0x52F6C8 => {
                ecx = self.m.r32(ebp.wrapping_add(0x298));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52F6D8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52acb0(&mut r) { self.gen_bt.push(0x52F6D8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52F3A0, 0x52F6D8);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x2C;
                esp = esp.wrapping_add(0x2C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52F6E2 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                fl_a = 0; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x665298; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52F6F2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x52F6F2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52F3A0, 0x52F6F2);
                edx = self.m.r32(ebp.wrapping_add(0x488));
                ebx = eax;
                eax = self.m.r32(edx.wrapping_add(0x24));
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x1D;
                if fl_a != fl_b { pc = 0x52F71E; continue; }
                pc = 0x52F709;
                continue;
            }
            0x52F709 => {
                fl_a = edi; fl_b = self.m.r32(esi);
                if fl_a == fl_b { pc = 0x52F71E; continue; }
                pc = 0x52F70D;
                continue;
            }
            0x52F70D => {
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x52F71E; continue; }
                pc = 0x52F712;
                continue;
            }
            0x52F712 => {
                ecx = 0x66520C;
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52F71E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5942b0(&mut r) { self.gen_bt.push(0x52F71E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52F3A0, 0x52F71E);
                pc = 0x52F71E;
                continue;
            }
            0x52F71E => {
                eax = self.m.r32(ebp.wrapping_add(0x298));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52F72E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52acb0(&mut r) { self.gen_bt.push(0x52F72E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52F3A0, 0x52F72E);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x2C;
                esp = esp.wrapping_add(0x2C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52F738 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x26C)); fl_b = eax;
                if fl_a == fl_b { pc = 0x52F760; continue; }
                pc = 0x52F740;
                continue;
            }
            0x52F740 => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(ecx.wrapping_add(0x7E20), (0xFF) as u8);
                edx = self.m.r32(ebp.wrapping_add(0x298));
                { let v = 0x6652B8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52F760);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52acb0(&mut r) { self.gen_bt.push(0x52F760); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52F3A0, 0x52F760);
                pc = 0x52F760;
                continue;
            }
            0x52F760 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x2C;
                esp = esp.wrapping_add(0x2C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x52f770 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_52f770(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x52F770, 0);
        let mut pc = 0x52F770u32;
        loop {
            match pc {
            0x52F770 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(edi.wrapping_add(0x488));
                fl_a = self.m.r32(ecx.wrapping_add(0x98AC)); fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x52F7F7; continue; }
                pc = 0x52F782;
                continue;
            }
            0x52F782 => {
                edx = self.m.r32(ecx.wrapping_add(0x24));
                ebx = (ebx & !0xFF) | (((self.m.r8(edx.wrapping_add(0xDB0C)) as u32)) & 0xFF);
                fl_a = (((ebx & 0xFF) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x52F7F7; continue; }
                pc = 0x52F78F;
                continue;
            }
            0x52F78F => {
                fl_a = self.m.r32(ecx.wrapping_add(0x725C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x52F7AA; continue; }
                pc = 0x52F798;
                continue;
            }
            0x52F798 => {
                eax = ecx;
                esi = self.m.r32(eax.wrapping_add(0x726C));
                fl_a = (((self.m.r8(esi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x7DBC)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x52F7F7; continue; }
                pc = 0x52F7AA;
                continue;
            }
            0x52F7AA => {
                fl_a = (((ebx & 0xFF) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x52F7F7; continue; }
                pc = 0x52F7AE;
                continue;
            }
            0x52F7AE => {
                fl_a = self.m.r32(edi.wrapping_add(0x49C)); fl_b = 0xD;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52F7F7; continue; }
                pc = 0x52F7B7;
                continue;
            }
            0x52F7B7 => {
                esi = (self.m.r8(edx) as u32);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x52F7E7; continue; }
                pc = 0x52F7C0;
                continue;
            }
            0x52F7C0 => {
                edx = ecx.wrapping_add(0x7DBC);
                ecx = edi.wrapping_add(0x128);
                pc = 0x52F7D0;
                continue;
            }
            0x52F7D0 => {
                fl_a = (((self.m.r8(edx) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x52F7DA; continue; }
                pc = 0x52F7D5;
                continue;
            }
            0x52F7D5 => {
                fl_a = self.m.r32(ecx); fl_b = 0;
                if fl_a == fl_b { pc = 0x52F7F1; continue; }
                pc = 0x52F7DA;
                continue;
            }
            0x52F7DA => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = esi;
                if fl_a < fl_b { pc = 0x52F7D0; continue; }
                pc = 0x52F7E7;
                continue;
            }
            0x52F7E7 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52F7ED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52f9c0(&mut r) { self.gen_bt.push(0x52F7ED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52F770, 0x52F7ED);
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
            0x52F7F1 => {
                eax = (eax & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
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
            0x52F7F7 => {
                esi = self.m.r32(esp);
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
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x52f800 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_52f800(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x52F800, 0);
        let mut pc = 0x52F800u32;
        loop {
            match pc {
            0x52D0A0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi.wrapping_add(0x3C));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax.wrapping_add(0x18), (ebx));
                self.m.w32(eax.wrapping_add(0x14), (ebx));
                self.m.w32(eax.wrapping_add(0x10), (ebx));
                self.m.w32(eax.wrapping_add(0xC), (ebx));
                self.m.w32(eax.wrapping_add(8), (ebx));
                eax = self.m.r32(esi.wrapping_add(0x488));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(eax.wrapping_add(0x7268));
                eax = self.m.r32(esi.wrapping_add(0x3C));
                ecx = ebx.wrapping_add(8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52D0D2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9330(&mut r) { self.gen_bt.push(0x52D0D2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52F800, 0x52D0D2);
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x52D0DF; continue; }
                pc = 0x52D0D6;
                continue;
            }
            0x52D0D6 => {
                self.m.w32(eax, (0x2B));
                self.m.w32(eax.wrapping_add(4), (edi));
                pc = 0x52D0DF;
                continue;
            }
            0x52D0DF => {
                eax = self.m.r32(esi.wrapping_add(0x3C));
                ecx = 4;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52D0EC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9330(&mut r) { self.gen_bt.push(0x52D0EC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52F800, 0x52D0EC);
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x52D0F6; continue; }
                pc = 0x52D0F0;
                continue;
            }
            0x52D0F0 => {
                self.m.w32(eax, (2));
                pc = 0x52D0F6;
                continue;
            }
            0x52D0F6 => {
                ecx = self.m.r32(esi.wrapping_add(0x3C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52D0FF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5307a0(&mut r) { self.gen_bt.push(0x52D0FF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52F800, 0x52D0FF);
                edx = self.m.r32(esi.wrapping_add(0x488));
                ebp = edi;
                ebp = ebp.wrapping_mul(0x51C);
                fl_a = self.m.r32(edx.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(0x4620)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x52D189; continue; }
                pc = 0x52D116;
                continue;
            }
            0x52D116 => {
                eax = self.m.r32(esi.wrapping_add(0x3C));
                edx = self.m.r32(eax.wrapping_add(8));
                ecx = self.m.r32(eax.wrapping_add(0xC));
                fl_a = edx; fl_b = ecx;
                edi = edx.wrapping_add(0xC);
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x52D12C; continue; }
                pc = 0x52D126;
                continue;
            }
            0x52D126 => {
                fl_a = edi; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x52D171; continue; }
                pc = 0x52D12A;
                continue;
            }
            0x52D12A => {
                pc = 0x52D138;
                continue;
            }
            0x52D12C => {
                fl_a = edi; fl_b = self.m.r32(eax.wrapping_add(4));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52D138; continue; }
                pc = 0x52D131;
                continue;
            }
            0x52D131 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = 0xC;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x52D171; continue; }
                pc = 0x52D138;
                continue;
            }
            0x52D138 => {
                ecx = self.m.r32(eax);
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                self.m.w32(ecx, (4));
                self.m.w32(ecx.wrapping_add(4), (ebx));
                edi = self.m.r32(eax.wrapping_add(0x10));
                fl_a = edi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x52D14F; continue; }
                pc = 0x52D14C;
                continue;
            }
            0x52D14C => {
                self.m.w32(edi.wrapping_add(4), (ecx));
                pc = 0x52D14F;
                continue;
            }
            0x52D14F => {
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = ebx;
                self.m.w32(eax.wrapping_add(0x10), (ecx));
                if fl_a != fl_b { pc = 0x52D15A; continue; }
                pc = 0x52D157;
                continue;
            }
            0x52D157 => {
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                pc = 0x52D15A;
                continue;
            }
            0x52D15A => {
                let addo = 1;
                { let v = (self.m.r32(eax.wrapping_add(0x18)).wrapping_add(1)); self.m.w32(eax.wrapping_add(0x18), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x18)); fl_b = addo;
                let addo = 0xC;
                edx = edx.wrapping_add(0xC);
                fl_a = edx; fl_b = addo;
                self.m.w32(eax.wrapping_add(8), (edx));
                eax = ecx.wrapping_add(8);
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x52D171; continue; }
                pc = 0x52D16B;
                continue;
            }
            0x52D16B => {
                self.m.w32(eax, (2));
                pc = 0x52D171;
                continue;
            }
            0x52D171 => {
                eax = self.m.r32(esi.wrapping_add(0x3C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52D17A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5307a0(&mut r) { self.gen_bt.push(0x52D17A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52F800, 0x52D17A);
                ecx = self.m.r32(esi.wrapping_add(0x488));
                fl_a = self.m.r32(ecx.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(0x4620)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x52D116; continue; }
                pc = 0x52D189;
                continue;
            }
            0x52D189 => {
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
            0x52F800 => {
                fl_a = esp; fl_b = 0x414;
                esp = esp.wrapping_sub(0x414);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x98AC)); fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x52F99F; continue; }
                pc = 0x52F81D;
                continue;
            }
            0x52F81D => {
                fl_a = self.m.r32(eax.wrapping_add(0x5CC)); fl_b = 0;
                edi = 0xD;
                if fl_a != fl_b { pc = 0x52F88E; continue; }
                pc = 0x52F82B;
                continue;
            }
            0x52F82B => {
                eax = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xDB0C)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x52F83F; continue; }
                pc = 0x52F837;
                continue;
            }
            0x52F837 => {
                fl_a = self.m.r32(esi.wrapping_add(0x49C)); fl_b = edi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x52F88E; continue; }
                pc = 0x52F83F;
                continue;
            }
            0x52F83F => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x491)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                eax = self.m.r32(esi.wrapping_add(0x274));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                self.m.w32(esi.wrapping_add(0x268), (eax));
                if fl_a == fl_b { pc = 0x52F872; continue; }
                pc = 0x52F858;
                continue;
            }
            0x52F858 => {
                eax = self.m.r32(esi.wrapping_add(0x50));
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 9; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 4;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52F86C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x52F86C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52F800, 0x52F86C);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52F872);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52e5a0(&mut r) { self.gen_bt.push(0x52F872); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52F800, 0x52F872);
                pc = 0x52F872;
                continue;
            }
            0x52F872 => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x52F88E; continue; }
                pc = 0x52F87B;
                continue;
            }
            0x52F87B => {
                fl_a = self.m.r32(esi.wrapping_add(0x49C)); fl_b = 9;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52F88E; continue; }
                pc = 0x52F884;
                continue;
            }
            0x52F884 => {
                self.m.w32(esi.wrapping_add(0x270), (0xFFFFFFFF));
                pc = 0x52F88E;
                continue;
            }
            0x52F88E => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                edx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(0xDB0C)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x52F8C8; continue; }
                pc = 0x52F8A0;
                continue;
            }
            0x52F8A0 => {
                fl_a = self.m.r32(eax.wrapping_add(0x725C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x52F8C8; continue; }
                pc = 0x52F8A9;
                continue;
            }
            0x52F8A9 => {
                ecx = self.m.r32(eax.wrapping_add(0x726C));
                fl_a = (((self.m.r8(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x7DBC)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x52F8C8; continue; }
                pc = 0x52F8B9;
                continue;
            }
            0x52F8B9 => {
                eax = esi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x414;
                esp = esp.wrapping_add(0x414);
                fl_a = esp; fl_b = addo;
                pc = 0x52D0A0;
                continue;
            }
            0x52F8C8 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52F8CF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5305e0(&mut r) { self.gen_bt.push(0x52F8CF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52F800, 0x52F8CF);
                edx = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(edx.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xDB0C)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x52F98D; continue; }
                pc = 0x52F8E5;
                continue;
            }
            0x52F8E5 => {
                fl_a = self.m.r32(esi.wrapping_add(0x49C)); fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52F98D; continue; }
                pc = 0x52F8F1;
                continue;
            }
            0x52F8F1 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = (((eax & 0xFF)) & 0xFF);
                if fl_a <= fl_b { pc = 0x52F926; continue; }
                pc = 0x52F8F7;
                continue;
            }
            0x52F8F7 => {
                let addo = 0x7DBC;
                edx = edx.wrapping_add(0x7DBC);
                fl_a = edx; fl_b = addo;
                ecx = esi.wrapping_add(0x128);
                pc = 0x52F903;
                continue;
            }
            0x52F903 => {
                fl_a = (((self.m.r8(edx) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x52F90D; continue; }
                pc = 0x52F908;
                continue;
            }
            0x52F908 => {
                fl_a = self.m.r32(ecx); fl_b = 0;
                if fl_a == fl_b { pc = 0x52F93F; continue; }
                pc = 0x52F90D;
                continue;
            }
            0x52F90D => {
                edi = self.m.r32(esi.wrapping_add(0x488));
                edi = self.m.r32(edi.wrapping_add(0x24));
                edi = (self.m.r8(edi) as u32);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = edi;
                if fl_a < fl_b { pc = 0x52F903; continue; }
                pc = 0x52F926;
                continue;
            }
            0x52F926 => {
                edx = self.m.r32(esi.wrapping_add(0x40));
                fl_a = self.m.r32(edx.wrapping_add(0x18)); fl_b = 0;
                if fl_a != fl_b { pc = 0x52F983; continue; }
                pc = 0x52F92F;
                continue;
            }
            0x52F92F => {
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0x278)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0x278), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x278)); fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x414;
                esp = esp.wrapping_add(0x414);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52F93F => {
                edi = self.m.r32(esi.wrapping_add(0x40));
                edx = esp.wrapping_add(0x10);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x10);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x10);
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52F957);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5410b0(&mut r) { self.gen_bt.push(0x52F957); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52F800, 0x52F957);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52F9B2; continue; }
                pc = 0x52F95B;
                continue;
            }
            0x52F95B => {
                fl_a = self.m.r32(esp.wrapping_add(0xC)); fl_b = 0x16;
                if fl_a != fl_b { pc = 0x52F9B2; continue; }
                pc = 0x52F962;
                continue;
            }
            0x52F962 => {
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52F969);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fa820(&mut r) { self.gen_bt.push(0x52F969); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52F800, 0x52F969);
                ecx = self.m.r32(esp.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x16; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x1C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52F97A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_530f80(&mut r) { self.gen_bt.push(0x52F97A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52F800, 0x52F97A);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x414;
                esp = esp.wrapping_add(0x414);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52F983 => {
                self.m.w32(esi.wrapping_add(0x278), (0));
                pc = 0x52F98D;
                continue;
            }
            0x52F98D => {
                eax = self.m.r32(esi.wrapping_add(0x40));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52F996);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5307a0(&mut r) { self.gen_bt.push(0x52F996); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52F800, 0x52F996);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x414;
                esp = esp.wrapping_add(0x414);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52F99F => {
                ecx = self.m.r32(esi.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0xE0), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52F9B2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5307a0(&mut r) { self.gen_bt.push(0x52F9B2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52F800, 0x52F9B2);
                pc = 0x52F9B2;
                continue;
            }
            0x52F9B2 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x414;
                esp = esp.wrapping_add(0x414);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x52f9c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_52f9c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x52F9C0, 0);
        let mut pc = 0x52F9C0u32;
        loop {
            match pc {
            0x52F9C0 => {
                fl_a = esp; fl_b = 0x74;
                esp = esp.wrapping_sub(0x74);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x80));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                { let v = 0x30; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x24);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebp.wrapping_add(0x128);
                ecx = 0xD;
                edi = esp.wrapping_add(0x58);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                self.m.w32(esp.wrapping_add(0x28), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52F9F2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x52F9F2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52F9C0, 0x52F9F2);
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(edx) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a <= fl_b { pc = 0x52FBAF; continue; }
                pc = 0x52FA08;
                continue;
            }
            0x52FA08 => {
                edi = ebp.wrapping_add(0x54);
                pc = 0x52FA10;
                continue;
            }
            0x52FA10 => {
                ecx = self.m.r32(edi);
                fl_a = ecx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x52FB95; continue; }
                pc = 0x52FA1A;
                continue;
            }
            0x52FA1A => {
                edx = self.m.r32(ecx.wrapping_add(0x14));
                ebp = self.m.r32(ecx.wrapping_add(0xC));
                ecx = self.m.r32(ecx.wrapping_add(0x18));
                self.m.w32(esp.wrapping_add(0x14), (edx));
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                pc = 0x52FA2B;
                continue;
            }
            0x52FA2B => {
                ecx = self.m.r32(edi);
                fl_a = self.m.r32(ecx.wrapping_add(0x14)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x52FAD0; continue; }
                pc = 0x52FA36;
                continue;
            }
            0x52FA36 => {
                edx = self.m.r32(ecx.wrapping_add(0x14));
                esi = self.m.r32(edx);
                let addo = 8;
                edx = edx.wrapping_add(8);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x52FA8D; continue; }
                pc = 0x52FA42;
                continue;
            }
            0x52FA42 => {
                fl_a = esi; fl_b = 0x40C;
                if fl_a > fl_b { pc = 0x52FA8D; continue; }
                pc = 0x52FA4A;
                continue;
            }
            0x52FA4A => {
                edx = self.m.r32(edx);
                let addo = 0xFFFFFFFA;
                edx = edx.wrapping_add(0xFFFFFFFA);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = 0x6E;
                if fl_a > fl_b { pc = 0x52FA8D; continue; }
                pc = 0x52FA54;
                continue;
            }
            0x52FA54 => {
                edx = (self.m.r8(edx.wrapping_add(0x52FC20)) as u32);
                pc = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x52FC18));
                continue;
            }
            0x52FA62 => {
                edx = self.m.r32(ecx.wrapping_add(0x14));
                fl_a = edx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x52FA2B; continue; }
                pc = 0x52FA69;
                continue;
            }
            0x52FA69 => {
                edx = self.m.r32(edx.wrapping_add(4));
                fl_a = edx; fl_b = ebx;
                self.m.w32(ecx.wrapping_add(0x14), (edx));
                if fl_a != fl_b { pc = 0x52FA82; continue; }
                pc = 0x52FA73;
                continue;
            }
            0x52FA73 => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(ecx.wrapping_add(0x18)).wrapping_add(0xFFFFFFFF)); self.m.w32(ecx.wrapping_add(0x18), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x18)); fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x10), (ebx));
                self.m.w32(ecx.wrapping_add(0xC), (ebx));
                self.m.w32(ecx.wrapping_add(8), (ebx));
                pc = 0x52FA2B;
                continue;
            }
            0x52FA82 => {
                fl_a = edx; fl_b = self.m.r32(ecx);
                edx = edx.wrapping_sub(self.m.r32(ecx));
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(ecx.wrapping_add(0x18)).wrapping_add(0xFFFFFFFF)); self.m.w32(ecx.wrapping_add(0x18), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x18)); fl_b = addo;
                self.m.w32(ecx.wrapping_add(0xC), (edx));
                pc = 0x52FA2B;
                continue;
            }
            0x52FA8D => {
                fl_a = self.m.r32(ecx.wrapping_add(0x14)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x52FAD0; continue; }
                pc = 0x52FA92;
                continue;
            }
            0x52FA92 => {
                edx = self.m.r32(ecx.wrapping_add(0x14));
                esi = self.m.r32(edx);
                let addo = 8;
                edx = edx.wrapping_add(8);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x52FAD0; continue; }
                pc = 0x52FA9E;
                continue;
            }
            0x52FA9E => {
                fl_a = esi; fl_b = 0x40C;
                if fl_a > fl_b { pc = 0x52FAD0; continue; }
                pc = 0x52FAA6;
                continue;
            }
            0x52FAA6 => {
                fl_a = self.m.r32(edx); fl_b = 0xA;
                if fl_a != fl_b { pc = 0x52FAD0; continue; }
                pc = 0x52FAAB;
                continue;
            }
            0x52FAAB => {
                edx = self.m.r32(ecx.wrapping_add(0x14));
                fl_a = edx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x52FAD0; continue; }
                pc = 0x52FAB2;
                continue;
            }
            0x52FAB2 => {
                edx = self.m.r32(edx.wrapping_add(4));
                fl_a = edx; fl_b = ebx;
                self.m.w32(ecx.wrapping_add(0x14), (edx));
                if fl_a != fl_b { pc = 0x52FAC7; continue; }
                pc = 0x52FABC;
                continue;
            }
            0x52FABC => {
                self.m.w32(ecx.wrapping_add(0x10), (ebx));
                self.m.w32(ecx.wrapping_add(0xC), (ebx));
                self.m.w32(ecx.wrapping_add(8), (ebx));
                pc = 0x52FACC;
                continue;
            }
            0x52FAC7 => {
                fl_a = edx; fl_b = self.m.r32(ecx);
                edx = edx.wrapping_sub(self.m.r32(ecx));
                self.m.w32(ecx.wrapping_add(0xC), (edx));
                pc = 0x52FACC;
                continue;
            }
            0x52FACC => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(ecx.wrapping_add(0x18)).wrapping_add(0xFFFFFFFF)); self.m.w32(ecx.wrapping_add(0x18), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x18)); fl_b = addo;
                pc = 0x52FAD0;
                continue;
            }
            0x52FAD0 => {
                ecx = self.m.r32(edi);
                fl_a = self.m.r32(ecx.wrapping_add(0x14)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x52FB2B; continue; }
                pc = 0x52FAD7;
                continue;
            }
            0x52FAD7 => {
                edx = self.m.r32(ecx.wrapping_add(0x14));
                esi = self.m.r32(edx);
                let addo = 8;
                edx = edx.wrapping_add(8);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x52FB2B; continue; }
                pc = 0x52FAE3;
                continue;
            }
            0x52FAE3 => {
                fl_a = esi; fl_b = 0x40C;
                if fl_a > fl_b { pc = 0x52FB2B; continue; }
                pc = 0x52FAEB;
                continue;
            }
            0x52FAEB => {
                fl_a = self.m.r32(edx); fl_b = 9;
                if fl_a != fl_b { pc = 0x52FB2B; continue; }
                pc = 0x52FAF0;
                continue;
            }
            0x52FAF0 => {
                edx = self.m.r32(ecx.wrapping_add(0x14));
                fl_a = edx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x52FB21; continue; }
                pc = 0x52FAF7;
                continue;
            }
            0x52FAF7 => {
                edx = self.m.r32(edx.wrapping_add(4));
                fl_a = edx; fl_b = ebx;
                self.m.w32(ecx.wrapping_add(0x14), (edx));
                if fl_a != fl_b { pc = 0x52FB18; continue; }
                pc = 0x52FB01;
                continue;
            }
            0x52FB01 => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(ecx.wrapping_add(0x18)).wrapping_add(0xFFFFFFFF)); self.m.w32(ecx.wrapping_add(0x18), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x18)); fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x10), (ebx));
                self.m.w32(ecx.wrapping_add(0xC), (ebx));
                self.m.w32(ecx.wrapping_add(8), (ebx));
                self.m.w32(esp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x50), (1));
                pc = 0x52FAD0;
                continue;
            }
            0x52FB18 => {
                fl_a = edx; fl_b = self.m.r32(ecx);
                edx = edx.wrapping_sub(self.m.r32(ecx));
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(ecx.wrapping_add(0x18)).wrapping_add(0xFFFFFFFF)); self.m.w32(ecx.wrapping_add(0x18), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x18)); fl_b = addo;
                self.m.w32(ecx.wrapping_add(0xC), (edx));
                pc = 0x52FB21;
                continue;
            }
            0x52FB21 => {
                self.m.w32(esp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x50), (1));
                pc = 0x52FAD0;
                continue;
            }
            0x52FB2B => {
                ecx = self.m.r32(edi);
                fl_a = self.m.r32(ecx.wrapping_add(0x14)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x52FB76; continue; }
                pc = 0x52FB32;
                continue;
            }
            0x52FB32 => {
                edx = self.m.r32(ecx.wrapping_add(0x14));
                esi = self.m.r32(edx);
                let addo = 8;
                edx = edx.wrapping_add(8);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x52FB76; continue; }
                pc = 0x52FB3E;
                continue;
            }
            0x52FB3E => {
                fl_a = esi; fl_b = 0x40C;
                if fl_a > fl_b { pc = 0x52FB76; continue; }
                pc = 0x52FB46;
                continue;
            }
            0x52FB46 => {
                fl_a = self.m.r32(edx); fl_b = 0xF;
                if fl_a != fl_b { pc = 0x52FB76; continue; }
                pc = 0x52FB4B;
                continue;
            }
            0x52FB4B => {
                edx = self.m.r32(ecx.wrapping_add(0x14));
                fl_a = edx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x52FB2B; continue; }
                pc = 0x52FB52;
                continue;
            }
            0x52FB52 => {
                edx = self.m.r32(edx.wrapping_add(4));
                fl_a = edx; fl_b = ebx;
                self.m.w32(ecx.wrapping_add(0x14), (edx));
                if fl_a != fl_b { pc = 0x52FB6B; continue; }
                pc = 0x52FB5C;
                continue;
            }
            0x52FB5C => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(ecx.wrapping_add(0x18)).wrapping_add(0xFFFFFFFF)); self.m.w32(ecx.wrapping_add(0x18), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x18)); fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x10), (ebx));
                self.m.w32(ecx.wrapping_add(0xC), (ebx));
                self.m.w32(ecx.wrapping_add(8), (ebx));
                pc = 0x52FB2B;
                continue;
            }
            0x52FB6B => {
                fl_a = edx; fl_b = self.m.r32(ecx);
                edx = edx.wrapping_sub(self.m.r32(ecx));
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(ecx.wrapping_add(0x18)).wrapping_add(0xFFFFFFFF)); self.m.w32(ecx.wrapping_add(0x18), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x18)); fl_b = addo;
                self.m.w32(ecx.wrapping_add(0xC), (edx));
                pc = 0x52FB2B;
                continue;
            }
            0x52FB76 => {
                edx = self.m.r32(ecx.wrapping_add(0x18));
                self.m.w32(esp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x1C), (edx));
                edx = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(ecx.wrapping_add(0x14), (edx));
                edx = self.m.r32(esp.wrapping_add(0x18));
                self.m.w32(ecx.wrapping_add(0xC), (ebp));
                ebp = self.m.r32(esp.wrapping_add(0x88));
                self.m.w32(ecx.wrapping_add(0x18), (edx));
                pc = 0x52FB95;
                continue;
            }
            0x52FB95 => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                ecx = (self.m.r8(edx) as u32);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52FA10; continue; }
                pc = 0x52FBAF;
                continue;
            }
            0x52FBAF => {
                edi = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(edi.wrapping_add(0x24));
                edx = (self.m.r8(edx) as u32);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx; fl_b = ebx;
                if fl_a <= fl_b { pc = 0x52FBDB; continue; }
                pc = 0x52FBC1;
                continue;
            }
            0x52FBC1 => {
                esi = edi.wrapping_add(0x7DBC);
                pc = 0x52FBC7;
                continue;
            }
            0x52FBC7 => {
                fl_a = (((self.m.r8(esi) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x52FBD1; continue; }
                pc = 0x52FBCB;
                continue;
            }
            0x52FBCB => {
                fl_a = self.m.r32(esp.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x50)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x52FBEF; continue; }
                pc = 0x52FBD1;
                continue;
            }
            0x52FBD1 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = ecx; fl_b = edx;
                if fl_a < fl_b { pc = 0x52FBC7; continue; }
                pc = 0x52FBDB;
                continue;
            }
            0x52FBDB => {
                fl_a = self.m.r32(edi.wrapping_add(0x725C)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x52FBFB; continue; }
                pc = 0x52FBE3;
                continue;
            }
            0x52FBE3 => {
                eax = (eax & !0xFF) | ((1) & 0xFF);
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
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52FBEF => {
                eax = (eax & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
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
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52FBFB => {
                eax = self.m.r32(edi.wrapping_add(0x726C));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x18)); fl_b = ebx;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = (ecx & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | (((ecx & 0xFF)) & 0xFF);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x74;
                esp = esp.wrapping_add(0x74);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x52fc90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_52fc90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x52FC90, 0);
        let mut pc = 0x52FC90u32;
        loop {
            match pc {
            0x52FC90 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x613441; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x41C;
                esp = esp.wrapping_sub(0x41C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x434));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(edx) as u32)) & 0xFF); fl_b = (((eax & 0xFF)) & 0xFF);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x14), (eax));
                if fl_a <= fl_b { pc = 0x5303D7; continue; }
                pc = 0x52FCCD;
                continue;
            }
            0x52FCCD => {
                fl_a = self.m.r32(ebp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x54)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5303BC; continue; }
                pc = 0x52FCD8;
                continue;
            }
            0x52FCD8 => {
                ebx = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x52FCDC;
                continue;
            }
            0x52FCDC => {
                esi = self.m.r32(ebp.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0x54));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = edx;
                if fl_a == fl_b { pc = 0x5301D0; continue; }
                pc = 0x52FCEB;
                continue;
            }
            0x52FCEB => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                ecx = self.m.r32(eax);
                edi = eax.wrapping_add(8);
                fl_a = edi; fl_b = edx;
                if fl_a == fl_b { pc = 0x530158; continue; }
                pc = 0x52FCFB;
                continue;
            }
            0x52FCFB => {
                fl_a = ecx; fl_b = 0x40C;
                if fl_a > fl_b { pc = 0x530158; continue; }
                pc = 0x52FD07;
                continue;
            }
            0x52FD07 => {
                fl_a = ecx; fl_b = 4;
                ecx = ecx.wrapping_sub(4);
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                if fl_a == fl_b { pc = 0x52FD26; continue; }
                pc = 0x52FD10;
                continue;
            }
            0x52FD10 => {
                eax = ecx;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi.wrapping_add(4);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x24);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52FD21);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x52FD21); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52FC90, 0x52FD21);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x52FD26;
                continue;
            }
            0x52FD26 => {
                eax = self.m.r32(edi);
                ecx = 0xD;
                fl_a = eax; fl_b = ecx;
                if fl_a != fl_b { pc = 0x52FE43; continue; }
                pc = 0x52FD35;
                continue;
            }
            0x52FD35 => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                fl_a = eax; fl_b = edx;
                if fl_a == fl_b { pc = 0x52FD5A; continue; }
                pc = 0x52FD3C;
                continue;
            }
            0x52FD3C => {
                eax = self.m.r32(eax.wrapping_add(4));
                fl_a = eax; fl_b = edx;
                self.m.w32(esi.wrapping_add(0x14), (eax));
                if fl_a != fl_b { pc = 0x52FD51; continue; }
                pc = 0x52FD46;
                continue;
            }
            0x52FD46 => {
                self.m.w32(esi.wrapping_add(0x10), (edx));
                self.m.w32(esi.wrapping_add(0xC), (edx));
                self.m.w32(esi.wrapping_add(8), (edx));
                pc = 0x52FD56;
                continue;
            }
            0x52FD51 => {
                fl_a = eax; fl_b = self.m.r32(esi);
                eax = eax.wrapping_sub(self.m.r32(esi));
                self.m.w32(esi.wrapping_add(0xC), (eax));
                pc = 0x52FD56;
                continue;
            }
            0x52FD56 => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(esi.wrapping_add(0x18)).wrapping_add(0xFFFFFFFF)); self.m.w32(esi.wrapping_add(0x18), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x18)); fl_b = addo;
                pc = 0x52FD5A;
                continue;
            }
            0x52FD5A => {
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x52FD75; continue; }
                pc = 0x52FD60;
                continue;
            }
            0x52FD60 => {
                eax = self.m.r32(esp.wrapping_add(0x20));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x20));
                ecx = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52FD70);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52e000(&mut r) { self.gen_bt.push(0x52FD70); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52FC90, 0x52FD70);
                pc = 0x52FCDC;
                continue;
            }
            0x52FD75 => {
                fl_a = ebx; fl_b = edx;
                if fl_a != fl_b { pc = 0x52FCDC; continue; }
                pc = 0x52FD7D;
                continue;
            }
            0x52FD7D => {
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = ecx;
                if fl_a >= fl_b { pc = 0x52FCDC; continue; }
                pc = 0x52FD87;
                continue;
            }
            0x52FD87 => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = self.m.r32(ebp.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x54)); fl_b = edx;
                if fl_a != fl_b { pc = 0x52FE16; continue; }
                pc = 0x52FD95;
                continue;
            }
            0x52FD95 => {
                { let v = 0x3C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52FD9C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x52FD9C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52FC90, 0x52FD9C);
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
                self.m.w32(esp.wrapping_add(0x18), (esi));
                fl_a = esi; fl_b = eax;
                self.m.w32(esp.wrapping_add(0x434), (eax));
                if fl_a == fl_b { pc = 0x52FE01; continue; }
                pc = 0x52FDC6;
                continue;
            }
            0x52FDC6 => {
                { let v = 0x4020; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(4), (0x4000));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52FDD7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x52FDD7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52FC90, 0x52FDD7);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x4000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52FDE9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x52FDE9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52FC90, 0x52FDE9);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esi, (edi));
                self.m.w32(esi.wrapping_add(0x18), (eax));
                self.m.w32(esi.wrapping_add(0x14), (eax));
                self.m.w32(esi.wrapping_add(0x10), (eax));
                self.m.w32(esi.wrapping_add(0xC), (eax));
                self.m.w32(esi.wrapping_add(8), (eax));
                pc = 0x52FE03;
                continue;
            }
            0x52FE01 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x52FE03;
                continue;
            }
            0x52FE03 => {
                self.m.w32(esp.wrapping_add(0x434), (0xFFFFFFFF));
                edx = self.m.r32(esp.wrapping_add(0x1C));
                self.m.w32(ebp.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x54), (esi));
                pc = 0x52FE16;
                continue;
            }
            0x52FE16 => {
                esi = self.m.r32(esp.wrapping_add(0x10));
                eax = self.m.r32(esp.wrapping_add(0x1C));
                eax = self.m.r32(ebp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x54));
                let addo = 3;
                esi = esi.wrapping_add(3);
                fl_a = esi; fl_b = addo;
                esi = esi & 0xFFFFFFFC;
                fl_a = esi; fl_b = 0;
                ecx = esi.wrapping_add(4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52FE30);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9330(&mut r) { self.gen_bt.push(0x52FE30); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52FC90, 0x52FE30);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52FCDC; continue; }
                pc = 0x52FE38;
                continue;
            }
            0x52FE38 => {
                self.m.w32(eax, (0xD));
                pc = 0x530013;
                continue;
            }
            0x52FE43 => {
                fl_a = eax; fl_b = 0x6D;
                if fl_a != fl_b { pc = 0x52FF2B; continue; }
                pc = 0x52FE4C;
                continue;
            }
            0x52FE4C => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                fl_a = eax; fl_b = edx;
                if fl_a == fl_b { pc = 0x52FE71; continue; }
                pc = 0x52FE53;
                continue;
            }
            0x52FE53 => {
                eax = self.m.r32(eax.wrapping_add(4));
                fl_a = eax; fl_b = edx;
                self.m.w32(esi.wrapping_add(0x14), (eax));
                if fl_a != fl_b { pc = 0x52FE68; continue; }
                pc = 0x52FE5D;
                continue;
            }
            0x52FE5D => {
                self.m.w32(esi.wrapping_add(0x10), (edx));
                self.m.w32(esi.wrapping_add(0xC), (edx));
                self.m.w32(esi.wrapping_add(8), (edx));
                pc = 0x52FE6D;
                continue;
            }
            0x52FE68 => {
                fl_a = eax; fl_b = self.m.r32(esi);
                eax = eax.wrapping_sub(self.m.r32(esi));
                self.m.w32(esi.wrapping_add(0xC), (eax));
                pc = 0x52FE6D;
                continue;
            }
            0x52FE6D => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(esi.wrapping_add(0x18)).wrapping_add(0xFFFFFFFF)); self.m.w32(esi.wrapping_add(0x18), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x18)); fl_b = addo;
                pc = 0x52FE71;
                continue;
            }
            0x52FE71 => {
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x52FE8C; continue; }
                pc = 0x52FE77;
                continue;
            }
            0x52FE77 => {
                edx = self.m.r32(esp.wrapping_add(0x20));
                eax = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52FE87);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52e180(&mut r) { self.gen_bt.push(0x52FE87); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52FC90, 0x52FE87);
                pc = 0x52FCDC;
                continue;
            }
            0x52FE8C => {
                fl_a = ebx; fl_b = edx;
                if fl_a != fl_b { pc = 0x52FCDC; continue; }
                pc = 0x52FE94;
                continue;
            }
            0x52FE94 => {
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = ecx;
                if fl_a >= fl_b { pc = 0x52FCDC; continue; }
                pc = 0x52FE9E;
                continue;
            }
            0x52FE9E => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = self.m.r32(ebp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x54)); fl_b = edx;
                if fl_a != fl_b { pc = 0x52FEFE; continue; }
                pc = 0x52FEA8;
                continue;
            }
            0x52FEA8 => {
                { let v = 0x3C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52FEAF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x52FEAF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52FC90, 0x52FEAF);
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
                self.m.w32(esp.wrapping_add(0x18), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x434), (1));
                if fl_a == 0 { pc = 0x52FEE9; continue; }
                pc = 0x52FEDD;
                continue;
            }
            0x52FEDD => {
                eax = 0x4000;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52FEE7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541060(&mut r) { self.gen_bt.push(0x52FEE7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52FC90, 0x52FEE7);
                pc = 0x52FEEB;
                continue;
            }
            0x52FEE9 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x52FEEB;
                continue;
            }
            0x52FEEB => {
                self.m.w32(esp.wrapping_add(0x434), (0xFFFFFFFF));
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                self.m.w32(ebp.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x54), (eax));
                pc = 0x52FEFE;
                continue;
            }
            0x52FEFE => {
                esi = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(esp.wrapping_add(0x1C));
                eax = self.m.r32(ebp.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x54));
                let addo = 3;
                esi = esi.wrapping_add(3);
                fl_a = esi; fl_b = addo;
                esi = esi & 0xFFFFFFFC;
                fl_a = esi; fl_b = 0;
                ecx = esi.wrapping_add(4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52FF18);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9330(&mut r) { self.gen_bt.push(0x52FF18); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52FC90, 0x52FF18);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52FCDC; continue; }
                pc = 0x52FF20;
                continue;
            }
            0x52FF20 => {
                self.m.w32(eax, (0x6D));
                pc = 0x530013;
                continue;
            }
            0x52FF2B => {
                fl_a = eax; fl_b = 0x70;
                if fl_a != fl_b { pc = 0x530032; continue; }
                pc = 0x52FF34;
                continue;
            }
            0x52FF34 => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                fl_a = eax; fl_b = edx;
                if fl_a == fl_b { pc = 0x52FF59; continue; }
                pc = 0x52FF3B;
                continue;
            }
            0x52FF3B => {
                eax = self.m.r32(eax.wrapping_add(4));
                fl_a = eax; fl_b = edx;
                self.m.w32(esi.wrapping_add(0x14), (eax));
                if fl_a != fl_b { pc = 0x52FF50; continue; }
                pc = 0x52FF45;
                continue;
            }
            0x52FF45 => {
                self.m.w32(esi.wrapping_add(0x10), (edx));
                self.m.w32(esi.wrapping_add(0xC), (edx));
                self.m.w32(esi.wrapping_add(8), (edx));
                pc = 0x52FF55;
                continue;
            }
            0x52FF50 => {
                fl_a = eax; fl_b = self.m.r32(esi);
                eax = eax.wrapping_sub(self.m.r32(esi));
                self.m.w32(esi.wrapping_add(0xC), (eax));
                pc = 0x52FF55;
                continue;
            }
            0x52FF55 => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(esi.wrapping_add(0x18)).wrapping_add(0xFFFFFFFF)); self.m.w32(esi.wrapping_add(0x18), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x18)); fl_b = addo;
                pc = 0x52FF59;
                continue;
            }
            0x52FF59 => {
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x52FF79; continue; }
                pc = 0x52FF5F;
                continue;
            }
            0x52FF5F => {
                eax = self.m.r32(esp.wrapping_add(0x20));
                edi = self.m.r32(esp.wrapping_add(0x1C));
                edx = esp.wrapping_add(0x24);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52FF74);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52e410(&mut r) { self.gen_bt.push(0x52FF74); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52FC90, 0x52FF74);
                pc = 0x52FCDC;
                continue;
            }
            0x52FF79 => {
                fl_a = ebx; fl_b = edx;
                if fl_a != fl_b { pc = 0x52FCDC; continue; }
                pc = 0x52FF81;
                continue;
            }
            0x52FF81 => {
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = ecx;
                if fl_a >= fl_b { pc = 0x52FCDC; continue; }
                pc = 0x52FF8B;
                continue;
            }
            0x52FF8B => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = self.m.r32(ebp.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x54)); fl_b = edx;
                if fl_a != fl_b { pc = 0x52FFEB; continue; }
                pc = 0x52FF95;
                continue;
            }
            0x52FF95 => {
                { let v = 0x3C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52FF9C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x52FF9C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52FC90, 0x52FF9C);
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
                self.m.w32(esp.wrapping_add(0x18), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x434), (2));
                if fl_a == 0 { pc = 0x52FFD6; continue; }
                pc = 0x52FFCA;
                continue;
            }
            0x52FFCA => {
                eax = 0x4000;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52FFD4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541060(&mut r) { self.gen_bt.push(0x52FFD4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52FC90, 0x52FFD4);
                pc = 0x52FFD8;
                continue;
            }
            0x52FFD6 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x52FFD8;
                continue;
            }
            0x52FFD8 => {
                self.m.w32(esp.wrapping_add(0x434), (0xFFFFFFFF));
                edx = self.m.r32(esp.wrapping_add(0x1C));
                self.m.w32(ebp.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x54), (eax));
                pc = 0x52FFEB;
                continue;
            }
            0x52FFEB => {
                esi = self.m.r32(esp.wrapping_add(0x10));
                eax = self.m.r32(esp.wrapping_add(0x1C));
                eax = self.m.r32(ebp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x54));
                let addo = 3;
                esi = esi.wrapping_add(3);
                fl_a = esi; fl_b = addo;
                esi = esi & 0xFFFFFFFC;
                fl_a = esi; fl_b = 0;
                ecx = esi.wrapping_add(4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x530005);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9330(&mut r) { self.gen_bt.push(0x530005); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52FC90, 0x530005);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52FCDC; continue; }
                pc = 0x53000D;
                continue;
            }
            0x53000D => {
                self.m.w32(eax, (0x70));
                pc = 0x530013;
                continue;
            }
            0x530013 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x52FCDC; continue; }
                pc = 0x53001B;
                continue;
            }
            0x53001B => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x20);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53002A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x53002A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52FC90, 0x53002A);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x52FCDC;
                continue;
            }
            0x530032 => {
                fl_a = eax; fl_b = 6;
                if fl_a != fl_b { pc = 0x530079; continue; }
                pc = 0x530037;
                continue;
            }
            0x530037 => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                fl_a = eax; fl_b = edx;
                if fl_a == fl_b { pc = 0x53005C; continue; }
                pc = 0x53003E;
                continue;
            }
            0x53003E => {
                eax = self.m.r32(eax.wrapping_add(4));
                fl_a = eax; fl_b = edx;
                self.m.w32(esi.wrapping_add(0x14), (eax));
                if fl_a != fl_b { pc = 0x530053; continue; }
                pc = 0x530048;
                continue;
            }
            0x530048 => {
                self.m.w32(esi.wrapping_add(0x10), (edx));
                self.m.w32(esi.wrapping_add(0xC), (edx));
                self.m.w32(esi.wrapping_add(8), (edx));
                pc = 0x530058;
                continue;
            }
            0x530053 => {
                fl_a = eax; fl_b = self.m.r32(esi);
                eax = eax.wrapping_sub(self.m.r32(esi));
                self.m.w32(esi.wrapping_add(0xC), (eax));
                pc = 0x530058;
                continue;
            }
            0x530058 => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(esi.wrapping_add(0x18)).wrapping_add(0xFFFFFFFF)); self.m.w32(esi.wrapping_add(0x18), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x18)); fl_b = addo;
                pc = 0x53005C;
                continue;
            }
            0x53005C => {
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x52FCDC; continue; }
                pc = 0x530066;
                continue;
            }
            0x530066 => {
                edx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w8(ebx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x7DE3), (1) as u8);
                pc = 0x52FCDC;
                continue;
            }
            0x530079 => {
                fl_a = eax; fl_b = 0x6E;
                if fl_a == fl_b { pc = 0x5300E3; continue; }
                pc = 0x53007E;
                continue;
            }
            0x53007E => {
                fl_a = eax; fl_b = 0x6F;
                if fl_a == fl_b { pc = 0x5300E3; continue; }
                pc = 0x530083;
                continue;
            }
            0x530083 => {
                fl_a = eax; fl_b = 0x74;
                if fl_a != fl_b { pc = 0x530158; continue; }
                pc = 0x53008C;
                continue;
            }
            0x53008C => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x530093);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fa820(&mut r) { self.gen_bt.push(0x530093); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52FC90, 0x530093);
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x52FCDC; continue; }
                pc = 0x53009D;
                continue;
            }
            0x53009D => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = ebx.wrapping_add(ebx.wrapping_mul(4));
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(4);
                edx = self.m.r32(esp.wrapping_add(0x20));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 5;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0x67B;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5300CB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978f0(&mut r) { self.gen_bt.push(0x5300CB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52FC90, 0x5300CB);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0x298));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5300DE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52acb0(&mut r) { self.gen_bt.push(0x5300DE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52FC90, 0x5300DE);
                pc = 0x52FCDC;
                continue;
            }
            0x5300E3 => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                fl_a = eax; fl_b = edx;
                if fl_a == fl_b { pc = 0x530108; continue; }
                pc = 0x5300EA;
                continue;
            }
            0x5300EA => {
                eax = self.m.r32(eax.wrapping_add(4));
                fl_a = eax; fl_b = edx;
                self.m.w32(esi.wrapping_add(0x14), (eax));
                if fl_a != fl_b { pc = 0x5300FF; continue; }
                pc = 0x5300F4;
                continue;
            }
            0x5300F4 => {
                self.m.w32(esi.wrapping_add(0x10), (edx));
                self.m.w32(esi.wrapping_add(0xC), (edx));
                self.m.w32(esi.wrapping_add(8), (edx));
                pc = 0x530104;
                continue;
            }
            0x5300FF => {
                fl_a = eax; fl_b = self.m.r32(esi);
                eax = eax.wrapping_sub(self.m.r32(esi));
                self.m.w32(esi.wrapping_add(0xC), (eax));
                pc = 0x530104;
                continue;
            }
            0x530104 => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(esi.wrapping_add(0x18)).wrapping_add(0xFFFFFFFF)); self.m.w32(esi.wrapping_add(0x18), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x18)); fl_b = addo;
                pc = 0x530108;
                continue;
            }
            0x530108 => {
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x52FCDC; continue; }
                pc = 0x530112;
                continue;
            }
            0x530112 => {
                fl_a = ebx; fl_b = ecx;
                if fl_a >= fl_b { pc = 0x52FCDC; continue; }
                pc = 0x53011A;
                continue;
            }
            0x53011A => {
                edx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                ecx = ebx.wrapping_add(ebx.wrapping_mul(4));
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                eax = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 5;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0x67D;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x530140);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978f0(&mut r) { self.gen_bt.push(0x530140); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52FC90, 0x530140);
                ecx = self.m.r32(ebp.wrapping_add(0x298));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x530153);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52acb0(&mut r) { self.gen_bt.push(0x530153); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52FC90, 0x530153);
                pc = 0x52FCDC;
                continue;
            }
            0x530158 => {
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = edx;
                if fl_a == fl_b { pc = 0x5301D0; continue; }
                pc = 0x53015D;
                continue;
            }
            0x53015D => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                ecx = self.m.r32(eax);
                edi = eax.wrapping_add(8);
                fl_a = edi; fl_b = edx;
                if fl_a == fl_b { pc = 0x5301D0; continue; }
                pc = 0x530169;
                continue;
            }
            0x530169 => {
                fl_a = ecx; fl_b = 0x40C;
                if fl_a > fl_b { pc = 0x5301D0; continue; }
                pc = 0x530171;
                continue;
            }
            0x530171 => {
                fl_a = ecx; fl_b = 4;
                ecx = ecx.wrapping_sub(4);
                if fl_a == fl_b { pc = 0x53018A; continue; }
                pc = 0x530176;
                continue;
            }
            0x530176 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi.wrapping_add(4);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x24);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x530185);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x530185); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52FC90, 0x530185);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x53018A;
                continue;
            }
            0x53018A => {
                fl_a = self.m.r32(edi); fl_b = 0xA;
                if fl_a != fl_b { pc = 0x5301D0; continue; }
                pc = 0x53018F;
                continue;
            }
            0x53018F => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                fl_a = eax; fl_b = edx;
                if fl_a == fl_b { pc = 0x5301B4; continue; }
                pc = 0x530196;
                continue;
            }
            0x530196 => {
                eax = self.m.r32(eax.wrapping_add(4));
                fl_a = eax; fl_b = edx;
                self.m.w32(esi.wrapping_add(0x14), (eax));
                if fl_a != fl_b { pc = 0x5301AB; continue; }
                pc = 0x5301A0;
                continue;
            }
            0x5301A0 => {
                self.m.w32(esi.wrapping_add(0x10), (edx));
                self.m.w32(esi.wrapping_add(0xC), (edx));
                self.m.w32(esi.wrapping_add(8), (edx));
                pc = 0x5301B0;
                continue;
            }
            0x5301AB => {
                fl_a = eax; fl_b = self.m.r32(esi);
                eax = eax.wrapping_sub(self.m.r32(esi));
                self.m.w32(esi.wrapping_add(0xC), (eax));
                pc = 0x5301B0;
                continue;
            }
            0x5301B0 => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(esi.wrapping_add(0x18)).wrapping_add(0xFFFFFFFF)); self.m.w32(esi.wrapping_add(0x18), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x18)); fl_b = addo;
                pc = 0x5301B4;
                continue;
            }
            0x5301B4 => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                self.m.w32(ebp.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0xF4), (ecx));
                pc = 0x5301BF;
                continue;
            }
            0x5301BF => {
                self.m.w32(ebp.wrapping_add(0x3F0), (1));
                pc = 0x5301D0;
                continue;
            }
            0x5301D0 => {
                esi = self.m.r32(ebp.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0x54));
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = edx;
                if fl_a == fl_b { pc = 0x5302A7; continue; }
                pc = 0x5301DD;
                continue;
            }
            0x5301DD => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                ecx = self.m.r32(eax);
                edi = eax.wrapping_add(8);
                fl_a = edi; fl_b = edx;
                if fl_a == fl_b { pc = 0x5302A7; continue; }
                pc = 0x5301ED;
                continue;
            }
            0x5301ED => {
                fl_a = ecx; fl_b = 0x40C;
                if fl_a > fl_b { pc = 0x5302A7; continue; }
                pc = 0x5301F9;
                continue;
            }
            0x5301F9 => {
                fl_a = ecx; fl_b = 4;
                ecx = ecx.wrapping_sub(4);
                if fl_a == fl_b { pc = 0x530212; continue; }
                pc = 0x5301FE;
                continue;
            }
            0x5301FE => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi.wrapping_add(4);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x24);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53020D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x53020D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52FC90, 0x53020D);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x530212;
                continue;
            }
            0x530212 => {
                fl_a = self.m.r32(edi); fl_b = 9;
                if fl_a != fl_b { pc = 0x5302A7; continue; }
                pc = 0x53021B;
                continue;
            }
            0x53021B => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                fl_a = eax; fl_b = edx;
                if fl_a == fl_b { pc = 0x530240; continue; }
                pc = 0x530222;
                continue;
            }
            0x530222 => {
                eax = self.m.r32(eax.wrapping_add(4));
                fl_a = eax; fl_b = edx;
                self.m.w32(esi.wrapping_add(0x14), (eax));
                if fl_a != fl_b { pc = 0x530237; continue; }
                pc = 0x53022C;
                continue;
            }
            0x53022C => {
                self.m.w32(esi.wrapping_add(0x10), (edx));
                self.m.w32(esi.wrapping_add(0xC), (edx));
                self.m.w32(esi.wrapping_add(8), (edx));
                pc = 0x53023C;
                continue;
            }
            0x530237 => {
                fl_a = eax; fl_b = self.m.r32(esi);
                eax = eax.wrapping_sub(self.m.r32(esi));
                self.m.w32(esi.wrapping_add(0xC), (eax));
                pc = 0x53023C;
                continue;
            }
            0x53023C => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(esi.wrapping_add(0x18)).wrapping_add(0xFFFFFFFF)); self.m.w32(esi.wrapping_add(0x18), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x18)); fl_b = addo;
                pc = 0x530240;
                continue;
            }
            0x530240 => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = ecx; fl_b = self.m.r32(ebp.wrapping_add(0x274));
                if fl_a != fl_b { pc = 0x53025C; continue; }
                pc = 0x53024C;
                continue;
            }
            0x53024C => {
                self.m.w32(ebp.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0x128), (1));
                pc = 0x5301BF;
                continue;
            }
            0x53025C => {
                self.m.w32(ebp.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0x128), (0xFFFFFFFF));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = ebx.wrapping_add(ebx.wrapping_mul(4));
                fl_c = ((edx as u64) >> (32 - 4)) as u32 & 1;
                edx = edx.wrapping_shl(4 & 31);
                fl_a = edx; fl_b = 0;
                eax = edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 5;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6652DC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53028D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x53028D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52FC90, 0x53028D);
                edx = self.m.r32(ebp.wrapping_add(0x298));
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5302A0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52acb0(&mut r) { self.gen_bt.push(0x5302A0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52FC90, 0x5302A0);
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5301BF;
                continue;
            }
            0x5302A7 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                esi = self.m.r32(ebp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x54));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = ecx;
                if fl_a == fl_b { pc = 0x5303A9; continue; }
                pc = 0x5302BA;
                continue;
            }
            0x5302BA => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                ebx = self.m.r32(eax);
                edi = eax.wrapping_add(8);
                fl_a = edi; fl_b = ecx;
                if fl_a == fl_b { pc = 0x5303A9; continue; }
                pc = 0x5302CA;
                continue;
            }
            0x5302CA => {
                fl_a = ebx; fl_b = 0x40C;
                if fl_a > fl_b { pc = 0x5303A9; continue; }
                pc = 0x5302D6;
                continue;
            }
            0x5302D6 => {
                fl_a = ebx; fl_b = 4;
                ebx = ebx.wrapping_sub(4);
                if fl_a == fl_b { pc = 0x5302EF; continue; }
                pc = 0x5302DB;
                continue;
            }
            0x5302DB => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi.wrapping_add(4);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x24);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5302EA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5302EA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52FC90, 0x5302EA);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5302EF;
                continue;
            }
            0x5302EF => {
                fl_a = self.m.r32(edi); fl_b = 0xF;
                if fl_a != fl_b { pc = 0x5303A9; continue; }
                pc = 0x5302F8;
                continue;
            }
            0x5302F8 => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                fl_a = eax; fl_b = ecx;
                if fl_a == fl_b { pc = 0x53031D; continue; }
                pc = 0x5302FF;
                continue;
            }
            0x5302FF => {
                eax = self.m.r32(eax.wrapping_add(4));
                fl_a = eax; fl_b = ecx;
                self.m.w32(esi.wrapping_add(0x14), (eax));
                if fl_a != fl_b { pc = 0x530314; continue; }
                pc = 0x530309;
                continue;
            }
            0x530309 => {
                self.m.w32(esi.wrapping_add(0x10), (ecx));
                self.m.w32(esi.wrapping_add(0xC), (ecx));
                self.m.w32(esi.wrapping_add(8), (ecx));
                pc = 0x530319;
                continue;
            }
            0x530314 => {
                fl_a = eax; fl_b = self.m.r32(esi);
                eax = eax.wrapping_sub(self.m.r32(esi));
                self.m.w32(esi.wrapping_add(0xC), (eax));
                pc = 0x530319;
                continue;
            }
            0x530319 => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(esi.wrapping_add(0x18)).wrapping_add(0xFFFFFFFF)); self.m.w32(esi.wrapping_add(0x18), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x18)); fl_b = addo;
                pc = 0x53031D;
                continue;
            }
            0x53031D => {
                eax = self.m.r32(ebp.wrapping_add(0x28));
                esi = self.m.r32(eax.wrapping_add(8));
                ecx = self.m.r32(eax.wrapping_add(0xC));
                edi = ebx.wrapping_add(3);
                edi = edi & 0xFFFFFFFC;
                fl_a = edi; fl_b = 0;
                edx = edi.wrapping_add(0xF);
                edx = edx & 0xFFFFFFFC;
                fl_a = edx; fl_b = 0;
                fl_a = esi; fl_b = ecx;
                ebx = esi.wrapping_add(edx.wrapping_mul(1));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x53033D; continue; }
                pc = 0x530339;
                continue;
            }
            0x530339 => {
                fl_a = ebx; fl_b = ecx;
                pc = 0x530346;
                continue;
            }
            0x53033D => {
                fl_a = ebx; fl_b = self.m.r32(eax.wrapping_add(4));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x53034C; continue; }
                pc = 0x530342;
                continue;
            }
            0x530342 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx; fl_b = ecx;
                pc = 0x530346;
                continue;
            }
            0x530346 => {
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5302A7; continue; }
                pc = 0x53034C;
                continue;
            }
            0x53034C => {
                ecx = self.m.r32(eax);
                let addo = esi;
                ecx = ecx.wrapping_add(esi);
                fl_a = ecx; fl_b = addo;
                ebx = edi.wrapping_add(4);
                self.m.w32(ecx, (ebx));
                self.m.w32(ecx.wrapping_add(4), (0));
                ebx = self.m.r32(eax.wrapping_add(0x10));
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x530366; continue; }
                pc = 0x530363;
                continue;
            }
            0x530363 => {
                self.m.w32(ebx.wrapping_add(4), (ecx));
                pc = 0x530366;
                continue;
            }
            0x530366 => {
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = 0;
                self.m.w32(eax.wrapping_add(0x10), (ecx));
                if fl_a != fl_b { pc = 0x530372; continue; }
                pc = 0x53036F;
                continue;
            }
            0x53036F => {
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                pc = 0x530372;
                continue;
            }
            0x530372 => {
                let addo = 1;
                { let v = (self.m.r32(eax.wrapping_add(0x18)).wrapping_add(1)); self.m.w32(eax.wrapping_add(0x18), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x18)); fl_b = addo;
                let addo = edx;
                esi = esi.wrapping_add(edx);
                fl_a = esi; fl_b = addo;
                let addo = 8;
                ecx = ecx.wrapping_add(8);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax.wrapping_add(8), (esi));
                if fl_a == 0 { pc = 0x5302A7; continue; }
                pc = 0x530384;
                continue;
            }
            0x530384 => {
                fl_a = edi & edi; fl_b = 0;
                self.m.w32(ecx, (0xF));
                if fl_a == 0 { pc = 0x5302A7; continue; }
                pc = 0x530392;
                continue;
            }
            0x530392 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5303A1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5303A1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52FC90, 0x5303A1);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x5302A7;
                continue;
            }
            0x5303A9 => {
                ecx = self.m.r32(ebp.wrapping_add(0x28));
                edx = self.m.r32(esp.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5303B8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52b450(&mut r) { self.gen_bt.push(0x5303B8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52FC90, 0x5303B8);
                eax = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x5303BC;
                continue;
            }
            0x5303BC => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                ecx = (self.m.r8(edx) as u32);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = ecx;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52FCCD; continue; }
                pc = 0x5303D7;
                continue;
            }
            0x5303D7 => {
                esi = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(esi.wrapping_add(0x24));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(edx) as u32)) & 0xFF); fl_b = (((eax & 0xFF)) & 0xFF);
                if fl_a <= fl_b { pc = 0x530415; continue; }
                pc = 0x5303E6;
                continue;
            }
            0x5303E6 => {
                edx = esi.wrapping_add(0x7DBC);
                ecx = ebp.wrapping_add(0x128);
                pc = 0x5303F2;
                continue;
            }
            0x5303F2 => {
                fl_a = (((self.m.r8(edx) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x530400; continue; }
                pc = 0x5303F7;
                continue;
            }
            0x5303F7 => {
                fl_a = self.m.r32(ecx); fl_b = 0;
                if fl_a == fl_b { pc = 0x5305BE; continue; }
                pc = 0x530400;
                continue;
            }
            0x530400 => {
                edi = esi;
                edi = self.m.r32(edi.wrapping_add(0x24));
                edi = (self.m.r8(edi) as u32);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = edi;
                if fl_a < fl_b { pc = 0x5303F2; continue; }
                pc = 0x530415;
                continue;
            }
            0x530415 => {
                fl_a = self.m.r32(esi.wrapping_add(0x725C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5304B0; continue; }
                pc = 0x530422;
                continue;
            }
            0x530422 => {
                eax = self.m.r32(ebp.wrapping_add(0x40));
                ecx = self.m.r32(ebp.wrapping_add(8));
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(8));
                eax = esp.wrapping_add(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x530440);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x530440); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52FC90, 0x530440);
                ebp = self.m.r32(ebp.wrapping_add(0x40));
                ecx = self.m.r32(ebp.wrapping_add(8));
                eax = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = ecx; fl_b = eax;
                edx = ecx.wrapping_add(0xC);
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x53045A; continue; }
                pc = 0x530450;
                continue;
            }
            0x530450 => {
                fl_a = edx; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5305BE; continue; }
                pc = 0x530458;
                continue;
            }
            0x530458 => {
                pc = 0x53046A;
                continue;
            }
            0x53045A => {
                fl_a = edx; fl_b = self.m.r32(ebp.wrapping_add(4));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x53046A; continue; }
                pc = 0x53045F;
                continue;
            }
            0x53045F => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = 0xC;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5305BE; continue; }
                pc = 0x53046A;
                continue;
            }
            0x53046A => {
                eax = self.m.r32(ebp);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                self.m.w32(eax, (4));
                self.m.w32(eax.wrapping_add(4), (0));
                edx = self.m.r32(ebp.wrapping_add(0x10));
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x530486; continue; }
                pc = 0x530483;
                continue;
            }
            0x530483 => {
                self.m.w32(edx.wrapping_add(4), (eax));
                pc = 0x530486;
                continue;
            }
            0x530486 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x14)); fl_b = 0;
                self.m.w32(ebp.wrapping_add(0x10), (eax));
                if fl_a != fl_b { pc = 0x530492; continue; }
                pc = 0x53048F;
                continue;
            }
            0x53048F => {
                self.m.w32(ebp.wrapping_add(0x14), (eax));
                pc = 0x530492;
                continue;
            }
            0x530492 => {
                let addo = 1;
                { let v = (self.m.r32(ebp.wrapping_add(0x18)).wrapping_add(1)); self.m.w32(ebp.wrapping_add(0x18), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0x18)); fl_b = addo;
                let addo = 0xC;
                ecx = ecx.wrapping_add(0xC);
                fl_a = ecx; fl_b = addo;
                let addo = 8;
                eax = eax.wrapping_add(8);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebp.wrapping_add(8), (ecx));
                if fl_a == 0 { pc = 0x5305BE; continue; }
                pc = 0x5304A5;
                continue;
            }
            0x5304A5 => {
                self.m.w32(eax, (2));
                pc = 0x5305BE;
                continue;
            }
            0x5304B0 => {
                esi = self.m.r32(esi.wrapping_add(0x726C));
                fl_a = self.m.r32(ebp.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x54)); fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (esi));
                if fl_a == fl_b { pc = 0x5305BE; continue; }
                pc = 0x5304C5;
                continue;
            }
            0x5304C5 => {
                pc = 0x5304D4;
                continue;
            }
            0x5304D0 => {
                esi = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x5304D4;
                continue;
            }
            0x5304D4 => {
                esi = self.m.r32(ebp.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x54));
                eax = self.m.r32(esi.wrapping_add(0x14));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5305BE; continue; }
                pc = 0x5304E3;
                continue;
            }
            0x5304E3 => {
                edi = self.m.r32(eax);
                ebx = eax.wrapping_add(8);
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x5305BE; continue; }
                pc = 0x5304F0;
                continue;
            }
            0x5304F0 => {
                fl_a = edi; fl_b = 0x40C;
                if fl_a > fl_b { pc = 0x5305BE; continue; }
                pc = 0x5304FC;
                continue;
            }
            0x5304FC => {
                fl_a = edi; fl_b = 4;
                edi = edi.wrapping_sub(4);
                if fl_a == fl_b { pc = 0x530513; continue; }
                pc = 0x530501;
                continue;
            }
            0x530501 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx.wrapping_add(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x24);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x530510);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x530510); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52FC90, 0x530510);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x530513;
                continue;
            }
            0x530513 => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                fl_a = eax & eax; fl_b = 0;
                edx = self.m.r32(ebx);
                self.m.w32(esp.wrapping_add(0x10), (edx));
                if fl_a == 0 { pc = 0x530538; continue; }
                pc = 0x530520;
                continue;
            }
            0x530520 => {
                eax = self.m.r32(eax.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x14), (eax));
                if fl_a != 0 { pc = 0x53052F; continue; }
                pc = 0x53052A;
                continue;
            }
            0x53052A => {
                eax = self.m.r32(esi.wrapping_add(8));
                pc = 0x530531;
                continue;
            }
            0x53052F => {
                fl_a = eax; fl_b = self.m.r32(esi);
                eax = eax.wrapping_sub(self.m.r32(esi));
                pc = 0x530531;
                continue;
            }
            0x530531 => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(esi.wrapping_add(0x18)).wrapping_add(0xFFFFFFFF)); self.m.w32(esi.wrapping_add(0x18), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x18)); fl_b = addo;
                self.m.w32(esi.wrapping_add(0xC), (eax));
                pc = 0x530538;
                continue;
            }
            0x530538 => {
                eax = self.m.r32(ebp.wrapping_add(0x40));
                esi = self.m.r32(eax.wrapping_add(8));
                ecx = self.m.r32(eax.wrapping_add(0xC));
                let addo = 3;
                edi = edi.wrapping_add(3);
                fl_a = edi; fl_b = addo;
                edi = edi & 0xFFFFFFFC;
                fl_a = edi; fl_b = 0;
                edx = edi.wrapping_add(0xF);
                edx = edx & 0xFFFFFFFC;
                fl_a = edx; fl_b = 0;
                fl_a = esi; fl_b = ecx;
                ebx = edx.wrapping_add(esi.wrapping_mul(1));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x530558; continue; }
                pc = 0x530554;
                continue;
            }
            0x530554 => {
                fl_a = ebx; fl_b = ecx;
                pc = 0x530561;
                continue;
            }
            0x530558 => {
                fl_a = ebx; fl_b = self.m.r32(eax.wrapping_add(4));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x530563; continue; }
                pc = 0x53055D;
                continue;
            }
            0x53055D => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx; fl_b = ecx;
                pc = 0x530561;
                continue;
            }
            0x530561 => {
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5305B3; continue; }
                pc = 0x530563;
                continue;
            }
            0x530563 => {
                ecx = self.m.r32(eax);
                let addo = esi;
                ecx = ecx.wrapping_add(esi);
                fl_a = ecx; fl_b = addo;
                ebx = edi.wrapping_add(4);
                self.m.w32(ecx, (ebx));
                self.m.w32(ecx.wrapping_add(4), (0));
                ebx = self.m.r32(eax.wrapping_add(0x10));
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x53057D; continue; }
                pc = 0x53057A;
                continue;
            }
            0x53057A => {
                self.m.w32(ebx.wrapping_add(4), (ecx));
                pc = 0x53057D;
                continue;
            }
            0x53057D => {
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = 0;
                self.m.w32(eax.wrapping_add(0x10), (ecx));
                if fl_a != fl_b { pc = 0x530589; continue; }
                pc = 0x530586;
                continue;
            }
            0x530586 => {
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                pc = 0x530589;
                continue;
            }
            0x530589 => {
                let addo = 1;
                { let v = (self.m.r32(eax.wrapping_add(0x18)).wrapping_add(1)); self.m.w32(eax.wrapping_add(0x18), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x18)); fl_b = addo;
                let addo = esi;
                edx = edx.wrapping_add(esi);
                fl_a = edx; fl_b = addo;
                let addo = 8;
                ecx = ecx.wrapping_add(8);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax.wrapping_add(8), (edx));
                if fl_a == 0 { pc = 0x5305B3; continue; }
                pc = 0x530597;
                continue;
            }
            0x530597 => {
                fl_a = edi & edi; fl_b = 0;
                edx = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(ecx, (edx));
                if fl_a == 0 { pc = 0x5305B3; continue; }
                pc = 0x5305A1;
                continue;
            }
            0x5305A1 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5305B0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5305B0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52FC90, 0x5305B0);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x5305B3;
                continue;
            }
            0x5305B3 => {
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 2;
                if fl_a != fl_b { pc = 0x5304D0; continue; }
                pc = 0x5305BE;
                continue;
            }
            0x5305BE => {
                ecx = self.m.r32(esp.wrapping_add(0x42C));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x428;
                esp = esp.wrapping_add(0x428);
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
