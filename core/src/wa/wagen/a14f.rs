//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// the weapon names 0x53C130 (ESI = weapon table, EDI = string cache): each entry +0 / +4 from LoadStringResource 0x593180
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_53c130(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x53C130, 0);
        let mut pc = 0x53C130u32;
        loop {
            match pc {
            0x53C130 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = esi;
                ebp = 0x47;
                pc = 0x53C140;
                continue;
            }
            0x53C140 => {
                { let v = 0x1C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C147);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x53C147); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C147);
                { let v = 0x1C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebx.wrapping_add(4), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C151);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x53C151); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C151);
                self.m.w32(ebx, (eax));
                let addo = 0x1D0;
                ebx = ebx.wrapping_add(0x1D0);
                fl_a = ebx; fl_b = addo;
                fl_a = ebp; fl_b = 1;
                ebp = ebp.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x53C140; continue; }
                pc = 0x53C15E;
                continue;
            }
            0x53C15E => {
                ecx = self.m.r32(0x7A0EE0);
                fl_a = ecx & ecx; fl_b = 0;
                ebx = self.m.r32(0x7A0EDC);
                if fl_a == 0 { pc = 0x53C17E; continue; }
                pc = 0x53C16E;
                continue;
            }
            0x53C16E => {
                edx = self.m.r32(ecx.wrapping_add(8));
                fl_a = self.m.r32(edx.wrapping_add(0x44)); fl_b = ebp;
                if fl_a == fl_b { pc = 0x53C17E; continue; }
                pc = 0x53C176;
                continue;
            }
            0x53C176 => {
                eax = self.m.r32(ecx.wrapping_add(4));
                let addo = self.m.r32(edx.wrapping_add(0x44));
                eax = eax.wrapping_add(self.m.r32(edx.wrapping_add(0x44)));
                fl_a = eax; fl_b = addo;
                pc = 0x53C198;
                continue;
            }
            0x53C17E => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x53C193; continue; }
                pc = 0x53C182;
                continue;
            }
            0x53C182 => {
                edx = self.m.r32(ebx.wrapping_add(8));
                fl_a = self.m.r32(edx.wrapping_add(0x44)); fl_b = 0;
                if fl_a == fl_b { pc = 0x53C193; continue; }
                pc = 0x53C18B;
                continue;
            }
            0x53C18B => {
                eax = self.m.r32(ebx.wrapping_add(4));
                let addo = self.m.r32(edx.wrapping_add(0x44));
                eax = eax.wrapping_add(self.m.r32(edx.wrapping_add(0x44)));
                fl_a = eax; fl_b = addo;
                pc = 0x53C198;
                continue;
            }
            0x53C193 => {
                eax = self.m.r32(0x69774C);
                pc = 0x53C198;
                continue;
            }
            0x53C198 => {
                fl_a = ecx & ecx; fl_b = 0;
                self.m.w32(esi.wrapping_add(4), (eax));
                if fl_a == 0 { pc = 0x53C1B0; continue; }
                pc = 0x53C19F;
                continue;
            }
            0x53C19F => {
                edx = self.m.r32(ecx.wrapping_add(8));
                fl_a = self.m.r32(edx.wrapping_add(0x44)); fl_b = 0;
                if fl_a == fl_b { pc = 0x53C1B0; continue; }
                pc = 0x53C1A8;
                continue;
            }
            0x53C1A8 => {
                eax = self.m.r32(ecx.wrapping_add(4));
                let addo = self.m.r32(edx.wrapping_add(0x44));
                eax = eax.wrapping_add(self.m.r32(edx.wrapping_add(0x44)));
                fl_a = eax; fl_b = addo;
                pc = 0x53C1CA;
                continue;
            }
            0x53C1B0 => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x53C1C5; continue; }
                pc = 0x53C1B4;
                continue;
            }
            0x53C1B4 => {
                ecx = self.m.r32(ebx.wrapping_add(8));
                fl_a = self.m.r32(ecx.wrapping_add(0x44)); fl_b = 0;
                if fl_a == fl_b { pc = 0x53C1C5; continue; }
                pc = 0x53C1BD;
                continue;
            }
            0x53C1BD => {
                eax = self.m.r32(ebx.wrapping_add(4));
                let addo = self.m.r32(ecx.wrapping_add(0x44));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(0x44)));
                fl_a = eax; fl_b = addo;
                pc = 0x53C1CA;
                continue;
            }
            0x53C1C5 => {
                eax = self.m.r32(0x69774C);
                pc = 0x53C1CA;
                continue;
            }
            0x53C1CA => {
                { let v = 0xA3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi, (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C1D7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C1D7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C1D7);
                { let v = 0xA4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x2B84), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C1E8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C1E8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C1E8);
                { let v = 0xE9; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x2B80), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C1F9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C1F9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C1F9);
                { let v = 0xEA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x5194), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C20A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C20A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C20A);
                { let v = 0xEC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x5190), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C21B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C21B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C21B);
                { let v = 0xED; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x5364), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C22C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C22C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C22C);
                { let v = 0xDE; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x5360), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C23D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C23D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C23D);
                { let v = 0xDF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x4C24), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C24E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C24E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C24E);
                { let v = 0xC0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x4C20), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C25F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C25F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C25F);
                { let v = 0xC1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x3A04), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C270);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C270); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C270);
                { let v = 0xA9; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x3A00), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C281);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C281); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C281);
                { let v = 0xAA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x2F24), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C292);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C292); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C292);
                { let v = 0xF2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x2F20), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C2A3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C2A3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C2A3);
                { let v = 0xF3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x5704), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C2B4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C2B4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C2B4);
                { let v = 0x102; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x5700), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C2C5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C2C5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C2C5);
                { let v = 0x103; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x6014), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C2D6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C2D6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C2D6);
                { let v = 0xA0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x6010), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C2E7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C2E7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C2E7);
                { let v = 0xA1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x29B4), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C2F8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C2F8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C2F8);
                { let v = 0xD5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x29B0), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C309);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C309); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C309);
                { let v = 0xD6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x46B4), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C31A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C31A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C31A);
                self.m.w32(esi.wrapping_add(0x46B0), (eax));
                { let v = 0x115; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C32B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C32B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C32B);
                { let v = 0x116; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x6AF4), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C33C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C33C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C33C);
                { let v = 0x118; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x6AF0), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C34D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C34D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C34D);
                { let v = 0x119; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x6CC4), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C35E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C35E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C35E);
                { let v = 0x111; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x6CC0), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C36F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C36F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C36F);
                { let v = 0x112; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x6754), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C380);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C380); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C380);
                { let v = 0x113; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x6750), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C391);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C391); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C391);
                { let v = 0x114; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x6924), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C3A2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C3A2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C3A2);
                { let v = 0xD2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x6920), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C3B3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C3B3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C3B3);
                { let v = 0xD3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x44E4), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C3C4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C3C4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C3C4);
                { let v = 0xCF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x44E0), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C3D5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C3D5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C3D5);
                { let v = 0xD0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x4314), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C3E6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C3E6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C3E6);
                { let v = 0xD8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x4310), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C3F7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C3F7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C3F7);
                { let v = 0xD9; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x4884), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C408);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C408); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C408);
                { let v = 0x74; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x4880), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C416);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C416); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C416);
                { let v = 0x75; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x1054), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C424);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C424); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C424);
                { let v = 0x97; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x1050), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C435);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C435); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C435);
                { let v = 0x98; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x2444), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C446);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C446); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C446);
                { let v = 0xC9; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x2440), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C457);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C457); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C457);
                { let v = 0xCA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x3F74), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C468);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C468); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C468);
                self.m.w32(esi.wrapping_add(0x3F70), (eax));
                { let v = 0xC3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C479);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C479); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C479);
                { let v = 0xC4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x3BD4), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C48A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C48A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C48A);
                { let v = 0xCC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x3BD0), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C49B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C49B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C49B);
                { let v = 0xCD; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x4144), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C4AC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C4AC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C4AC);
                { let v = 0xC6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x4140), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C4BD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C4BD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C4BD);
                { let v = 0xC7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x3DA4), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C4CE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C4CE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C4CE);
                { let v = 0xDB; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x3DA0), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C4DF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C4DF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C4DF);
                { let v = 0xDC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x4A54), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C4F0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C4F0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C4F0);
                { let v = 0xB3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x4A50), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C501);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C501); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C501);
                { let v = 0xB4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x3494), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C512);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C512); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C512);
                { let v = 0x106; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x3490), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C523);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C523); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C523);
                { let v = 0x107; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x61E4), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C534);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C534); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C534);
                { let v = 0xB9; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x61E0), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C545);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C545); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C545);
                { let v = 0xBA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x3834), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C556);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C556); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C556);
                { let v = 0xB6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x3830), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C567);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C567); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C567);
                { let v = 0xB7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x3664), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C578);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C578); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C578);
                { let v = 0xAD; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x3660), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C589);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C589); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C589);
                { let v = 0xAE; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x30F4), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C59A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C59A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C59A);
                { let v = 0xFB; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x30F0), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C5AB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C5AB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C5AB);
                { let v = 0xFC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x5C74), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C5BC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C5BC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C5BC);
                { let v = 0xF8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x5C70), (eax));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C5CD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C5CD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C5CD);
                { let v = 0xF9; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x5AA4), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C5DE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C5DE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C5DE);
                { let v = 0xF5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x5AA0), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C5EF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C5EF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C5EF);
                { let v = 0xF6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x58D4), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C600);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C600); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C600);
                { let v = 0x9D; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x58D0), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C611);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C611); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C611);
                { let v = 0x9E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x27E4), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C622);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C622); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C622);
                { let v = 0x5A; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x27E0), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C630);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C630); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C630);
                { let v = 0x5B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x1D4), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C63E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C63E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C63E);
                { let v = 0x5D; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x1D0), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C64C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C64C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C64C);
                { let v = 0x5E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x3A4), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C65A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C65A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C65A);
                { let v = 0x60; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x3A0), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C668);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C668); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C668);
                { let v = 0x61; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x574), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C676);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C676); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C676);
                { let v = 0x67; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x570), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C684);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C684); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C684);
                { let v = 0x68; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x914), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C692);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C692); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C692);
                { let v = 0x63; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x910), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C6A0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C6A0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C6A0);
                { let v = 0x64; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x744), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C6AE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C6AE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C6AE);
                { let v = 0x11B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x740), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C6BF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C6BF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C6BF);
                { let v = 0x11C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x6E94), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C6D0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C6D0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C6D0);
                { let v = 0x6B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x6E90), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C6DE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C6DE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C6DE);
                { let v = 0x6C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0xAE4), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C6EC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C6EC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C6EC);
                { let v = 0x6E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0xAE0), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C6FA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C6FA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C6FA);
                { let v = 0x6F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0xCB4), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C708);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C708); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C708);
                { let v = 0x71; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0xCB0), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C716);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C716); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C716);
                { let v = 0x72; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0xE84), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C724);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C724); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C724);
                { let v = 0xE1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0xE80), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C735);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C735); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C735);
                { let v = 0xE2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x4DF4), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C746);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C746); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C746);
                { let v = 0x7C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x4DF0), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C754);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C754); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C754);
                { let v = 0x7D; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x13F4), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C762);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C762); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C762);
                { let v = 0x7F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x13F0), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C770);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C770); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C770);
                { let v = 0x80; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x15C4), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C781);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C781); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C781);
                { let v = 0x82; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x15C0), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C792);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C792); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C792);
                { let v = 0x83; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x1794), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C7A3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C7A3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C7A3);
                { let v = 0x85; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x1790), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C7B4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C7B4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C7B4);
                { let v = 0x86; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x1964), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C7C5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C7C5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C7C5);
                { let v = 0x8B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x1960), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C7D6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C7D6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C7D6);
                { let v = 0x8C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x1D04), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C7E7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C7E7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C7E7);
                { let v = 0x8E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x1D00), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C7F8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C7F8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C7F8);
                { let v = 0x8F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x1ED4), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C809);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C809); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C809);
                { let v = 0x91; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x1ED0), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C81A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C81A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C81A);
                { let v = 0x92; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x20A4), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C82B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C82B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C82B);
                { let v = 0x94; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x20A0), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C83C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C83C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C83C);
                self.m.w32(esi.wrapping_add(0x2274), (eax));
                { let v = 0x95; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C84D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C84D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C84D);
                { let v = 0x9A; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x2270), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C85E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C85E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C85E);
                { let v = 0x9B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x2614), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C86F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C86F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C86F);
                { let v = 0xA7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x2610), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C880);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C880); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C880);
                { let v = 0xA8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x2D54), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C891);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C891); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C891);
                { let v = 0x109; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x2D50), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C8A2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C8A2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C8A2);
                { let v = 0x10A; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x63B4), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C8B3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C8B3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C8B3);
                { let v = 0x77; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x63B0), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C8C1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C8C1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C8C1);
                { let v = 0x78; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x1224), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C8CF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C8CF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C8CF);
                { let v = 0x10C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x1220), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C8E0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C8E0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C8E0);
                { let v = 0x10D; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x6584), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C8F1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C8F1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C8F1);
                { let v = 0xFE; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x6580), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C902);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C902); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C902);
                { let v = 0xFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x5E44), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C913);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C913); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C913);
                { let v = 0x45; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x5E40), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C921);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C921); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C921);
                { let v = 0x46; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x7404), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C92F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C92F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C92F);
                { let v = 0x48; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x7400), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C93D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C93D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C93D);
                { let v = 0x49; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x75D4), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C94B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C94B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C94B);
                { let v = 0x55; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x75D0), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C959);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C959); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C959);
                { let v = 0x56; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x7974), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C967);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C967); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C967);
                { let v = 0x4B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x7970), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C975);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C975); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C975);
                self.m.w32(esi.wrapping_add(0x77A4), (eax));
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C983);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C983); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C983);
                { let v = 0x42; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x77A0), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C991);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C991); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C991);
                { let v = 0x43; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x7234), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C99F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C99F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C99F);
                { let v = 0x52; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x7230), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C9AD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C9AD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C9AD);
                { let v = 0x53; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x7B44), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C9BB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C9BB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C9BB);
                { let v = 0x50; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x7B40), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C9C9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C9C9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C9C9);
                { let v = 0x51; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x7EE4), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C9D7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C9D7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C9D7);
                { let v = 0x58; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x7EE0), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C9E5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C9E5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C9E5);
                { let v = 0x59; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x7D14), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53C9F3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53C9F3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53C9F3);
                { let v = 0x3F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x7D10), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53CA01);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53CA01); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53CA01);
                { let v = 0x40; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x7064), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53CA0F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53CA0F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53CA0F);
                { let v = 0x88; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x7060), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53CA20);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53CA20); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53CA20);
                { let v = 0x89; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x1B34), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53CA31);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53CA31); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53CA31);
                { let v = 0xB0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x1B30), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53CA42);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53CA42); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53CA42);
                { let v = 0xB1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x32C4), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53CA53);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53CA53); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53CA53);
                { let v = 0xEF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x32C0), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53CA64);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53CA64); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53CA64);
                { let v = 0xF0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x5534), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53CA75);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53CA75); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53CA75);
                { let v = 0xE5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x5530), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53CA86);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53CA86); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53CA86);
                { let v = 0xE6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x4FC4), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53CA97);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x53CA97); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53C130, 0x53CA97);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0x4FC0), (eax));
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

    /// WA 0x53cab0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_53cab0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x53CAB0, 0);
        let mut pc = 0x53CAB0u32;
        loop {
            match pc {
            0x53CAB0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0xC));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x510));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x80B0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53CAD2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x53CAD2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53CAB0, 0x53CAD2);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x53CAE0;
                continue;
            }
            0x53CAE0 => {
                edx = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(edx.wrapping_add(0x510));
                ecx = ecx | 0xFFFFFFFF;
                fl_a = ecx; fl_b = 0;
                self.m.w32(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x24), (ecx));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(edx.wrapping_add(0x510));
                self.m.w32(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x28), (1));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(edx.wrapping_add(0x510));
                self.m.w32(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(8), (ecx));
                let addo = 0x1D0;
                eax = eax.wrapping_add(0x1D0);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x80B0;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x53CAE0; continue; }
                pc = 0x53CB23;
                continue;
            }
            0x53CB23 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x510));
                self.m.w32(ecx.wrapping_add(0x24), (ebx));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x510));
                self.m.w32(eax.wrapping_add(0x6774), (ebx));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x510));
                self.m.w32(edx.wrapping_add(0x6944), (ebx));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x32;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x53CB72; continue; }
                pc = 0x53CB68;
                continue;
            }
            0x53CB68 => {
                edx = eax;
                ecx = self.m.r32(edx.wrapping_add(0x77C0));
                pc = 0x53CB77;
                continue;
            }
            0x53CB72 => {
                ecx = 0x7FFF;
                pc = 0x53CB77;
                continue;
            }
            0x53CB77 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax.wrapping_add(0x24));
                eax = self.m.r32(eax.wrapping_add(0x510));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53CB87);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_537320(&mut r) { self.gen_bt.push(0x53CB87); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53CAB0, 0x53CB87);
                eax = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(eax.wrapping_add(0x24));
                eax = self.m.r32(eax.wrapping_add(0x510));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53CB9C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_539100(&mut r) { self.gen_bt.push(0x53CB9C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53CAB0, 0x53CB9C);
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0xFFFFFFFF;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x53CBC7; continue; }
                pc = 0x53CBAE;
                continue;
            }
            0x53CBAE => {
                esi = self.m.r32(eax.wrapping_add(0x510));
                let addo = 0x29EC;
                esi = esi.wrapping_add(0x29EC);
                fl_a = esi; fl_b = addo;
                edi = eax.wrapping_add(0x74C8);
                ecx = 0x5E;
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                pc = 0x53CBC7;
                continue;
            }
            0x53CBC7 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                edi = self.m.r32(eax.wrapping_add(0x510));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53CBD9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ad80(&mut r) { self.gen_bt.push(0x53CBD9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53CAB0, 0x53CBD9);
                eax = self.m.r32(ebp.wrapping_add(0x488));
                edi = self.m.r32(eax.wrapping_add(0x18));
                esi = self.m.r32(eax.wrapping_add(0x510));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53CBED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53c130(&mut r) { self.gen_bt.push(0x53CBED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53CAB0, 0x53CBED);
                edx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x510));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53CBFE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_537130(&mut r) { self.gen_bt.push(0x53CBFE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53CAB0, 0x53CBFE);
                eax = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD956)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x53CC95; continue; }
                pc = 0x53CC13;
                continue;
            }
            0x53CC13 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(eax.wrapping_add(0xD0BC)) as u32)) & 0xFF); fl_b = (((edx & 0xFF)) & 0xFF);
                if fl_a <= fl_b { pc = 0x53CCC6; continue; }
                pc = 0x53CC21;
                continue;
            }
            0x53CC21 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                esi = 0xA;
                pc = 0x53CC30;
                continue;
            }
            0x53CC30 => {
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = esi;
                eax = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(eax.wrapping_add(0x24));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x53CC54; continue; }
                pc = 0x53CC41;
                continue;
            }
            0x53CC41 => {
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0xD0F0)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                let addo = (((edi & 0xFFFF)) & 0xFFFF);
                { let v = ((self.m.r16(eax.wrapping_add(0xD0F2)) as u32).wrapping_add((edi & 0xFFFF))) as u16; self.m.w16(eax.wrapping_add(0xD0F2), v); }
                fl_a = (((self.m.r16(eax.wrapping_add(0xD0F2)) as u32)) & 0xFFFF); fl_b = addo;
                pc = 0x53CC65;
                continue;
            }
            0x53CC54 => {
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0xD0F0)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                self.m.w16(eax.wrapping_add(0xD0F2), ((edi & 0xFFFF)) as u16);
                pc = 0x53CC65;
                continue;
            }
            0x53CC65 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(eax.wrapping_add(0x24));
                self.m.w16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0xD0F0), ((ebx & 0xFFFF)) as u16);
                eax = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(eax.wrapping_add(0x24));
                edi = (self.m.r8(eax.wrapping_add(0xD0BC)) as u32);
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                let addo = 0x11E;
                ecx = ecx.wrapping_add(0x11E);
                fl_a = ecx; fl_b = addo;
                fl_a = edx; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x53CC30; continue; }
                pc = 0x53CC93;
                continue;
            }
            0x53CC93 => {
                pc = 0x53CCC6;
                continue;
            }
            0x53CC95 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(eax.wrapping_add(0xD0BC)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a <= fl_b { pc = 0x53CCC6; continue; }
                pc = 0x53CC9F;
                continue;
            }
            0x53CC9F => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x53CCA1;
                continue;
            }
            0x53CCA1 => {
                self.m.w16(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0xD0F2), ((ebx & 0xFFFF)) as u16);
                eax = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(eax.wrapping_add(0x24));
                esi = (self.m.r8(eax.wrapping_add(0xD0BC)) as u32);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 0x11E;
                edx = edx.wrapping_add(0x11E);
                fl_a = edx; fl_b = addo;
                fl_a = ecx; fl_b = esi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x53CCA1; continue; }
                pc = 0x53CCC6;
                continue;
            }
            0x53CCC6 => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD946)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x53CD06; continue; }
                pc = 0x53CCD7;
                continue;
            }
            0x53CCD7 => {
                fl_a = (((self.m.r8(eax.wrapping_add(0xD945)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x53CD06; continue; }
                pc = 0x53CCDF;
                continue;
            }
            0x53CCDF => {
                edx = ecx;
                eax = self.m.r32(edx.wrapping_add(0x510));
                ebx = 1;
                self.m.w32(eax.wrapping_add(0x1404), (ebx));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x510));
                self.m.w32(edx.wrapping_add(0x1B44), (ebx));
                pc = 0x53CD0B;
                continue;
            }
            0x53CD06 => {
                ebx = 1;
                pc = 0x53CD0B;
                continue;
            }
            0x53CD0B => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0xFFFFFFFF;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x53CD36; continue; }
                pc = 0x53CD1D;
                continue;
            }
            0x53CD1D => {
                esi = self.m.r32(eax.wrapping_add(0x510));
                let addo = 0x29EC;
                esi = esi.wrapping_add(0x29EC);
                fl_a = esi; fl_b = addo;
                edi = eax.wrapping_add(0x74C8);
                ecx = 0x5E;
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                pc = 0x53CD36;
                continue;
            }
            0x53CD36 => {
                edx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x752C), (0));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(eax.wrapping_add(0x74D4), (0x7E));
                eax = 0xFFFFFFF7;
                ecx = 0x1D0;
                edx = eax.wrapping_add(0x4F);
                pc = 0x53CD63;
                continue;
            }
            0x53CD63 => {
                fl_a = eax; fl_b = 0x33;
                if fl_a > fl_b { pc = 0x53CD95; continue; }
                pc = 0x53CD68;
                continue;
            }
            0x53CD68 => {
                esi = (self.m.r8(eax.wrapping_add(0x53CFB4)) as u32);
                pc = self.m.r32(esi.wrapping_mul(4).wrapping_add(0x53CFA8));
                continue;
            }
            0x53CD76 => {
                esi = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = (((self.m.r8(esi.wrapping_add(0x7E3F)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x53CD95; continue; }
                pc = 0x53CD85;
                continue;
            }
            0x53CD85 => {
                esi = self.m.r32(ebp.wrapping_add(0x488));
                esi = self.m.r32(esi.wrapping_add(0x510));
                self.m.w32(esi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x24), (ebx));
                pc = 0x53CD95;
                continue;
            }
            0x53CD95 => {
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                let addo = 0x1D0;
                ecx = ecx.wrapping_add(0x1D0);
                fl_a = ecx; fl_b = addo;
                fl_a = edx; fl_b = ebx;
                edx = edx.wrapping_sub(ebx);
                if fl_a != fl_b { pc = 0x53CD63; continue; }
                pc = 0x53CDA1;
                continue;
            }
            0x53CDA1 => {
                esi = ebx;
                self.m.w32(esp.wrapping_add(0x14), (0x1D0));
                edi = 0xD150;
                pc = 0x53CDB0;
                continue;
            }
            0x53CDB0 => {
                ebx = self.m.r32(ebp.wrapping_add(0x488));
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53CDBD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ffc0(&mut r) { self.gen_bt.push(0x53CDBD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53CAB0, 0x53CDBD);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x53CF86; continue; }
                pc = 0x53CDC7;
                continue;
            }
            0x53CDC7 => {
                edx = self.m.r32(ebx.wrapping_add(0x510));
                ebx = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(edx.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x24), (ecx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x53CEBE; continue; }
                pc = 0x53CDDB;
                continue;
            }
            0x53CDDB => {
                ebx = ebx | 0xFFFFFFFF;
                fl_a = ebx; fl_b = 0;
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x53CF86; continue; }
                pc = 0x53CDE6;
                continue;
            }
            0x53CDE6 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(eax.wrapping_add(0x24));
                edx = 0x196;
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x53CE02; continue; }
                pc = 0x53CDFC;
                continue;
            }
            0x53CDFC => {
                fl_a = (((self.m.r16(eax.wrapping_add(edi.wrapping_mul(1))) as u32)) & 0xFFFF); fl_b = (((ecx & 0xFFFF)) & 0xFFFF);
                if (fl_a as u16 as i16) < (fl_b as u16 as i16) { pc = 0x53CE06; continue; }
                pc = 0x53CE02;
                continue;
            }
            0x53CE02 => {
                self.m.w16(eax.wrapping_add(edi.wrapping_mul(1)), ((ebx & 0xFFFF)) as u16);
                pc = 0x53CE06;
                continue;
            }
            0x53CE06 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x53CE21; continue; }
                pc = 0x53CE17;
                continue;
            }
            0x53CE17 => {
                fl_a = (((self.m.r16(eax.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x11E)) as u32)) & 0xFFFF); fl_b = (((ecx & 0xFFFF)) & 0xFFFF);
                if (fl_a as u16 as i16) < (fl_b as u16 as i16) { pc = 0x53CE29; continue; }
                pc = 0x53CE21;
                continue;
            }
            0x53CE21 => {
                self.m.w16(eax.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x11E), ((ebx & 0xFFFF)) as u16);
                pc = 0x53CE29;
                continue;
            }
            0x53CE29 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x53CE44; continue; }
                pc = 0x53CE3A;
                continue;
            }
            0x53CE3A => {
                fl_a = (((self.m.r16(eax.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x23C)) as u32)) & 0xFFFF); fl_b = (((ecx & 0xFFFF)) & 0xFFFF);
                if (fl_a as u16 as i16) < (fl_b as u16 as i16) { pc = 0x53CE4C; continue; }
                pc = 0x53CE44;
                continue;
            }
            0x53CE44 => {
                self.m.w16(eax.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x23C), ((ebx & 0xFFFF)) as u16);
                pc = 0x53CE4C;
                continue;
            }
            0x53CE4C => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x53CE67; continue; }
                pc = 0x53CE5D;
                continue;
            }
            0x53CE5D => {
                fl_a = (((self.m.r16(eax.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x35A)) as u32)) & 0xFFFF); fl_b = (((ecx & 0xFFFF)) & 0xFFFF);
                if (fl_a as u16 as i16) < (fl_b as u16 as i16) { pc = 0x53CE6F; continue; }
                pc = 0x53CE67;
                continue;
            }
            0x53CE67 => {
                self.m.w16(eax.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x35A), ((ebx & 0xFFFF)) as u16);
                pc = 0x53CE6F;
                continue;
            }
            0x53CE6F => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x53CE8A; continue; }
                pc = 0x53CE80;
                continue;
            }
            0x53CE80 => {
                fl_a = (((self.m.r16(eax.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x478)) as u32)) & 0xFFFF); fl_b = (((ecx & 0xFFFF)) & 0xFFFF);
                if (fl_a as u16 as i16) < (fl_b as u16 as i16) { pc = 0x53CE92; continue; }
                pc = 0x53CE8A;
                continue;
            }
            0x53CE8A => {
                self.m.w16(eax.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x478), ((ebx & 0xFFFF)) as u16);
                pc = 0x53CE92;
                continue;
            }
            0x53CE92 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x53CEB1; continue; }
                pc = 0x53CEA3;
                continue;
            }
            0x53CEA3 => {
                fl_a = (((self.m.r16(eax.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x596)) as u32)) & 0xFFFF); fl_b = (((ecx & 0xFFFF)) & 0xFFFF);
                if (fl_a as u16 as i16) < (fl_b as u16 as i16) { pc = 0x53CF86; continue; }
                pc = 0x53CEB1;
                continue;
            }
            0x53CEB1 => {
                self.m.w16(eax.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x596), ((ebx & 0xFFFF)) as u16);
                pc = 0x53CF86;
                continue;
            }
            0x53CEBE => {
                edx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                self.m.w16(eax.wrapping_add(edi.wrapping_mul(1)).wrapping_sub(0x8E), ((ecx & 0xFFFF)) as u16);
                edx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                self.m.w16(edi.wrapping_add(eax.wrapping_mul(1)), ((ecx & 0xFFFF)) as u16);
                edx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                self.m.w16(eax.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x90), ((ecx & 0xFFFF)) as u16);
                edx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                self.m.w16(eax.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x11E), ((ecx & 0xFFFF)) as u16);
                edx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                self.m.w16(eax.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x1AE), ((ecx & 0xFFFF)) as u16);
                edx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                self.m.w16(eax.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x23C), ((ecx & 0xFFFF)) as u16);
                edx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                self.m.w16(eax.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x2CC), ((ecx & 0xFFFF)) as u16);
                edx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                self.m.w16(eax.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x35A), ((ecx & 0xFFFF)) as u16);
                edx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                self.m.w16(eax.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x3EA), ((ecx & 0xFFFF)) as u16);
                edx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                self.m.w16(eax.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x478), ((ecx & 0xFFFF)) as u16);
                edx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                self.m.w16(eax.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x508), ((ecx & 0xFFFF)) as u16);
                edx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                self.m.w16(eax.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x596), ((ecx & 0xFFFF)) as u16);
                pc = 0x53CF86;
                continue;
            }
            0x53CF86 => {
                let addo = 0x1D0;
                { let v = (self.m.r32(esp.wrapping_add(0x14)).wrapping_add(0x1D0)); self.m.w32(esp.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = addo;
                let addo = 2;
                edi = edi.wrapping_add(2);
                fl_a = edi; fl_b = addo;
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = edi; fl_b = 0xD1DC;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x53CDB0; continue; }
                pc = 0x53CFA0;
                continue;
            }
            0x53CFA0 => {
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

    /// WA 0x53cff0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_53cff0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x53CFF0, 0);
        let mut pc = 0x53CFF0u32;
        loop {
            match pc {
            0x53CFF0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx.wrapping_add(0x148);
                edi = 0x47;
                pc = 0x53D002;
                continue;
            }
            0x53D002 => {
                ecx = self.m.r32(esi.wrapping_sub(4));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x53D012; continue; }
                pc = 0x53D009;
                continue;
            }
            0x53D009 => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D012);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53D012); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53CFF0, 0x53D012);
                pc = 0x53D012;
                continue;
            }
            0x53D012 => {
                ecx = self.m.r32(esi);
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x53D021; continue; }
                pc = 0x53D018;
                continue;
            }
            0x53D018 => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D021);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53D021); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53CFF0, 0x53D021);
                pc = 0x53D021;
                continue;
            }
            0x53D021 => {
                let addo = 8;
                esi = esi.wrapping_add(8);
                fl_a = esi; fl_b = addo;
                fl_a = edi; fl_b = 1;
                edi = edi.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x53D002; continue; }
                pc = 0x53D029;
                continue;
            }
            0x53D029 => {
                esi = ebx.wrapping_add(0x13C);
                edi = 2;
                pc = 0x53D034;
                continue;
            }
            0x53D034 => {
                ecx = self.m.r32(esi);
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x53D043; continue; }
                pc = 0x53D03A;
                continue;
            }
            0x53D03A => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D043);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53D043); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53CFF0, 0x53D043);
                pc = 0x53D043;
                continue;
            }
            0x53D043 => {
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                fl_a = edi; fl_b = 1;
                edi = edi.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x53D034; continue; }
                pc = 0x53D04B;
                continue;
            }
            0x53D04B => {
                esi = ebx.wrapping_add(0x384);
                edi = 0x13;
                pc = 0x53D056;
                continue;
            }
            0x53D056 => {
                ecx = self.m.r32(esi);
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x53D065; continue; }
                pc = 0x53D05C;
                continue;
            }
            0x53D05C => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D065);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53D065); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53CFF0, 0x53D065);
                pc = 0x53D065;
                continue;
            }
            0x53D065 => {
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                fl_a = edi; fl_b = 1;
                edi = edi.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x53D056; continue; }
                pc = 0x53D06D;
                continue;
            }
            0x53D06D => {
                ecx = self.m.r32(ebx.wrapping_add(0x37C));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x53D080; continue; }
                pc = 0x53D077;
                continue;
            }
            0x53D077 => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D080);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53D080); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53CFF0, 0x53D080);
                pc = 0x53D080;
                continue;
            }
            0x53D080 => {
                esi = ebx.wrapping_add(0x538);
                edi = 2;
                pc = 0x53D090;
                continue;
            }
            0x53D090 => {
                ecx = self.m.r32(esi);
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x53D09F; continue; }
                pc = 0x53D096;
                continue;
            }
            0x53D096 => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D09F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53D09F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53CFF0, 0x53D09F);
                pc = 0x53D09F;
                continue;
            }
            0x53D09F => {
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                fl_a = edi; fl_b = 1;
                edi = edi.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x53D090; continue; }
                pc = 0x53D0A7;
                continue;
            }
            0x53D0A7 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x2C)); fl_b = edi;
                if fl_a == fl_b { pc = 0x53D0CE; continue; }
                pc = 0x53D0AC;
                continue;
            }
            0x53D0AC => {
                esi = ebx.wrapping_add(0x3D0);
                edi = 0x13;
                pc = 0x53D0B7;
                continue;
            }
            0x53D0B7 => {
                ecx = self.m.r32(esi);
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x53D0C6; continue; }
                pc = 0x53D0BD;
                continue;
            }
            0x53D0BD => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D0C6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53D0C6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53CFF0, 0x53D0C6);
                pc = 0x53D0C6;
                continue;
            }
            0x53D0C6 => {
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                fl_a = edi; fl_b = 1;
                edi = edi.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x53D0B7; continue; }
                pc = 0x53D0CE;
                continue;
            }
            0x53D0CE => {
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

    /// WA 0x53d0e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_53d0e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x53D0E0, 0);
        let mut pc = 0x53D0E0u32;
        loop {
            match pc {
            0x53D0E0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60AC66; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x338;
                esp = esp.wrapping_sub(0x338);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x358));
                esi = ecx;
                ecx = self.m.r32(edi.wrapping_add(4));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D114);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53D114); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53D114);
                ebp = 0x34;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                self.m.w32(esp.wrapping_add(0x1C), (ebp));
                self.m.w32(esp.wrapping_add(0x20), (0x66788C));
                self.m.w32(esp.wrapping_add(0x24), (4));
                self.m.w32(esp.wrapping_add(0x28), (0x667890));
                self.m.w32(esp.wrapping_add(0x2C), (0x2A));
                self.m.w32(esp.wrapping_add(0x30), (0x667898));
                self.m.w32(esp.wrapping_add(0x34), (0x1B));
                self.m.w32(esp.wrapping_add(0x38), (0x6678A0));
                self.m.w32(esp.wrapping_add(0x3C), (0x1E));
                self.m.w32(esp.wrapping_add(0x40), (0x6678AC));
                self.m.w32(esp.wrapping_add(0x44), (8));
                self.m.w32(esp.wrapping_add(0x48), (0x6678B8));
                self.m.w32(esp.wrapping_add(0x4C), (0x11));
                self.m.w32(esp.wrapping_add(0x50), (0x6678C0));
                self.m.w32(esp.wrapping_add(0x54), (0x16));
                self.m.w32(esp.wrapping_add(0x58), (0x6678CC));
                self.m.w32(esp.wrapping_add(0x5C), (0xE));
                self.m.w32(esp.wrapping_add(0x60), (0x6678D4));
                self.m.w32(esp.wrapping_add(0x64), (0x32));
                self.m.w32(esp.wrapping_add(0x68), (0x6678DC));
                self.m.w32(esp.wrapping_add(0x6C), (0x2E));
                self.m.w32(esp.wrapping_add(0x70), (0x6678E8));
                self.m.w32(esp.wrapping_add(0x74), (0x37));
                self.m.w32(esp.wrapping_add(0x78), (0x6678F0));
                self.m.w32(esp.wrapping_add(0x7C), (0x2D));
                self.m.w32(esp.wrapping_add(0x80), (0x6678F8));
                self.m.w32(esp.wrapping_add(0x84), (0x22));
                self.m.w32(esp.wrapping_add(0x88), (0x667904));
                self.m.w32(esp.wrapping_add(0x8C), (0x31));
                self.m.w32(esp.wrapping_add(0x90), (0x66790C));
                self.m.w32(esp.wrapping_add(0x94), (0x33));
                self.m.w32(esp.wrapping_add(0x98), (0x667918));
                self.m.w32(esp.wrapping_add(0x9C), (0x3D));
                self.m.w32(esp.wrapping_add(0xA0), (0x667920));
                self.m.w32(esp.wrapping_add(0xA4), (0x2B));
                self.m.w32(esp.wrapping_add(0xA8), (0x667928));
                self.m.w32(esp.wrapping_add(0xAC), (0x36));
                self.m.w32(esp.wrapping_add(0xB0), (0x667934));
                self.m.w32(esp.wrapping_add(0xB4), (0x35));
                self.m.w32(esp.wrapping_add(0xB8), (0x66793C));
                self.m.w32(esp.wrapping_add(0xBC), (0x1D));
                self.m.w32(esp.wrapping_add(0xC0), (0x667948));
                self.m.w32(esp.wrapping_add(0xC4), (0x1C));
                self.m.w32(esp.wrapping_add(0xC8), (0x667950));
                self.m.w32(esp.wrapping_add(0xCC), (3));
                self.m.w32(esp.wrapping_add(0xD0), (0x66795C));
                self.m.w32(esp.wrapping_add(0xD4), (0x18));
                self.m.w32(esp.wrapping_add(0xD8), (0x667964));
                self.m.w32(esp.wrapping_add(0xDC), (0x19));
                self.m.w32(esp.wrapping_add(0xE0), (0x667970));
                self.m.w32(esp.wrapping_add(0xE4), (0x2C));
                self.m.w32(esp.wrapping_add(0xE8), (0x667978));
                self.m.w32(esp.wrapping_add(0xEC), (9));
                self.m.w32(esp.wrapping_add(0xF0), (0x667980));
                self.m.w32(esp.wrapping_add(0xF4), (5));
                self.m.w32(esp.wrapping_add(0xF8), (0x667984));
                self.m.w32(esp.wrapping_add(0xFC), (0xA));
                self.m.w32(esp.wrapping_add(0x100), (0x66798C));
                self.m.w32(esp.wrapping_add(0x104), (0x3C));
                self.m.w32(esp.wrapping_add(0x108), (0x667994));
                self.m.w32(esp.wrapping_add(0x10C), (0x3B));
                self.m.w32(esp.wrapping_add(0x110), (0x66799C));
                self.m.w32(esp.wrapping_add(0x114), (0x24));
                self.m.w32(esp.wrapping_add(0x118), (0x6679A4));
                self.m.w32(esp.wrapping_add(0x11C), (0x29));
                self.m.w32(esp.wrapping_add(0x120), (0x6679AC));
                self.m.w32(esp.wrapping_add(0x124), (0x30));
                self.m.w32(esp.wrapping_add(0x128), (0x6679B4));
                edx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x12C), (0x1A));
                self.m.w32(esp.wrapping_add(0x130), (0x6679BC));
                self.m.w32(esp.wrapping_add(0x134), (0x13));
                self.m.w32(esp.wrapping_add(0x138), (0x6679C4));
                self.m.w32(esp.wrapping_add(0x13C), (0x3E));
                self.m.w32(esp.wrapping_add(0x140), (0x6679CC));
                self.m.w32(esp.wrapping_add(0x144), (0x1F));
                self.m.w32(esp.wrapping_add(0x148), (0x6679D4));
                self.m.w32(esp.wrapping_add(0x14C), (0x38));
                self.m.w32(esp.wrapping_add(0x150), (0x6679E0));
                self.m.w32(esp.wrapping_add(0x154), (0xF));
                self.m.w32(esp.wrapping_add(0x158), (0x6679EC));
                self.m.w32(esp.wrapping_add(0x15C), (0x15));
                self.m.w32(esp.wrapping_add(0x160), (0x6679F4));
                self.m.w32(esp.wrapping_add(0x164), (0x26));
                self.m.w32(esp.wrapping_add(0x168), (0x667A00));
                self.m.w32(esp.wrapping_add(0x16C), (0x14));
                self.m.w32(esp.wrapping_add(0x170), (0x667A08));
                self.m.w32(esp.wrapping_add(0x174), (0x27));
                self.m.w32(esp.wrapping_add(0x178), (0x667A10));
                self.m.w32(esp.wrapping_add(0x17C), (0xC));
                self.m.w32(esp.wrapping_add(0x180), (0x667A1C));
                self.m.w32(esp.wrapping_add(0x184), (0x39));
                self.m.w32(esp.wrapping_add(0x188), (0x667A24));
                self.m.w32(esp.wrapping_add(0x18C), (0x3A));
                self.m.w32(esp.wrapping_add(0x190), (0x667A2C));
                self.m.w32(esp.wrapping_add(0x194), (0x23));
                self.m.w32(esp.wrapping_add(0x198), (0x667A38));
                self.m.w32(esp.wrapping_add(0x19C), (1));
                self.m.w32(esp.wrapping_add(0x1A0), (0x667A44));
                self.m.w32(esp.wrapping_add(0x1A4), (7));
                self.m.w32(esp.wrapping_add(0x1A8), (0x667A4C));
                self.m.w32(esp.wrapping_add(0x1AC), (0x21));
                self.m.w32(esp.wrapping_add(0x1B0), (0x667A54));
                self.m.w32(esp.wrapping_add(0x1B4), (0x10));
                self.m.w32(esp.wrapping_add(0x1B8), (0x667A5C));
                self.m.w32(esp.wrapping_add(0x1BC), (6));
                self.m.w32(esp.wrapping_add(0x1C0), (0x667A68));
                self.m.w32(esp.wrapping_add(0x1C4), (2));
                self.m.w32(esp.wrapping_add(0x1C8), (0x667A70));
                self.m.w32(esp.wrapping_add(0x1CC), (0x12));
                self.m.w32(esp.wrapping_add(0x1D0), (0x667A7C));
                self.m.w32(esp.wrapping_add(0x1D4), (0x2F));
                self.m.w32(esp.wrapping_add(0x1D8), (0x667A88));
                self.m.w32(esp.wrapping_add(0x1DC), (0x25));
                self.m.w32(esp.wrapping_add(0x1E0), (0x667A94));
                self.m.w32(esp.wrapping_add(0x1E4), (0xB));
                self.m.w32(esp.wrapping_add(0x1E8), (0x667A9C));
                self.m.w32(esp.wrapping_add(0x1EC), (0x28));
                self.m.w32(esp.wrapping_add(0x1F0), (0x667AA4));
                self.m.w32(esp.wrapping_add(0x1F4), (0xD));
                self.m.w32(esp.wrapping_add(0x1F8), (0x667AB0));
                self.m.w32(esp.wrapping_add(0x1FC), (0x20));
                self.m.w32(esp.wrapping_add(0x200), (0x667AB4));
                self.m.w32(esp.wrapping_add(0x204), (0x17));
                self.m.w32(esp.wrapping_add(0x208), (0x667AC0));
                self.m.w32(esp.wrapping_add(0x20C), (0x44));
                self.m.w32(esp.wrapping_add(0x210), (0x667AC8));
                self.m.w32(esp.wrapping_add(0x214), (0x40));
                self.m.w32(esp.wrapping_add(0x218), (0x65BB44));
                self.m.w32(esp.wrapping_add(0x21C), (0x41));
                self.m.w32(esp.wrapping_add(0x220), (0x667AD4));
                self.m.w32(esp.wrapping_add(0x224), (0x43));
                self.m.w32(esp.wrapping_add(0x228), (0x667ADC));
                self.m.w32(esp.wrapping_add(0x22C), (0x42));
                self.m.w32(esp.wrapping_add(0x230), (0x667AE8));
                self.m.w32(esp.wrapping_add(0x234), (0x3F));
                self.m.w32(esp.wrapping_add(0x238), (0x667AF4));
                self.m.w32(esp.wrapping_add(0x23C), (edx));
                self.m.w32(esp.wrapping_add(0x240), (edx));
                eax = edi.wrapping_add(0x148);
                ecx = 0x47;
                pc = 0x53D6C1;
                continue;
            }
            0x53D6C1 => {
                self.m.w32(eax.wrapping_sub(4), (edx));
                self.m.w32(eax, (edx));
                let addo = 8;
                eax = eax.wrapping_add(8);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x53D6C1; continue; }
                pc = 0x53D6CE;
                continue;
            }
            0x53D6CE => {
                self.m.w32(esp.wrapping_add(0x14), (edx));
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x53D6D4;
                continue;
            }
            0x53D6D4 => {
                ebx = self.m.r32(esp.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x20));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x248);
                { let v = 0x667AFC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D6EB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x53D6EB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53D6EB);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x248);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D6FB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_566520(&mut r) { self.gen_bt.push(0x53D6FB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53D6FB);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x53D710; continue; }
                pc = 0x53D6FF;
                continue;
            }
            0x53D6FF => {
                edx = self.m.r32(esi);
                eax = self.m.r32(eax.wrapping_add(4));
                edx = self.m.r32(edx.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D70C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53D70C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53D70C);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x53D744; continue; }
                pc = 0x53D710;
                continue;
            }
            0x53D710 => {
                eax = esp.wrapping_add(0x244);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D71D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5666d0(&mut r) { self.gen_bt.push(0x53D71D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53D71D);
                edi = eax;
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x53D74E; continue; }
                pc = 0x53D723;
                continue;
            }
            0x53D723 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D730);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f5f80(&mut r) { self.gen_bt.push(0x53D730); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53D730);
                edx = self.m.r32(edi);
                self.m.w32(esp.wrapping_add(0x18), (eax));
                eax = self.m.r32(edx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D73E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53D73E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53D73E);
                eax = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x53D74E;
                continue;
            }
            0x53D744 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D74E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f5e80(&mut r) { self.gen_bt.push(0x53D74E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53D74E);
                pc = 0x53D74E;
                continue;
            }
            0x53D74E => {
                ecx = self.m.r32(esp.wrapping_add(0x358));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x248);
                { let v = 0x667B08; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ecx.wrapping_add(ebp.wrapping_mul(8)).wrapping_add(0x144), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D76F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x53D76F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53D76F);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x248);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D77F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_566520(&mut r) { self.gen_bt.push(0x53D77F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53D77F);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x53D794; continue; }
                pc = 0x53D783;
                continue;
            }
            0x53D783 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(eax.wrapping_add(4));
                edx = self.m.r32(edx.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D790);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53D790); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53D790);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x53D7C2; continue; }
                pc = 0x53D794;
                continue;
            }
            0x53D794 => {
                eax = esp.wrapping_add(0x244);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D7A1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5666d0(&mut r) { self.gen_bt.push(0x53D7A1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53D7A1);
                edi = eax;
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x53D7D0; continue; }
                pc = 0x53D7A7;
                continue;
            }
            0x53D7A7 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D7B4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f5f80(&mut r) { self.gen_bt.push(0x53D7B4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53D7B4);
                edx = self.m.r32(edi);
                ebx = eax;
                eax = self.m.r32(edx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D7C0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53D7C0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53D7C0);
                pc = 0x53D7CE;
                continue;
            }
            0x53D7C2 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D7CC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f5e80(&mut r) { self.gen_bt.push(0x53D7CC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53D7CC);
                ebx = eax;
                pc = 0x53D7CE;
                continue;
            }
            0x53D7CE => {
                eax = ebx;
                pc = 0x53D7D0;
                continue;
            }
            0x53D7D0 => {
                ecx = self.m.r32(esp.wrapping_add(0x358));
                self.m.w32(ecx.wrapping_add(ebp.wrapping_mul(8)).wrapping_add(0x148), (eax));
                eax = self.m.r32(esp.wrapping_add(0x14));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                ebp = self.m.r32(esp.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x1C));
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a != 0 { pc = 0x53D6D4; continue; }
                pc = 0x53D7FB;
                continue;
            }
            0x53D7FB => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x667B14;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D806);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_566520(&mut r) { self.gen_bt.push(0x53D806); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53D806);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x53D81B; continue; }
                pc = 0x53D80A;
                continue;
            }
            0x53D80A => {
                edx = self.m.r32(esi);
                eax = self.m.r32(eax.wrapping_add(4));
                edx = self.m.r32(edx.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D817);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53D817); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53D817);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x53D846; continue; }
                pc = 0x53D81B;
                continue;
            }
            0x53D81B => {
                { let v = 0x667B14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D825);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5666d0(&mut r) { self.gen_bt.push(0x53D825); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53D825);
                edi = eax;
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x53D854; continue; }
                pc = 0x53D82B;
                continue;
            }
            0x53D82B => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D838);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f5f80(&mut r) { self.gen_bt.push(0x53D838); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53D838);
                edx = self.m.r32(edi);
                ebx = eax;
                eax = self.m.r32(edx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D844);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53D844); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53D844);
                pc = 0x53D852;
                continue;
            }
            0x53D846 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D850);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f5e80(&mut r) { self.gen_bt.push(0x53D850); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53D850);
                ebx = eax;
                pc = 0x53D852;
                continue;
            }
            0x53D852 => {
                eax = ebx;
                pc = 0x53D854;
                continue;
            }
            0x53D854 => {
                ecx = self.m.r32(esp.wrapping_add(0x358));
                self.m.w32(ecx.wrapping_add(0x13C), (eax));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x667B20;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D86C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_566520(&mut r) { self.gen_bt.push(0x53D86C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53D86C);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x53D881; continue; }
                pc = 0x53D870;
                continue;
            }
            0x53D870 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(eax.wrapping_add(4));
                edx = self.m.r32(edx.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D87D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53D87D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53D87D);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x53D8AC; continue; }
                pc = 0x53D881;
                continue;
            }
            0x53D881 => {
                { let v = 0x667B20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D88B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5666d0(&mut r) { self.gen_bt.push(0x53D88B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53D88B);
                edi = eax;
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x53D8BA; continue; }
                pc = 0x53D891;
                continue;
            }
            0x53D891 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D89E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f5f80(&mut r) { self.gen_bt.push(0x53D89E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53D89E);
                edx = self.m.r32(edi);
                ebx = eax;
                eax = self.m.r32(edx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D8AA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53D8AA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53D8AA);
                pc = 0x53D8B8;
                continue;
            }
            0x53D8AC => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D8B6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f5e80(&mut r) { self.gen_bt.push(0x53D8B6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53D8B6);
                ebx = eax;
                pc = 0x53D8B8;
                continue;
            }
            0x53D8B8 => {
                eax = ebx;
                pc = 0x53D8BA;
                continue;
            }
            0x53D8BA => {
                ecx = self.m.r32(esp.wrapping_add(0x358));
                self.m.w32(ecx.wrapping_add(0x140), (eax));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x667B2C;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D8D2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_566520(&mut r) { self.gen_bt.push(0x53D8D2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53D8D2);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x53D8E7; continue; }
                pc = 0x53D8D6;
                continue;
            }
            0x53D8D6 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(eax.wrapping_add(4));
                edx = self.m.r32(edx.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D8E3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53D8E3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53D8E3);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x53D912; continue; }
                pc = 0x53D8E7;
                continue;
            }
            0x53D8E7 => {
                { let v = 0x667B2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D8F1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5666d0(&mut r) { self.gen_bt.push(0x53D8F1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53D8F1);
                edi = eax;
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x53D920; continue; }
                pc = 0x53D8F7;
                continue;
            }
            0x53D8F7 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D904);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f5f80(&mut r) { self.gen_bt.push(0x53D904); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53D904);
                edx = self.m.r32(edi);
                ebx = eax;
                eax = self.m.r32(edx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D910);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53D910); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53D910);
                pc = 0x53D91E;
                continue;
            }
            0x53D912 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D91C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f5e80(&mut r) { self.gen_bt.push(0x53D91C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53D91C);
                ebx = eax;
                pc = 0x53D91E;
                continue;
            }
            0x53D91E => {
                eax = ebx;
                pc = 0x53D920;
                continue;
            }
            0x53D920 => {
                ecx = self.m.r32(esp.wrapping_add(0x358));
                self.m.w32(ecx.wrapping_add(0x384), (eax));
                ebp = 0;
                fl_a = 0; fl_b = 0;
                let addo = 0x3AC;
                ecx = ecx.wrapping_add(0x3AC);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                pc = 0x53D939;
                continue;
            }
            0x53D939 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x248);
                { let v = 0x667B3C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D94C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x53D94C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53D94C);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x248);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D95C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_566520(&mut r) { self.gen_bt.push(0x53D95C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53D95C);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x53D971; continue; }
                pc = 0x53D960;
                continue;
            }
            0x53D960 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(eax.wrapping_add(4));
                edx = self.m.r32(edx.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D96D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53D96D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53D96D);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x53D99F; continue; }
                pc = 0x53D971;
                continue;
            }
            0x53D971 => {
                eax = esp.wrapping_add(0x244);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D97E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5666d0(&mut r) { self.gen_bt.push(0x53D97E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53D97E);
                edi = eax;
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x53D9AD; continue; }
                pc = 0x53D984;
                continue;
            }
            0x53D984 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D991);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f5f80(&mut r) { self.gen_bt.push(0x53D991); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53D991);
                edx = self.m.r32(edi);
                ebx = eax;
                eax = self.m.r32(edx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D99D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53D99D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53D99D);
                pc = 0x53D9AB;
                continue;
            }
            0x53D99F => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D9A9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f5e80(&mut r) { self.gen_bt.push(0x53D9A9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53D9A9);
                ebx = eax;
                pc = 0x53D9AB;
                continue;
            }
            0x53D9AB => {
                eax = ebx;
                pc = 0x53D9AD;
                continue;
            }
            0x53D9AD => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x248);
                { let v = 0x667B48; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ecx.wrapping_sub(0x24), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D9C7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x53D9C7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53D9C7);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x248);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D9D7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_566520(&mut r) { self.gen_bt.push(0x53D9D7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53D9D7);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x53D9EC; continue; }
                pc = 0x53D9DB;
                continue;
            }
            0x53D9DB => {
                edx = self.m.r32(esi);
                eax = self.m.r32(eax.wrapping_add(4));
                edx = self.m.r32(edx.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D9E8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53D9E8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53D9E8);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x53DA1A; continue; }
                pc = 0x53D9EC;
                continue;
            }
            0x53D9EC => {
                eax = esp.wrapping_add(0x244);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53D9F9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5666d0(&mut r) { self.gen_bt.push(0x53D9F9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53D9F9);
                edi = eax;
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x53DA28; continue; }
                pc = 0x53D9FF;
                continue;
            }
            0x53D9FF => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53DA0C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f5f80(&mut r) { self.gen_bt.push(0x53DA0C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53DA0C);
                edx = self.m.r32(edi);
                ebx = eax;
                eax = self.m.r32(edx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53DA18);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53DA18); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53DA18);
                pc = 0x53DA26;
                continue;
            }
            0x53DA1A => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53DA24);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f5e80(&mut r) { self.gen_bt.push(0x53DA24); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53DA24);
                ebx = eax;
                pc = 0x53DA26;
                continue;
            }
            0x53DA26 => {
                eax = ebx;
                pc = 0x53DA28;
                continue;
            }
            0x53DA28 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(ecx, (eax));
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                fl_a = ebp; fl_b = 9;
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x53D939; continue; }
                pc = 0x53DA41;
                continue;
            }
            0x53DA41 => {
                edi = self.m.r32(esp.wrapping_add(0x358));
                ecx = self.m.r32(edi.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x2C;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x53DAE4; continue; }
                pc = 0x53DA58;
                continue;
            }
            0x53DA58 => {
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53DA5F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x53DA5F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53DA5F);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53DA6E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x53DA6E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53DA6E);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x18), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x350), (0));
                if fl_a == 0 { pc = 0x53DA9B; continue; }
                pc = 0x53DA84;
                continue;
            }
            0x53DA84 => {
                ecx = 8;
                { let v = 0x46; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx.wrapping_add(0xC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53DA93);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x53DA93); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53DA93);
                self.m.w32(esi, (0x664144));
                pc = 0x53DA9D;
                continue;
            }
            0x53DA9B => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x53DA9D;
                continue;
            }
            0x53DA9D => {
                edi = self.m.r32(esp.wrapping_add(0x358));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x360), (0xFFFFFFFF));
                eax = self.m.r32(edi.wrapping_add(0x398));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x46; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53DACB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6910(&mut r) { self.gen_bt.push(0x53DACB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53DACB);
                ecx = self.m.r32(edi.wrapping_add(0x398));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x53DADE; continue; }
                pc = 0x53DAD5;
                continue;
            }
            0x53DAD5 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53DADE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53DADE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53DADE);
                pc = 0x53DADE;
                continue;
            }
            0x53DADE => {
                self.m.w32(edi.wrapping_add(0x398), (esi));
                pc = 0x53DAE4;
                continue;
            }
            0x53DAE4 => {
                ebp = self.m.r32(esp.wrapping_add(0x35C));
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x53DC15; continue; }
                pc = 0x53DAF3;
                continue;
            }
            0x53DAF3 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                let addo = 0x3F8;
                edi = edi.wrapping_add(0x3F8);
                fl_a = edi; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (edi));
                pc = 0x53DAFF;
                continue;
            }
            0x53DAFF => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x248);
                { let v = 0x667B3C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53DB12);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x53DB12); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53DB12);
                edx = self.m.r32(esp.wrapping_add(0x364));
                edi = self.m.r32(edx.wrapping_add(0x2C));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x248);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53DB2C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_566520(&mut r) { self.gen_bt.push(0x53DB2C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53DB2C);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x53DB42; continue; }
                pc = 0x53DB30;
                continue;
            }
            0x53DB30 => {
                edx = self.m.r32(ebp);
                eax = self.m.r32(eax.wrapping_add(4));
                edx = self.m.r32(edx.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53DB3E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53DB3E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53DB3E);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x53DB6E; continue; }
                pc = 0x53DB42;
                continue;
            }
            0x53DB42 => {
                eax = esp.wrapping_add(0x244);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53DB51);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5666d0(&mut r) { self.gen_bt.push(0x53DB51); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53DB51);
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x53DB7A; continue; }
                pc = 0x53DB57;
                continue;
            }
            0x53DB57 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53DB60);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f5f80(&mut r) { self.gen_bt.push(0x53DB60); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53DB60);
                edx = self.m.r32(esi);
                edi = eax;
                eax = self.m.r32(edx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53DB6C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53DB6C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53DB6C);
                pc = 0x53DB78;
                continue;
            }
            0x53DB6E => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53DB76);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f5e80(&mut r) { self.gen_bt.push(0x53DB76); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53DB76);
                edi = eax;
                pc = 0x53DB78;
                continue;
            }
            0x53DB78 => {
                eax = edi;
                pc = 0x53DB7A;
                continue;
            }
            0x53DB7A => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x248);
                { let v = 0x667B48; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ecx.wrapping_sub(0x24), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53DB94);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x53DB94); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53DB94);
                eax = self.m.r32(esp.wrapping_add(0x364));
                edi = self.m.r32(eax.wrapping_add(0x2C));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x248);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53DBAE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_566520(&mut r) { self.gen_bt.push(0x53DBAE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53DBAE);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x53DBC4; continue; }
                pc = 0x53DBB2;
                continue;
            }
            0x53DBB2 => {
                edx = self.m.r32(ebp);
                eax = self.m.r32(eax.wrapping_add(4));
                edx = self.m.r32(edx.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53DBC0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53DBC0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53DBC0);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x53DBF0; continue; }
                pc = 0x53DBC4;
                continue;
            }
            0x53DBC4 => {
                eax = esp.wrapping_add(0x244);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53DBD3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5666d0(&mut r) { self.gen_bt.push(0x53DBD3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53DBD3);
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x53DBFC; continue; }
                pc = 0x53DBD9;
                continue;
            }
            0x53DBD9 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53DBE2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f5f80(&mut r) { self.gen_bt.push(0x53DBE2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53DBE2);
                edx = self.m.r32(esi);
                edi = eax;
                eax = self.m.r32(edx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53DBEE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53DBEE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53DBEE);
                pc = 0x53DBFA;
                continue;
            }
            0x53DBF0 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53DBF8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f5e80(&mut r) { self.gen_bt.push(0x53DBF8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53DBF8);
                edi = eax;
                pc = 0x53DBFA;
                continue;
            }
            0x53DBFA => {
                eax = edi;
                pc = 0x53DBFC;
                continue;
            }
            0x53DBFC => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(ecx, (eax));
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                fl_a = ebx; fl_b = 9;
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x53DAFF; continue; }
                pc = 0x53DC15;
                continue;
            }
            0x53DC15 => {
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53DC1C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x53DC1C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53DC1C);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53DC2B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x53DC2B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53DC2B);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x18), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x350), (1));
                if fl_a == 0 { pc = 0x53DC68; continue; }
                pc = 0x53DC41;
                continue;
            }
            0x53DC41 => {
                ecx = 8;
                { let v = 0xB5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx.wrapping_add(9);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53DC53);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x53DC53); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53D0E0, 0x53DC53);
                ecx = self.m.r32(esp.wrapping_add(0x358));
                self.m.w32(esi, (0x664144));
                self.m.w32(ecx.wrapping_add(0x37C), (esi));
                pc = 0x53DC77;
                continue;
            }
            0x53DC68 => {
                edx = self.m.r32(esp.wrapping_add(0x358));
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(edx.wrapping_add(0x37C), (eax));
                pc = 0x53DC77;
                continue;
            }
            0x53DC77 => {
                ecx = self.m.r32(esp.wrapping_add(0x348));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x344;
                esp = esp.wrapping_add(0x344);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x53df00 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_53df00(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x53DF00, 0);
        let mut pc = 0x53DF00u32;
        loop {
            match pc {
            0x53DF00 => {
                eax = self.m.r32(esi.wrapping_add(0xE88));
                eax = eax & self.m.r32(esi.wrapping_add(0xE8C));
                fl_a = eax; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = 0xFFFFFFFF;
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0xE80), (ebx));
                self.m.w32(esi.wrapping_add(0xE84), (ebp));
                if fl_a != fl_b { pc = 0x53DF34; continue; }
                pc = 0x53DF28;
                continue;
            }
            0x53DF28 => {
                self.m.w32(esi.wrapping_add(0xE88), (ebx));
                self.m.w32(esi.wrapping_add(0xE8C), (ebp));
                pc = 0x53DF34;
                continue;
            }
            0x53DF34 => {
                ecx = ebx;
                fl_a = ecx; fl_b = self.m.r32(esi.wrapping_add(0xE88));
                ecx = ecx.wrapping_sub(self.m.r32(esi.wrapping_add(0xE88)));
                eax = ebp;
                { let c = (fl_a < fl_b) as u32; let a = eax; let b = self.m.r32(esi.wrapping_add(0xE8C)); fl_a = a; fl_b = b; fl_c = c; }
                eax = fl_a.wrapping_sub(fl_b).wrapping_sub(fl_c);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x53DF5A; continue; }
                pc = 0x53DF48;
                continue;
            }
            0x53DF48 => {
                if (fl_a as i32) < 0 { pc = 0x53DF4E; continue; }
                pc = 0x53DF4A;
                continue;
            }
            0x53DF4A => {
                fl_a = ecx & ecx; fl_b = 0;
                if true { pc = 0x53DF5A; continue; }
                pc = 0x53DF4E;
                continue;
            }
            0x53DF4E => {
                self.m.w32(esi.wrapping_add(0xE88), (ebx));
                self.m.w32(esi.wrapping_add(0xE8C), (ebp));
                pc = 0x53DF5A;
                continue;
            }
            0x53DF5A => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                edx = self.m.r32(esp.wrapping_add(0x18));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x32; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53DF6D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e1530(&mut r) { self.gen_bt.push(0x53DF6D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53DF00, 0x53DF6D);
                edi = edx;
                edx = ebx;
                fl_a = edx; fl_b = self.m.r32(esi.wrapping_add(0xE88));
                edx = edx.wrapping_sub(self.m.r32(esi.wrapping_add(0xE88)));
                ecx = ebp;
                { let c = (fl_a < fl_b) as u32; let a = ecx; let b = self.m.r32(esi.wrapping_add(0xE8C)); fl_a = a; fl_b = b; fl_c = c; }
                ecx = fl_a.wrapping_sub(fl_b).wrapping_sub(fl_c);
                self.m.w32(esp.wrapping_add(0x10), (eax));
                fl_a = ecx; fl_b = edi;
                if fl_a < fl_b { pc = 0x53DFC5; continue; }
                pc = 0x53DF87;
                continue;
            }
            0x53DF87 => {
                if fl_a > fl_b { pc = 0x53DF90; continue; }
                pc = 0x53DF89;
                continue;
            }
            0x53DF89 => {
                fl_a = edx; fl_b = eax;
                if fl_a < fl_b { pc = 0x53DFC5; continue; }
                pc = 0x53DF8D;
                continue;
            }
            0x53DF8D => {
                pc = 0x53DF90;
                continue;
            }
            0x53DF90 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(4));
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53DF99);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53DF99); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53DF00, 0x53DF99);
                eax = self.m.r32(esp.wrapping_add(0x10));
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0xE88)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0xE88), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xE88)); fl_b = addo;
                ecx = ebx;
                eax = ebp;
                { let v = (self.m.r32(esi.wrapping_add(0xE8C)).wrapping_add(edi).wrapping_add((fl_a < fl_b) as u32)); self.m.w32(esi.wrapping_add(0xE8C), v); }
                fl_a = ecx; fl_b = self.m.r32(esi.wrapping_add(0xE88));
                ecx = ecx.wrapping_sub(self.m.r32(esi.wrapping_add(0xE88)));
                { let c = (fl_a < fl_b) as u32; let a = eax; let b = self.m.r32(esi.wrapping_add(0xE8C)); fl_a = a; fl_b = b; fl_c = c; }
                eax = fl_a.wrapping_sub(fl_b).wrapping_sub(fl_c);
                fl_a = eax; fl_b = edi;
                if fl_a > fl_b { pc = 0x53DF90; continue; }
                pc = 0x53DFBD;
                continue;
            }
            0x53DFBD => {
                if fl_a < fl_b { pc = 0x53DFC5; continue; }
                pc = 0x53DFBF;
                continue;
            }
            0x53DFBF => {
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x10));
                if fl_a >= fl_b { pc = 0x53DF90; continue; }
                pc = 0x53DFC5;
                continue;
            }
            0x53DFC5 => {
                edi = self.m.r32(esp);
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

    /// WA 0x53e300 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_53e300(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x53E300, 0);
        let mut pc = 0x53E300u32;
        loop {
            match pc {
            0x53E300 => {
                ecx = self.m.r32(esp.wrapping_add(4));
                fl_a = self.m.r32(ecx.wrapping_add(0x10)); fl_b = 0;
                if fl_a == fl_b { pc = 0x53E36E; continue; }
                pc = 0x53E30A;
                continue;
            }
            0x53E30A => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x53E36E; continue; }
                pc = 0x53E30E;
                continue;
            }
            0x53E30E => {
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(8));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x53E36E; continue; }
                pc = 0x53E313;
                continue;
            }
            0x53E313 => {
                eax = eax.wrapping_mul(0x68);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x24));
                fl_a = self.m.r32(edi.wrapping_add(0x14)); fl_b = 0;
                if fl_a == fl_b { pc = 0x53E367; continue; }
                pc = 0x53E322;
                continue;
            }
            0x53E322 => {
                eax = self.m.r32(edi.wrapping_add(0x14));
                ecx = self.m.r32(eax);
                esi = eax.wrapping_add(8);
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(edx, (ecx));
                if fl_a == 0 { pc = 0x53E367; continue; }
                pc = 0x53E330;
                continue;
            }
            0x53E330 => {
                fl_a = ecx; fl_b = 0x40C;
                if fl_a > fl_b { pc = 0x53E367; continue; }
                pc = 0x53E338;
                continue;
            }
            0x53E338 => {
                eax = ecx.wrapping_sub(4);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(edx, (eax));
                if fl_a == 0 { pc = 0x53E353; continue; }
                pc = 0x53E341;
                continue;
            }
            0x53E341 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53E350);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x53E350); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53E300, 0x53E350);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x53E353;
                continue;
            }
            0x53E353 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(esp.wrapping_add(0x10));
                ecx = edi;
                self.m.w32(eax, (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53E362);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541100(&mut r) { self.gen_bt.push(0x53E362); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53E300, 0x53E362);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x53E367 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x53E36E => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x53e380 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_53e380(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x53E380, 0);
        let mut pc = 0x53E380u32;
        loop {
            match pc {
            0x53E380 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0x1C;
                esp = esp.wrapping_sub(0x1C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi.wrapping_add(0x20));
                fl_a = self.m.r32(eax.wrapping_add(0x18)); fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x53E482; continue; }
                pc = 0x53E39B;
                continue;
            }
            0x53E39B => {
                ebx = self.m.r32(esp.wrapping_add(0xC));
                pc = 0x53E39F;
                continue;
            }
            0x53E39F => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53E3A4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53e720(&mut r) { self.gen_bt.push(0x53E3A4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53E380, 0x53E3A4);
                fl_a = eax; fl_b = 0x4B;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x53E482; continue; }
                pc = 0x53E3AD;
                continue;
            }
            0x53E3AD => {
                eax = self.m.r32(esi.wrapping_add(0x20));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0x18)); fl_b = ecx;
                if fl_a == fl_b { pc = 0x53E41A; continue; }
                pc = 0x53E3B7;
                continue;
            }
            0x53E3B7 => {
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = 0;
                if fl_a != fl_b { pc = 0x53E3C1; continue; }
                pc = 0x53E3BD;
                continue;
            }
            0x53E3BD => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x53E3C9;
                continue;
            }
            0x53E3C1 => {
                eax = self.m.r32(eax.wrapping_add(0x14));
                ebx = self.m.r32(eax);
                let addo = 8;
                eax = eax.wrapping_add(8);
                fl_a = eax; fl_b = addo;
                pc = 0x53E3C9;
                continue;
            }
            0x53E3C9 => {
                edi = ebx.wrapping_add(ecx.wrapping_mul(1));
                fl_a = edi; fl_b = self.m.r32(esi.wrapping_add(0xD74));
                if fl_a > fl_b { pc = 0x53E41A; continue; }
                pc = 0x53E3D4;
                continue;
            }
            0x53E3D4 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ecx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x56C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53E3E3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x53E3E3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53E380, 0x53E3E3);
                eax = self.m.r32(esi.wrapping_add(0x20));
                ecx = self.m.r32(eax.wrapping_add(0x14));
                edx = 0;
                fl_a = 0; fl_b = 0;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = ecx; fl_b = edx;
                if fl_a == fl_b { pc = 0x53E410; continue; }
                pc = 0x53E3F2;
                continue;
            }
            0x53E3F2 => {
                ecx = self.m.r32(ecx.wrapping_add(4));
                fl_a = ecx; fl_b = edx;
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                if fl_a != fl_b { pc = 0x53E407; continue; }
                pc = 0x53E3FC;
                continue;
            }
            0x53E3FC => {
                self.m.w32(eax.wrapping_add(0x10), (edx));
                self.m.w32(eax.wrapping_add(0xC), (edx));
                self.m.w32(eax.wrapping_add(8), (edx));
                pc = 0x53E40C;
                continue;
            }
            0x53E407 => {
                fl_a = ecx; fl_b = self.m.r32(eax);
                ecx = ecx.wrapping_sub(self.m.r32(eax));
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                pc = 0x53E40C;
                continue;
            }
            0x53E40C => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(eax.wrapping_add(0x18)).wrapping_add(0xFFFFFFFF)); self.m.w32(eax.wrapping_add(0x18), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x18)); fl_b = addo;
                pc = 0x53E410;
                continue;
            }
            0x53E410 => {
                eax = self.m.r32(esi.wrapping_add(0x20));
                fl_a = self.m.r32(eax.wrapping_add(0x18)); fl_b = edx;
                ecx = edi;
                if fl_a != fl_b { pc = 0x53E3B7; continue; }
                pc = 0x53E41A;
                continue;
            }
            0x53E41A => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                edi = esi.wrapping_add(0x96C);
                edx = edi;
                self.m.w8(edx, ((ebx & 0xFF)) as u8);
                self.m.w32(esp.wrapping_add(0x24), (edx));
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esi.wrapping_add(0x56C);
                eax = esi.wrapping_add(0xD78);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax.wrapping_add(0x100), (ebx));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x1C);
                self.m.w32(esp.wrapping_add(0x2C), (0x407));
                self.m.w32(esp.wrapping_add(0x20), (ebx));
                self.m.w32(esp.wrapping_add(0x1C), (1));
                self.m.w32(esp.wrapping_add(0x24), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53E464);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_522a60(&mut r) { self.gen_bt.push(0x53E464); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53E380, 0x53E464);
                eax = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(esi);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = eax;
                eax = self.m.r32(edx.wrapping_add(0x30));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53E475);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53E475); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53E380, 0x53E475);
                ecx = self.m.r32(esi.wrapping_add(0x20));
                fl_a = self.m.r32(ecx.wrapping_add(0x18)); fl_b = 0;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x53E39F; continue; }
                pc = 0x53E482;
                continue;
            }
            0x53E482 => {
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
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x53e720 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_53e720(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x53E720, 0);
        let mut pc = 0x53E720u32;
        loop {
            match pc {
            0x53E720 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(8)); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x53E75B; continue; }
                pc = 0x53E72B;
                continue;
            }
            0x53E72B => {
                pc = 0x53E730;
                continue;
            }
            0x53E730 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x18));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53E73A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53E73A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53E720, 0x53E73A);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x53E753; continue; }
                pc = 0x53E73E;
                continue;
            }
            0x53E73E => {
                fl_a = edi; fl_b = self.m.r32(esi.wrapping_add(0xC));
                if fl_a == fl_b { pc = 0x53E753; continue; }
                pc = 0x53E743;
                continue;
            }
            0x53E743 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53E74D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53E74D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53E720, 0x53E74D);
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x53E753; continue; }
                pc = 0x53E751;
                continue;
            }
            0x53E751 => {
                ebx = eax;
                pc = 0x53E753;
                continue;
            }
            0x53E753 => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(esi.wrapping_add(8));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x53E730; continue; }
                pc = 0x53E75B;
                continue;
            }
            0x53E75B => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebx;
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

    /// WA 0x53e910 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_53e910(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x53E910, 0);
        let mut pc = 0x53E910u32;
        loop {
            match pc {
            0x53E910 => {
                eax = edi.wrapping_add(3);
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                let addo = 0x20;
                eax = eax.wrapping_add(0x20);
                fl_a = eax; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53E920);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x53E920); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53E910, 0x53E920);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53E92B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x53E92B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53E910, 0x53E92B);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                eax = esi;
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

    /// WA 0x53f0a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_53f0a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x53F0A0, 0);
        let mut pc = 0x53F0A0u32;
        loop {
            match pc {
            0x53F0A0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x2BF20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53F0AD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8786(&mut r) { self.gen_bt.push(0x53F0AD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53F0A0, 0x53F0AD);
                { let v = 0xBB8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53F0BA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8786(&mut r) { self.gen_bt.push(0x53F0BA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53F0A0, 0x53F0BA);
                { let v = 0x32; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53F0C4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8786(&mut r) { self.gen_bt.push(0x53F0C4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53F0A0, 0x53F0C4);
                edx = edx.wrapping_mul(0x64);
                ecx = eax;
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
                ecx = self.m.r32(esp.wrapping_add(0x30));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x667B88; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(esp.wrapping_add(0x3C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53F0EC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53F0EC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53F0A0, 0x53F0EC);
                let addo = 0x30;
                esp = esp.wrapping_add(0x30);
                fl_a = esp; fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x53f100 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_53f100(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x53F100, 0);
        let mut pc = 0x53F100u32;
        loop {
            match pc {
            0x53F100 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(edi.wrapping_add(0x7EF0));
                fl_a = ebx & ebx; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) < 0 { pc = 0x53F146; continue; }
                pc = 0x53F10D;
                continue;
            }
            0x53F10D => {
                eax = self.m.r32(edi.wrapping_add(0x24));
                esi = self.m.r32(eax.wrapping_add(0xEF38));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x5B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x6492D4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53F11F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53F11F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53F100, 0x53F11F);
                ecx = self.m.r32(0x64946C);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53F131);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f0a0(&mut r) { self.gen_bt.push(0x53F131); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53F100, 0x53F131);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x5D; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x6492D4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53F13A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53F13A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53F100, 0x53F13A);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x6492D4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53F143);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53F143); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53F100, 0x53F143);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x53F146;
                continue;
            }
            0x53F146 => {
                edx = self.m.r32(edi.wrapping_add(0x24));
                esi = self.m.r32(edx.wrapping_add(0xEF38));
                ebx = self.m.r32(edi.wrapping_add(0x5CC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x5B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x6492D4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53F15E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53F15E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53F100, 0x53F15E);
                eax = self.m.r32(0x64946C);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53F16F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f0a0(&mut r) { self.gen_bt.push(0x53F16F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53F100, 0x53F16F);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x5D; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x6492D4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53F178);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53F178); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53F100, 0x53F178);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x6492D4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53F181);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53F181); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53F100, 0x53F181);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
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

    /// WA 0x53f190 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_53f190(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x53F190, 0);
        let mut pc = 0x53F190u32;
        loop {
            match pc {
            0x53F190 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(0x61A2EC);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(edi.wrapping_add(0x24));
                esi = esi.wrapping_mul(0xBB8);
                fl_a = (((self.m.r8(0x6B39C2) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                ebp = self.m.r32(eax.wrapping_add(0xEF38));
                ecx = eax.wrapping_add(esi.wrapping_mul(1)).wrapping_sub(0x762);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x64D5C0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x53F1CC; continue; }
                pc = 0x53F1C0;
                continue;
            }
            0x53F1C0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x64946C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53F1C7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53F1C7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53F190, 0x53F1C7);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x53F226;
                continue;
            }
            0x53F1CC => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x3FFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53F1DD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d12f1(&mut r) { self.gen_bt.push(0x53F1DD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53F190, 0x53F1DD);
                eax = self.m.r32(0x7A0ED8);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x53F1F5; continue; }
                pc = 0x53F1E9;
                continue;
            }
            0x53F1E9 => {
                let tgt = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53F1EB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53F1EB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53F190, 0x53F1EB);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53F1F0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_592280(&mut r) { self.gen_bt.push(0x53F1F0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53F190, 0x53F1F0);
                self.m.w32(0x7A0ED8, (eax));
                pc = 0x53F1F5;
                continue;
            }
            0x53F1F5 => {
                fl_a = (((self.m.r8(0x779428) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                ecx = 0x779428;
                if fl_a == fl_b { pc = 0x53F217; continue; }
                pc = 0x53F203;
                continue;
            }
            0x53F203 => {
                edx = (self.m.r8(ecx) as u32);
                edx = (edx & !0xFF) | (((self.m.r8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x100)) as u32)) & 0xFF);
                self.m.w8(ecx, ((edx & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x53F203; continue; }
                pc = 0x53F217;
                continue;
            }
            0x53F217 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x649468);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53F223);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53F223); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53F190, 0x53F223);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x53F226;
                continue;
            }
            0x53F226 => {
                eax = self.m.r32(edi.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x53F2D3; continue; }
                pc = 0x53F232;
                continue;
            }
            0x53F232 => {
                eax = (((self.m.r8(eax.wrapping_add(esi.wrapping_mul(1)).wrapping_sub(0x768)) as u32) as u8 as i8 as i32) as u32);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x53F2D3; continue; }
                pc = 0x53F242;
                continue;
            }
            0x53F242 => {
                ecx = self.m.r32(edi.wrapping_add(0x24));
                esi = self.m.r32(ecx.wrapping_add(0xEF38));
                eax = eax.wrapping_add(eax.wrapping_mul(4));
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                fl_a = (((self.m.r8(0x6B39C2) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                eax = eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x652664; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x53F272; continue; }
                pc = 0x53F264;
                continue;
            }
            0x53F264 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x64946C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53F26B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53F26B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53F190, 0x53F26B);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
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
            0x53F272 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x3FFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53F283);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d12f1(&mut r) { self.gen_bt.push(0x53F283); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53F190, 0x53F283);
                eax = self.m.r32(0x7A0ED8);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x53F29B; continue; }
                pc = 0x53F28F;
                continue;
            }
            0x53F28F => {
                let tgt = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53F291);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53F291); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53F190, 0x53F291);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53F296);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_592280(&mut r) { self.gen_bt.push(0x53F296); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53F190, 0x53F296);
                self.m.w32(0x7A0ED8, (eax));
                pc = 0x53F29B;
                continue;
            }
            0x53F29B => {
                fl_a = (((self.m.r8(0x779428) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                ecx = 0x779428;
                if fl_a == fl_b { pc = 0x53F2C4; continue; }
                pc = 0x53F2A9;
                continue;
            }
            0x53F2A9 => {
                pc = 0x53F2B0;
                continue;
            }
            0x53F2B0 => {
                edx = (self.m.r8(ecx) as u32);
                edx = (edx & !0xFF) | (((self.m.r8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x100)) as u32)) & 0xFF);
                self.m.w8(ecx, ((edx & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x53F2B0; continue; }
                pc = 0x53F2C4;
                continue;
            }
            0x53F2C4 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x649468);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53F2D0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53F2D0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53F190, 0x53F2D0);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x53F2D3;
                continue;
            }
            0x53F2D3 => {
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

    /// WA 0x53f2e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_53f2e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x53F2E0, 0);
        let mut pc = 0x53F2E0u32;
        loop {
            match pc {
            0x53F2E0 => {
                eax = self.m.r32(ecx.wrapping_add(0x72EC));
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x72EC), (eax));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x53f300 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_53f300(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x53F300, 0);
        let mut pc = 0x53F300u32;
        loop {
            match pc {
            0x53F300 => {
                eax = self.m.r32(ecx.wrapping_add(0x72F0));
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x72F0), (eax));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x53f320 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_53f320(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x53F320, 0);
        let mut pc = 0x53F320u32;
        loop {
            match pc {
            0x53F320 => {
                eax = self.m.r32(ecx.wrapping_add(0x5CC));
                let addo = self.m.r32(ecx.wrapping_add(0x45EC));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(0x45EC)));
                fl_a = eax; fl_b = addo;
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x45EC), (eax));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x53f340 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_53f340(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x53F340, 0);
        let mut pc = 0x53F340u32;
        loop {
            match pc {
            0x53F340 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(eax.wrapping_add(0x528));
                eax = self.m.r32(ebx.wrapping_add(0x20));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = 0;
                fl_a = 0; fl_b = 0;
                edi = 0;
                fl_a = 0; fl_b = 0;
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x53F353;
                continue;
            }
            0x53F353 => {
                fl_a = edi; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x53F3C7; continue; }
                pc = 0x53F357;
                continue;
            }
            0x53F357 => {
                ecx = self.m.r32(ebx.wrapping_add(0x24));
                esi = self.m.r32(ecx.wrapping_add(edi.wrapping_mul(4)));
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x53F353; continue; }
                pc = 0x53F364;
                continue;
            }
            0x53F364 => {
                ecx = self.m.r32(esi.wrapping_add(0x30));
                eax = self.m.r32(esp.wrapping_add(0x20));
                edx = 1;
                edx = edx.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = edx; fl_b = 0;
                fl_a = eax & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x53F3AF; continue; }
                pc = 0x53F376;
                continue;
            }
            0x53F376 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x84));
                eax = eax.wrapping_sub(self.m.r32(esi.wrapping_add(0x84)));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = eax;
                eax = self.m.r32(esp.wrapping_add(0x18));
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x88));
                eax = eax.wrapping_sub(self.m.r32(esi.wrapping_add(0x88)));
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
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x53F3A4; continue; }
                pc = 0x53F39C;
                continue;
            }
            0x53F39C => {
                edx = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = ecx; fl_b = self.m.r32(edx);
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x53F3AF; continue; }
                pc = 0x53F3A4;
                continue;
            }
            0x53F3A4 => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                ebp = 1;
                self.m.w32(eax, (ecx));
                pc = 0x53F3AF;
                continue;
            }
            0x53F3AF => {
                eax = self.m.r32(ebx.wrapping_add(0x20));
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x53F3B4;
                continue;
            }
            0x53F3B4 => {
                fl_a = edi; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x53F3D4; continue; }
                pc = 0x53F3B8;
                continue;
            }
            0x53F3B8 => {
                ecx = self.m.r32(ebx.wrapping_add(0x24));
                esi = self.m.r32(ecx.wrapping_add(edi.wrapping_mul(4)));
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x53F3B4; continue; }
                pc = 0x53F3C5;
                continue;
            }
            0x53F3C5 => {
                pc = 0x53F364;
                continue;
            }
            0x53F3C7 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x53F364; continue; }
                pc = 0x53F3CB;
                continue;
            }
            0x53F3CB => {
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
            0x53F3D4 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x53F364; continue; }
                pc = 0x53F3D8;
                continue;
            }
            0x53F3D8 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebp;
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

    /// WA 0x53f3f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_53f3f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x53F3F0, 0);
        let mut pc = 0x53F3F0u32;
        loop {
            match pc {
            0x53F3F0 => {
                fl_a = esp; fl_b = 0x398;
                esp = esp.wrapping_sub(0x398);
                eax = self.m.r32(esp.wrapping_add(0x39C));
                eax = self.m.r32(eax.wrapping_add(0x528));
                ecx = self.m.r32(eax.wrapping_add(0x20));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = 0;
                fl_a = 0; fl_b = 0;
                let addo = 0x18;
                eax = eax.wrapping_add(0x18);
                fl_a = eax; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0xC), (ebp));
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x53F416;
                continue;
            }
            0x53F416 => {
                fl_a = edi; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x53F4C6; continue; }
                pc = 0x53F41E;
                continue;
            }
            0x53F41E => {
                edx = self.m.r32(eax.wrapping_add(0xC));
                esi = self.m.r32(edx.wrapping_add(edi.wrapping_mul(4)));
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = esi; fl_b = ebp;
                if fl_a == fl_b { pc = 0x53F416; continue; }
                pc = 0x53F42B;
                continue;
            }
            0x53F42B => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x53F430;
                continue;
            }
            0x53F430 => {
                fl_a = self.m.r32(esi.wrapping_add(0x30)); fl_b = 2;
                if fl_a != fl_b { pc = 0x53F494; continue; }
                pc = 0x53F436;
                continue;
            }
            0x53F436 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0xC));
                ecx = esp.wrapping_add(0x14);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53F44E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53F44E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53F3F0, 0x53F44E);
                ebx = self.m.r32(esp.wrapping_add(0x14));
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x3B0));
                if fl_a == fl_b { pc = 0x53F494; continue; }
                pc = 0x53F45B;
                continue;
            }
            0x53F45B => {
                eax = self.m.r32(esp.wrapping_add(0x3B4));
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x84));
                eax = eax.wrapping_sub(self.m.r32(esi.wrapping_add(0x84)));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = eax;
                eax = self.m.r32(esp.wrapping_add(0x3B8));
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x88));
                eax = eax.wrapping_sub(self.m.r32(esi.wrapping_add(0x88)));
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
                fl_a = ecx; fl_b = ebp;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x53F48E; continue; }
                pc = 0x53F487;
                continue;
            }
            0x53F487 => {
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 0;
                if fl_a != fl_b { pc = 0x53F494; continue; }
                pc = 0x53F48E;
                continue;
            }
            0x53F48E => {
                self.m.w32(esp.wrapping_add(0x10), (ebx));
                ebp = ecx;
                pc = 0x53F494;
                continue;
            }
            0x53F494 => {
                eax = self.m.r32(esp.wrapping_add(0x3AC));
                eax = self.m.r32(eax.wrapping_add(0x528));
                ecx = self.m.r32(eax.wrapping_add(0x20));
                let addo = 0x18;
                eax = eax.wrapping_add(0x18);
                fl_a = eax; fl_b = addo;
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x53F4B0;
                continue;
            }
            0x53F4B0 => {
                fl_a = edi; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x53F4DC; continue; }
                pc = 0x53F4B4;
                continue;
            }
            0x53F4B4 => {
                edx = self.m.r32(eax.wrapping_add(0xC));
                esi = self.m.r32(edx.wrapping_add(edi.wrapping_mul(4)));
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x53F4B0; continue; }
                pc = 0x53F4C1;
                continue;
            }
            0x53F4C1 => {
                pc = 0x53F430;
                continue;
            }
            0x53F4C6 => {
                fl_a = esi; fl_b = ebp;
                if fl_a != fl_b { pc = 0x53F42B; continue; }
                pc = 0x53F4CE;
                continue;
            }
            0x53F4CE => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x398;
                esp = esp.wrapping_add(0x398);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x53F4DC => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x53F430; continue; }
                pc = 0x53F4E4;
                continue;
            }
            0x53F4E4 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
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

    /// WA 0x53f500 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_53f500(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x53F500, 0);
        let mut pc = 0x53F500u32;
        loop {
            match pc {
            0x53F500 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0xC));
                ecx = self.m.r32(ebx);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x14));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esp.wrapping_add(0x10));
                eax = self.m.r32(eax);
                { let v = 0x1806; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi, (ecx));
                ecx = self.m.r32(edi.wrapping_add(0x528));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 5;
                self.m.w32(ebp, (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53F532);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb890(&mut r) { self.gen_bt.push(0x53F532); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53F500, 0x53F532);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x53F53E; continue; }
                pc = 0x53F536;
                continue;
            }
            0x53F536 => {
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
            0x53F53E => {
                edx = self.m.r32(esi);
                eax = self.m.r32(ebp);
                ecx = self.m.r32(edi.wrapping_add(0x528));
                { let v = 0x1806; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x80000;
                edx = edx.wrapping_add(0x80000);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 5;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53F561);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb890(&mut r) { self.gen_bt.push(0x53F561); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53F500, 0x53F561);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x53F5A2; continue; }
                pc = 0x53F565;
                continue;
            }
            0x53F565 => {
                edx = self.m.r32(edi.wrapping_add(0x5E0));
                eax = self.m.r32(esi);
                fl_a = edx; fl_b = 0x40;
                edx = edx.wrapping_sub(0x40);
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x53F536; continue; }
                pc = 0x53F577;
                continue;
            }
            0x53F577 => {
                ecx = self.m.r32(ebp);
                edx = self.m.r32(edi.wrapping_add(0x528));
                let addo = 0x80000;
                eax = eax.wrapping_add(0x80000);
                fl_a = eax; fl_b = addo;
                { let v = 0x1806; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi, (eax));
                let addo = 0x80000;
                eax = eax.wrapping_add(0x80000);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 5;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53F59E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb890(&mut r) { self.gen_bt.push(0x53F59E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53F500, 0x53F59E);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x53F565; continue; }
                pc = 0x53F5A2;
                continue;
            }
            0x53F5A2 => {
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x53F5C1; continue; }
                pc = 0x53F5A9;
                continue;
            }
            0x53F5A9 => {
                eax = self.m.r32(ebp);
                edx = self.m.r32(esi);
                ecx = self.m.r32(esp.wrapping_add(0x10));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ecx, (eax));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebx, (edx));
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x53F5C1 => {
                eax = self.m.r32(ebx);
                esi = self.m.r32(esp.wrapping_add(0x10));
                ecx = self.m.r32(esi);
                edx = self.m.r32(edi.wrapping_add(0x528));
                { let v = 0x1806; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = 0x80000;
                eax = eax.wrapping_sub(0x80000);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 5;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53F5E6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb890(&mut r) { self.gen_bt.push(0x53F5E6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53F500, 0x53F5E6);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x53F623; continue; }
                pc = 0x53F5EA;
                continue;
            }
            0x53F5EA => {
                pc = 0x53F5F0;
                continue;
            }
            0x53F5F0 => {
                eax = self.m.r32(ebx);
                fl_a = eax; fl_b = 0xFF000000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x53F623; continue; }
                pc = 0x53F5F9;
                continue;
            }
            0x53F5F9 => {
                let addo = 0xFFF80000;
                eax = eax.wrapping_add(0xFFF80000);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebx, (eax));
                ecx = self.m.r32(esi);
                edx = self.m.r32(edi.wrapping_add(0x528));
                { let v = 0x1806; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = 0x80000;
                eax = eax.wrapping_sub(0x80000);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 5;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53F61F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb890(&mut r) { self.gen_bt.push(0x53F61F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53F500, 0x53F61F);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x53F5F0; continue; }
                pc = 0x53F623;
                continue;
            }
            0x53F623 => {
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
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x53f630 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_53f630(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x53F630, 0);
        let mut pc = 0x53F630u32;
        loop {
            match pc {
            0x53F630 => {
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x18));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x18));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                eax = self.m.r32(edi.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0xFFFFFFFF;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x53F67F; continue; }
                pc = 0x53F64D;
                continue;
            }
            0x53F64D => {
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                edx = self.m.r32(esp.wrapping_add(0x28));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x53F320; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x13; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1D; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x18; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53F66C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f8a0(&mut r) { self.gen_bt.push(0x53F66C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53F630, 0x53F66C);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                ecx = (ecx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                eax = ecx;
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
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x53F67F => {
                self.m.w32(esp.wrapping_add(0x24), (0));
                pc = 0x53F687;
                continue;
            }
            0x53F687 => {
                eax = self.m.r32(edi.wrapping_add(0x5CC));
                let addo = self.m.r32(edi.wrapping_add(0x45EC));
                eax = eax.wrapping_add(self.m.r32(edi.wrapping_add(0x45EC)));
                fl_a = eax; fl_b = addo;
                ecx = self.m.r32(edi.wrapping_add(0x77C0));
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(edi.wrapping_add(0x45EC), (eax));
                eax = (eax & 0xFFFF);
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = 0x40;
                ecx = ecx.wrapping_sub(0x40);
                { let n = ((edx as u64) << 32) | eax as u64; let d = ecx as u64; if d == 0 { return Err(Gap::Insn(0x53F6B2)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                ecx = 0x780;
                let addo = 0x20;
                edx = edx.wrapping_add(0x20);
                fl_a = edx; fl_b = addo;
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                self.m.w32(ebp, (edx));
                eax = self.m.r32(edi.wrapping_add(0x5CC));
                let addo = self.m.r32(edi.wrapping_add(0x45EC));
                eax = eax.wrapping_add(self.m.r32(edi.wrapping_add(0x45EC)));
                fl_a = eax; fl_b = addo;
                edx = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(edi.wrapping_add(0x777C)); fl_b = edx;
                self.m.w32(edi.wrapping_add(0x45EC), (eax));
                eax = (eax & 0xFFFF);
                if fl_a != fl_b { pc = 0x53F6F1; continue; }
                pc = 0x53F6EC;
                continue;
            }
            0x53F6EC => {
                ecx = 0x1E0;
                pc = 0x53F6F1;
                continue;
            }
            0x53F6F1 => {
                { let n = ((edx as u64) << 32) | eax as u64; let d = ecx as u64; if d == 0 { return Err(Gap::Insn(0x53F6F1)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                eax = esp.wrapping_add(0x14);
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                self.m.w32(ebx, (edx));
                edx = self.m.r32(esp.wrapping_add(0x28));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x30);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53F70D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f500(&mut r) { self.gen_bt.push(0x53F70D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53F630, 0x53F70D);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x53F755; continue; }
                pc = 0x53F711;
                continue;
            }
            0x53F711 => {
                fl_a = self.m.r32(esp.wrapping_add(0x2C)); fl_b = 0;
                esi = self.m.r32(esp.wrapping_add(0x20));
                if fl_a == fl_b { pc = 0x53F741; continue; }
                pc = 0x53F71C;
                continue;
            }
            0x53F71C => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                { let v = 0x21C04; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x1C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53F733);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f340(&mut r) { self.gen_bt.push(0x53F733); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53F630, 0x53F733);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x53F741; continue; }
                pc = 0x53F737;
                continue;
            }
            0x53F737 => {
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = 0x400000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x53F755; continue; }
                pc = 0x53F741;
                continue;
            }
            0x53F741 => {
                eax = self.m.r32(edi.wrapping_add(0x5E0));
                fl_a = eax; fl_b = 0x20;
                eax = eax.wrapping_sub(0x20);
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                fl_a = esi; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x53F755; continue; }
                pc = 0x53F751;
                continue;
            }
            0x53F751 => {
                fl_a = esi & esi; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x53F775; continue; }
                pc = 0x53F755;
                continue;
            }
            0x53F755 => {
                eax = self.m.r32(esp.wrapping_add(0x24));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x4B;
                self.m.w32(esp.wrapping_add(0x24), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x53F687; continue; }
                pc = 0x53F769;
                continue;
            }
            0x53F769 => {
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
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x53F775 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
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

    /// WA 0x53f790 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_53f790(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x53F790, 0);
        let mut pc = 0x53F790u32;
        loop {
            match pc {
            0x53F790 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x10));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x10));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 9; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 9; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53F7B0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f8a0(&mut r) { self.gen_bt.push(0x53F7B0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53F790, 0x53F7B0);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x53F894; continue; }
                pc = 0x53F7B8;
                continue;
            }
            0x53F7B8 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 9; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 9; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53F7CC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f8a0(&mut r) { self.gen_bt.push(0x53F7CC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53F790, 0x53F7CC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x53F894; continue; }
                pc = 0x53F7D4;
                continue;
            }
            0x53F7D4 => {
                fl_a = self.m.r32(esi.wrapping_add(0x777C)); fl_b = eax;
                if fl_a == fl_b { pc = 0x53F847; continue; }
                pc = 0x53F7DC;
                continue;
            }
            0x53F7DC => {
                eax = self.m.r32(esi.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x2B;
                eax = self.m.r32(esi.wrapping_add(0x77C0));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x53F826; continue; }
                pc = 0x53F7EE;
                continue;
            }
            0x53F7EE => {
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(edi, (eax));
                ecx = self.m.r32(esi.wrapping_add(0x5E4));
                let addo = 0x40;
                ecx = ecx.wrapping_add(0x40);
                fl_a = ecx; fl_b = addo;
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                self.m.w32(ebx, (ecx));
                { let v = 0x71C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x4624), (6));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53F81A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x53F81A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53F790, 0x53F81A);
                self.m.w32(esi.wrapping_add(0x7EF4), (eax));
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
            0x53F826 => {
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(edi, (eax));
                edx = self.m.r32(esi.wrapping_add(0x5E4));
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                fl_a = edx; fl_b = 0x10000;
                edx = edx.wrapping_sub(0x10000);
                self.m.w32(ebx, (edx));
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
            0x53F847 => {
                ecx = esi;
                let tgt = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53F84B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53F84B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53F790, 0x53F84B);
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                edx = 0;
                fl_a = 0; fl_b = 0;
                { let n = ((edx as u64) << 32) | eax as u64; let d = self.m.r32(esi.wrapping_add(0x77C0)) as u64; if d == 0 { return Err(Gap::Insn(0x53F852)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                self.m.w32(edi, (edx));
                eax = self.m.r32(esi.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x2A;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x53F88E; continue; }
                pc = 0x53F869;
                continue;
            }
            0x53F869 => {
                fl_a = ebp; fl_b = 0x53F2E0;
                if fl_a == fl_b { pc = 0x53F88E; continue; }
                pc = 0x53F871;
                continue;
            }
            0x53F871 => {
                eax = self.m.r32(esi.wrapping_add(0x77C4));
                eax = eax.wrapping_mul(0xFFFF0000);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(ebx, (eax));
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
            0x53F88E => {
                self.m.w32(ebx, (0xFFF90000));
                pc = 0x53F894;
                continue;
            }
            0x53F894 => {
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
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x53f8a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_53f8a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x53F8A0, 0);
        let mut pc = 0x53F8A0u32;
        loop {
            match pc {
            0x53F8A0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B6D0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x28;
                esp = esp.wrapping_sub(0x28);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x3C));
                eax = self.m.r32(ebx.wrapping_add(0x5E0));
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x4C));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x4C)));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x24), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53F8D5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x53F8D5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53F8A0, 0x53F8D5);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = 0;
                fl_a = 0; fl_b = 0;
                esi = eax;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53F8E5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x53F8E5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53F8A0, 0x53F8E5);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x34), (esi));
                fl_a = esi; fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x40), (ebp));
                if fl_a == fl_b { pc = 0x53F915; continue; }
                pc = 0x53F8F4;
                continue;
            }
            0x53F8F4 => {
                eax = self.m.r32(ebx.wrapping_add(0x77C0));
                edi = self.m.r32(ebx.wrapping_add(0x77C4));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_add(1);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53F909);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x53F909); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53F8A0, 0x53F909);
                self.m.w32(esi, (0x664118));
                self.m.w32(esp.wrapping_add(0x28), (esi));
                pc = 0x53F919;
                continue;
            }
            0x53F915 => {
                self.m.w32(esp.wrapping_add(0x28), (ebp));
                pc = 0x53F919;
                continue;
            }
            0x53F919 => {
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x44), (0xFFFFFFFF));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53F928);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x53F928); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53F8A0, 0x53F928);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53F936);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x53F936); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53F8A0, 0x53F936);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x34), (esi));
                fl_a = esi; fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x40), (1));
                if fl_a == fl_b { pc = 0x53F96C; continue; }
                pc = 0x53F949;
                continue;
            }
            0x53F949 => {
                eax = self.m.r32(ebx.wrapping_add(0x77C4));
                edi = self.m.r32(ebx.wrapping_add(0x77C0));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53F960);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x53F960); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53F8A0, 0x53F960);
                self.m.w32(esi, (0x664118));
                self.m.w32(esp.wrapping_add(0x24), (esi));
                pc = 0x53F970;
                continue;
            }
            0x53F96C => {
                self.m.w32(esp.wrapping_add(0x24), (ebp));
                pc = 0x53F970;
                continue;
            }
            0x53F970 => {
                eax = self.m.r32(esp.wrapping_add(0x28));
                self.m.w32(esp.wrapping_add(0x40), (0xFFFFFFFF));
                ebp = self.m.r32(eax.wrapping_add(8));
                eax = self.m.r32(eax.wrapping_add(0x10));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = self.m.r32(esp.wrapping_add(0x24));
                ecx = self.m.r32(eax.wrapping_add(8));
                edx = self.m.r32(eax.wrapping_add(0x10));
                eax = self.m.r32(ebx.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x38;
                self.m.w32(esp.wrapping_add(0x2C), (ecx));
                self.m.w32(esp.wrapping_add(0x18), (edx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x53F9CA; continue; }
                pc = 0x53F9A4;
                continue;
            }
            0x53F9A4 => {
                eax = self.m.r32(ebx.wrapping_add(0x77C0));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = self.m.r32(ebx.wrapping_add(0x77C4));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (eax));
                pc = 0x53F9CA;
                continue;
            }
            0x53F9CA => {
                ecx = self.m.r32(ebx.wrapping_add(0x20));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x50));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53F9D4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53F9D4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53F8A0, 0x53F9D4);
                ecx = self.m.r32(ebx.wrapping_add(0x77C4));
                edx = self.m.r32(ebx.wrapping_add(0x77C0));
                esi = self.m.r32(esp.wrapping_add(0x28));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53F9F8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6910(&mut r) { self.gen_bt.push(0x53F9F8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53F8A0, 0x53F9F8);
                eax = self.m.r32(ebx.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD963)) as u32)) & 0xFF); fl_b = ((2) & 0xFF);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                edx = 0;
                fl_a = 0; fl_b = 0;
                ecx = ecx & 0x20;
                fl_a = ecx; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x26;
                eax = self.m.r32(ebx.wrapping_add(0x528));
                edx = (edx & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                fl_a = 0; fl_b = edx;
                edx = 0u32.wrapping_sub(edx);
                edx = edx & 0x40;
                fl_a = edx; fl_b = 0;
                ecx = ecx | edx;
                fl_a = ecx; fl_b = 0;
                ecx = ecx | 0x1804;
                fl_a = ecx; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53FA37);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb7b0(&mut r) { self.gen_bt.push(0x53FA37); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53F8A0, 0x53FA37);
                esi = self.m.r32(esp.wrapping_add(0x48));
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebx.wrapping_add(0x5E0)); fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x53FAE2; continue; }
                pc = 0x53FA49;
                continue;
            }
            0x53FA49 => {
                let addo = 0xFFFFFFFF;
                ebp = ebp.wrapping_add(0xFFFFFFFF);
                fl_a = ebp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x30), (ebp));
                pc = 0x53FA50;
                continue;
            }
            0x53FA50 => {
                ecx = edi;
                ecx = ecx & 7;
                fl_a = ecx; fl_b = 0;
                ebx = (ebx & !0xFF) | ((1) & 0xFF);
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_shl((ecx & 0xFF) & 31)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                ecx = self.m.r32(esp.wrapping_add(0x48));
                ecx = self.m.r32(ecx.wrapping_add(0x77C0));
                eax = edi;
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x2C));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x2C)));
                fl_a = eax; fl_b = addo;
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x54));
                ecx = ecx.wrapping_sub(self.m.r32(esp.wrapping_add(0x54)));
                self.m.w32(esp.wrapping_add(0x1C), (ebp));
                if (fl_a.wrapping_sub(fl_b) as i32) < 0 { pc = 0x53FAC1; continue; }
                pc = 0x53FA78;
                continue;
            }
            0x53FA78 => {
                ebp = self.m.r32(esp.wrapping_add(0x54));
                pc = 0x53FA80;
                continue;
            }
            0x53FA80 => {
                fl_a = (((edx & 0xFF) & 7) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x53FA96; continue; }
                pc = 0x53FA85;
                continue;
            }
            0x53FA85 => {
                esi = 1;
                ecx = ebp;
                esi = esi.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = esi; fl_b = 0;
                fl_a = esi; fl_b = 1;
                esi = esi.wrapping_sub(1);
                let addo = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x1C)).wrapping_add(1)); self.m.w32(esp.wrapping_add(0x1C), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = addo;
                pc = 0x53FA96;
                continue;
            }
            0x53FA96 => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = self.m.r32(ecx) & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x53FAA2; continue; }
                pc = 0x53FA9E;
                continue;
            }
            0x53FA9E => {
                { let v = ((self.m.r8(eax) as u32) | (ebx & 0xFF)) as u8; self.m.w8(eax, v); }
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = 0;
                pc = 0x53FAA8;
                continue;
            }
            0x53FAA2 => {
                ecx = (ecx & !0xFF) | (((ebx & 0xFF)) & 0xFF);
                ecx = (ecx & !0xFF) | ((!(ecx & 0xFF)) & 0xFF);
                { let v = ((self.m.r8(eax) as u32) & (ecx & 0xFF)) as u8; self.m.w8(eax, v); }
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = 0;
                pc = 0x53FAA8;
                continue;
            }
            0x53FAA8 => {
                ecx = self.m.r32(esp.wrapping_add(0x48));
                ecx = self.m.r32(ecx.wrapping_add(0x77C0));
                let addo = self.m.r32(esp.wrapping_add(0x18));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x18)));
                fl_a = eax; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = ecx; fl_b = ebp;
                ecx = ecx.wrapping_sub(ebp);
                let addo = esi;
                esi = esi.wrapping_add(esi);
                fl_a = esi; fl_b = addo;
                fl_a = edx; fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x53FA80; continue; }
                pc = 0x53FAC1;
                continue;
            }
            0x53FAC1 => {
                ebp = self.m.r32(esp.wrapping_add(0x30));
                let addo = self.m.r32(esp.wrapping_add(0x14));
                ebp = ebp.wrapping_add(self.m.r32(esp.wrapping_add(0x14)));
                fl_a = ebp; fl_b = addo;
                edx = self.m.r32(esp.wrapping_add(0x48));
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(edx.wrapping_add(0x5E0));
                self.m.w32(esp.wrapping_add(0x30), (ebp));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x53FA50; continue; }
                pc = 0x53FAE0;
                continue;
            }
            0x53FAE0 => {
                pc = 0x53FAE6;
                continue;
            }
            0x53FAE2 => {
                ebx = (ebx & !0xFF) | (((self.m.r8(esp.wrapping_add(0x48)) as u32)) & 0xFF);
                pc = 0x53FAE6;
                continue;
            }
            0x53FAE6 => {
                ebp = self.m.r32(esp.wrapping_add(0x2C));
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                eax = self.m.r32(esp.wrapping_add(0x48));
                ecx = self.m.r32(eax.wrapping_add(0x77C0));
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x54));
                ecx = ecx.wrapping_sub(self.m.r32(esp.wrapping_add(0x54)));
                if (fl_a.wrapping_sub(fl_b) as i32) < 0 { pc = 0x53FC08; continue; }
                pc = 0x53FB08;
                continue;
            }
            0x53FB08 => {
                pc = 0x53FB10;
                continue;
            }
            0x53FB10 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x20)); fl_b = edx;
                edi = ebp.wrapping_sub(1);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x53FB72; continue; }
                pc = 0x53FB1B;
                continue;
            }
            0x53FB1B => {
                pc = 0x53FB20;
                continue;
            }
            0x53FB20 => {
                fl_a = (((edx & 0xFF) & 7) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x53FB3C; continue; }
                pc = 0x53FB25;
                continue;
            }
            0x53FB25 => {
                ecx = self.m.r32(esp.wrapping_add(0x58));
                esi = 1;
                esi = esi.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = esi; fl_b = 0;
                eax = (eax & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                ebx = (ebx & !0xFF) | ((1) & 0xFF);
                fl_a = esi; fl_b = 1;
                esi = esi.wrapping_sub(1);
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                pc = 0x53FB40;
                continue;
            }
            0x53FB3C => {
                eax = (eax & !0xFF) | (((self.m.r8(esp.wrapping_add(0x12)) as u32)) & 0xFF);
                pc = 0x53FB40;
                continue;
            }
            0x53FB40 => {
                fl_a = self.m.r32(edi) & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x53FB52; continue; }
                pc = 0x53FB44;
                continue;
            }
            0x53FB44 => {
                fl_a = (((self.m.r8(edi.wrapping_add(4)) as u32) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x53FB52; continue; }
                pc = 0x53FB49;
                continue;
            }
            0x53FB49 => {
                { let v = ((self.m.r8(edi) as u32) | (ebx & 0xFF)) as u8; self.m.w8(edi, v); }
                fl_a = (((self.m.r8(edi) as u32)) & 0xFF); fl_b = 0;
                let addo = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x14)).wrapping_add(1)); self.m.w32(esp.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = addo;
                pc = 0x53FB58;
                continue;
            }
            0x53FB52 => {
                ecx = (ecx & !0xFF) | (((ebx & 0xFF)) & 0xFF);
                ecx = (ecx & !0xFF) | ((!(ecx & 0xFF)) & 0xFF);
                { let v = ((self.m.r8(edi) as u32) & (ecx & 0xFF)) as u8; self.m.w8(edi, v); }
                fl_a = (((self.m.r8(edi) as u32)) & 0xFF); fl_b = 0;
                pc = 0x53FB58;
                continue;
            }
            0x53FB58 => {
                ecx = esi;
                fl_c = (ecx >> (31 - 1)) & 1;
                ecx = (ecx >> (0x1F & 31));
                fl_a = ecx; fl_b = 0;
                let addo = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF).wrapping_add((eax & 0xFF))) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = addo;
                let addo = (((eax & 0xFF)) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_add((eax & 0xFF))) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                let addo = esi;
                esi = esi.wrapping_add(esi);
                fl_a = esi; fl_b = addo;
                let addo = (((ebx & 0xFF)) & 0xFF);
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add((ebx & 0xFF))) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = addo;
                fl_a = edx; fl_b = self.m.r32(esp.wrapping_add(0x20));
                self.m.w8(esp.wrapping_add(0x12), ((ecx & 0xFF)) as u8);
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x53FB20; continue; }
                pc = 0x53FB72;
                continue;
            }
            0x53FB72 => {
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                edi = edx;
                edi = edi & 7;
                fl_a = edi; fl_b = 0;
                eax = edx;
                ecx = edi;
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                ebx = (ebx & !0xFF) | ((1) & 0xFF);
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_shl((ecx & 0xFF) & 31)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                ecx = (ecx & !0xFF) | (((self.m.r8(eax.wrapping_add(ebp.wrapping_mul(1))) as u32)) & 0xFF);
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
                self.m.w8(esp.wrapping_add(0x13), ((ecx & 0xFF)) as u8);
                fl_a = (((ebx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x53FBE3; continue; }
                pc = 0x53FB92;
                continue;
            }
            0x53FB92 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF) | 0xFF) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                ecx = edi;
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_shl((ecx & 0xFF) & 31)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                edx = !edx;
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                { let v = (self.m.r32(esp.wrapping_add(0x14)).wrapping_add(edx)); self.m.w32(esp.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = addo;
                ebx = (ebx & !0xFF) | (((ebx & 0xFF) | (self.m.r8(esp.wrapping_add(0x13)) as u32)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                edi = self.m.r32(esp.wrapping_add(0x14));
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = ((0xFF) & 0xFF);
                self.m.w8(eax, ((ebx & 0xFF)) as u8);
                if fl_a != fl_b { pc = 0x53FBC7; continue; }
                pc = 0x53FBB1;
                continue;
            }
            0x53FBB1 => {
                fl_a = eax; fl_b = ebp;
                if fl_a <= fl_b { pc = 0x53FBC3; continue; }
                pc = 0x53FBB5;
                continue;
            }
            0x53FBB5 => {
                self.m.w8(eax, (0) as u8);
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                fl_a = edi; fl_b = 8;
                edi = edi.wrapping_sub(8);
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = ((0xFF) & 0xFF);
                if fl_a == fl_b { pc = 0x53FBB1; continue; }
                pc = 0x53FBC3;
                continue;
            }
            0x53FBC3 => {
                self.m.w32(esp.wrapping_add(0x14), (edi));
                pc = 0x53FBC7;
                continue;
            }
            0x53FBC7 => {
                ebx = (ebx & !0xFF) | ((0x80) & 0xFF);
                fl_a = (((self.m.r8(eax) as u32) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x53FBE3; continue; }
                pc = 0x53FBCD;
                continue;
            }
            0x53FBCD => {
                pc = 0x53FBD0;
                continue;
            }
            0x53FBD0 => {
                edx = (edx & !0xFF) | (((ebx & 0xFF)) & 0xFF);
                edx = (edx & !0xFF) | ((!(edx & 0xFF)) & 0xFF);
                { let v = ((self.m.r8(eax) as u32) & (edx & 0xFF)) as u8; self.m.w8(eax, v); }
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = 0;
                fl_c = ((((ebx & 0xFF)) & 0xFF) >> (1 - 1)) & 1;
                ebx = (ebx & !0xFF) | ((((((ebx & 0xFF)) & 0xFF) >> (1 & 31))) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = edi; fl_b = 1;
                edi = edi.wrapping_sub(1);
                fl_a = (((self.m.r8(eax) as u32) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x53FBD0; continue; }
                pc = 0x53FBDF;
                continue;
            }
            0x53FBDF => {
                self.m.w32(esp.wrapping_add(0x14), (edi));
                pc = 0x53FBE3;
                continue;
            }
            0x53FBE3 => {
                ecx = self.m.r32(esp.wrapping_add(0x48));
                eax = self.m.r32(esp.wrapping_add(0x1C));
                edx = self.m.r32(ecx.wrapping_add(0x77C0));
                fl_a = edx; fl_b = self.m.r32(esp.wrapping_add(0x54));
                edx = edx.wrapping_sub(self.m.r32(esp.wrapping_add(0x54)));
                let addo = self.m.r32(esp.wrapping_add(0x18));
                ebp = ebp.wrapping_add(self.m.r32(esp.wrapping_add(0x18)));
                fl_a = ebp; fl_b = addo;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = edx;
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x53FB10; continue; }
                pc = 0x53FC08;
                continue;
            }
            0x53FC08 => {
                fl_a = self.m.r32(esp.wrapping_add(0x6C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x53FDE8; continue; }
                pc = 0x53FC13;
                continue;
            }
            0x53FC13 => {
                esi = self.m.r32(esp.wrapping_add(0x48));
                ecx = self.m.r32(esi.wrapping_add(0x528));
                edx = self.m.r32(ecx.wrapping_add(0x20));
                let addo = 0x18;
                ecx = ecx.wrapping_add(0x18);
                fl_a = ecx; fl_b = addo;
                edi = 0;
                fl_a = 0; fl_b = 0;
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x53FC27;
                continue;
            }
            0x53FC27 => {
                fl_a = edi; fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x53FC3E; continue; }
                pc = 0x53FC2B;
                continue;
            }
            0x53FC2B => {
                eax = self.m.r32(ecx.wrapping_add(0xC));
                eax = self.m.r32(eax.wrapping_add(edi.wrapping_mul(4)));
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x53FC27; continue; }
                pc = 0x53FC38;
                continue;
            }
            0x53FC38 => {
                self.m.w32(esp.wrapping_add(0x58), (edi));
                pc = 0x53FC50;
                continue;
            }
            0x53FC3E => {
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x58), (edi));
                if fl_a == 0 { pc = 0x53FDE8; continue; }
                pc = 0x53FC4A;
                continue;
            }
            0x53FC4A => {
                pc = 0x53FC50;
                continue;
            }
            0x53FC50 => {
                ecx = self.m.r32(eax.wrapping_add(0x30));
                let addo = 0xFFFFFFFE;
                ecx = ecx.wrapping_add(0xFFFFFFFE);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 0xF;
                if fl_a > fl_b { pc = 0x53FDAC; continue; }
                pc = 0x53FC5F;
                continue;
            }
            0x53FC5F => {
                ecx = (self.m.r8(ecx.wrapping_add(0x53FFA4)) as u32);
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x53FF98));
                continue;
            }
            0x53FC6D => {
                edx = self.m.r32(esi.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x2C;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x53FDAC; continue; }
                pc = 0x53FC7D;
                continue;
            }
            0x53FC7D => {
                ecx = self.m.r32(eax.wrapping_add(0x88));
                eax = (((self.m.r16(eax.wrapping_add(0x86)) as u32) as u16 as i16 as i32) as u32);
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x5C));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x5C)));
                self.m.w32(esp.wrapping_add(0x34), (ecx));
                fl_a = eax; fl_b = 0x40;
                eax = eax.wrapping_sub(0x40);
                ebp = eax;
                ebp = ebp.wrapping_mul(self.m.r32(esp.wrapping_add(0x18)));
                let addo = self.m.r32(esp.wrapping_add(0x2C));
                ebp = ebp.wrapping_add(self.m.r32(esp.wrapping_add(0x2C)));
                fl_a = ebp; fl_b = addo;
                ecx = 0x80;
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                self.m.w32(esp.wrapping_add(0x30), (ecx));
                pc = 0x53FCB0;
                continue;
            }
            0x53FCB0 => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x53FD92; continue; }
                pc = 0x53FCB8;
                continue;
            }
            0x53FCB8 => {
                edx = self.m.r32(esi.wrapping_add(0x77C0));
                fl_a = edx; fl_b = self.m.r32(esp.wrapping_add(0x54));
                edx = edx.wrapping_sub(self.m.r32(esp.wrapping_add(0x54)));
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x53FD92; continue; }
                pc = 0x53FCCA;
                continue;
            }
            0x53FCCA => {
                edx = self.m.r32(esi.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x2C;
                eax = 0x40;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x53FCEC; continue; }
                pc = 0x53FCDB;
                continue;
            }
            0x53FCDB => {
                eax = ecx.wrapping_sub(0x40);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = eax;
                ecx = ecx ^ edx;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                eax = 0x40;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                pc = 0x53FCEC;
                continue;
            }
            0x53FCEC => {
                edx = self.m.r32(esp.wrapping_add(0x34));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = edx; fl_b = self.m.r32(esp.wrapping_add(0x60));
                edx = edx.wrapping_sub(self.m.r32(esp.wrapping_add(0x60)));
                ebx = (ebx & !0xFF) | ((1) & 0xFF);
                edi = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(1);
                esi = edi;
                fl_c = (((esi as i32) >> (3 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (3 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                ecx = edi;
                ecx = ecx & 7;
                fl_a = ecx; fl_b = 0;
                let addo = ebp;
                esi = esi.wrapping_add(ebp);
                fl_a = esi; fl_b = addo;
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_shl((ecx & 0xFF) & 31)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                ecx = (ecx & !0xFF) | ((1) & 0xFF);
                edx = eax.wrapping_add(eax.wrapping_mul(1)).wrapping_add(1);
                pc = 0x53FD11;
                continue;
            }
            0x53FD11 => {
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x53FD29; continue; }
                pc = 0x53FD15;
                continue;
            }
            0x53FD15 => {
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x20));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x53FD29; continue; }
                pc = 0x53FD1B;
                continue;
            }
            0x53FD1B => {
                eax = (eax & !0xFF) | (((self.m.r8(esi) as u32)) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (ebx & 0xFF)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x53FD27; continue; }
                pc = 0x53FD23;
                continue;
            }
            0x53FD23 => {
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x53FD3C; continue; }
                pc = 0x53FD27;
                continue;
            }
            0x53FD27 => {
                ecx = (ecx & !0xFF) | (((eax & 0xFF)) & 0xFF);
                pc = 0x53FD29;
                continue;
            }
            0x53FD29 => {
                fl_a = edi; fl_b = 1;
                edi = edi.wrapping_sub(1);
                fl_c = ((((ebx & 0xFF)) & 0xFF) >> (1 - 1)) & 1;
                ebx = (ebx & !0xFF) | ((((((ebx & 0xFF)) & 0xFF) >> (1 & 31))) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x53FD35; continue; }
                pc = 0x53FD30;
                continue;
            }
            0x53FD30 => {
                ebx = (ebx & !0xFF) | ((0x80) & 0xFF);
                fl_a = esi; fl_b = 1;
                esi = esi.wrapping_sub(1);
                pc = 0x53FD35;
                continue;
            }
            0x53FD35 => {
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if (fl_a.wrapping_sub(fl_b) as i32) >= 0 { pc = 0x53FD11; continue; }
                pc = 0x53FD3A;
                continue;
            }
            0x53FD3A => {
                pc = 0x53FD82;
                continue;
            }
            0x53FD3C => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(esp.wrapping_add(0x6C), (edx));
                pc = 0x53FD44;
                continue;
            }
            0x53FD44 => {
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x53FD69; continue; }
                pc = 0x53FD48;
                continue;
            }
            0x53FD48 => {
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x20));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x53FD69; continue; }
                pc = 0x53FD4E;
                continue;
            }
            0x53FD4E => {
                eax = (eax & !0xFF) | (((self.m.r8(esi) as u32)) & 0xFF);
                fl_a = (((ebx & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x53FD65; continue; }
                pc = 0x53FD54;
                continue;
            }
            0x53FD54 => {
                edx = (edx & !0xFF) | (((ebx & 0xFF)) & 0xFF);
                edx = (edx & !0xFF) | ((!(edx & 0xFF)) & 0xFF);
                edx = (edx & !0xFF) | (((edx & 0xFF) & (eax & 0xFF)) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi, ((edx & 0xFF)) as u8);
                edx = self.m.r32(esp.wrapping_add(0x6C));
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                pc = 0x53FD69;
                continue;
            }
            0x53FD65 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x53FD7E; continue; }
                pc = 0x53FD69;
                continue;
            }
            0x53FD69 => {
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                fl_c = ((((ebx & 0xFF)) & 0xFF) >> (1 - 1)) & 1;
                ebx = (ebx & !0xFF) | ((((((ebx & 0xFF)) & 0xFF) >> (1 & 31))) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w32(esp.wrapping_add(0x6C), (edx));
                if fl_a != 0 { pc = 0x53FD79; continue; }
                pc = 0x53FD74;
                continue;
            }
            0x53FD74 => {
                ebx = (ebx & !0xFF) | ((0x80) & 0xFF);
                fl_a = esi; fl_b = 1;
                esi = esi.wrapping_sub(1);
                pc = 0x53FD79;
                continue;
            }
            0x53FD79 => {
                fl_a = edi; fl_b = 1;
                edi = edi.wrapping_sub(1);
                if (fl_a.wrapping_sub(fl_b) as i32) >= 0 { pc = 0x53FD44; continue; }
                pc = 0x53FD7E;
                continue;
            }
            0x53FD7E => {
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                pc = 0x53FD82;
                continue;
            }
            0x53FD82 => {
                ecx = self.m.r32(esp.wrapping_add(0x30));
                eax = self.m.r32(esp.wrapping_add(0x1C));
                edi = self.m.r32(esp.wrapping_add(0x58));
                esi = self.m.r32(esp.wrapping_add(0x48));
                pc = 0x53FD92;
                continue;
            }
            0x53FD92 => {
                let addo = self.m.r32(esp.wrapping_add(0x18));
                ebp = ebp.wrapping_add(self.m.r32(esp.wrapping_add(0x18)));
                fl_a = ebp; fl_b = addo;
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = ecx & ecx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x30), (ecx));
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                if (fl_a as i32) >= 0 { pc = 0x53FCB0; continue; }
                pc = 0x53FDAC;
                continue;
            }
            0x53FDAC => {
                ecx = self.m.r32(esi.wrapping_add(0x528));
                edx = self.m.r32(ecx.wrapping_add(0x20));
                let addo = 0x18;
                ecx = ecx.wrapping_add(0x18);
                fl_a = ecx; fl_b = addo;
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x53FDC0;
                continue;
            }
            0x53FDC0 => {
                fl_a = edi; fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x53FDDA; continue; }
                pc = 0x53FDC4;
                continue;
            }
            0x53FDC4 => {
                eax = self.m.r32(ecx.wrapping_add(0xC));
                eax = self.m.r32(eax.wrapping_add(edi.wrapping_mul(4)));
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x53FDC0; continue; }
                pc = 0x53FDD1;
                continue;
            }
            0x53FDD1 => {
                self.m.w32(esp.wrapping_add(0x58), (edi));
                pc = 0x53FC50;
                continue;
            }
            0x53FDDA => {
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x58), (edi));
                if fl_a != 0 { pc = 0x53FC50; continue; }
                pc = 0x53FDE6;
                continue;
            }
            0x53FDE6 => {
                pc = 0x53FDEC;
                continue;
            }
            0x53FDE8 => {
                esi = self.m.r32(esp.wrapping_add(0x48));
                pc = 0x53FDEC;
                continue;
            }
            0x53FDEC => {
                ecx = self.m.r32(esp.wrapping_add(0x28));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53FDF9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53FDF9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53F8A0, 0x53FDF9);
                edi = self.m.r32(esp.wrapping_add(0x14));
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x53FE25; continue; }
                pc = 0x53FE01;
                continue;
            }
            0x53FE01 => {
                ecx = self.m.r32(esp.wrapping_add(0x24));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53FE0E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53FE0E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53F8A0, 0x53FE0E);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ecx = self.m.r32(esp.wrapping_add(0x38));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x34;
                esp = esp.wrapping_add(0x34);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x2C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x53FE25 => {
                ecx = esi;
                let tgt = self.m.r32(esp.wrapping_add(0x64));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53FE2B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53FE2B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53F8A0, 0x53FE2B);
                ecx = self.m.r32(esi.wrapping_add(0x77C0));
                edx = 0;
                fl_a = 0; fl_b = 0;
                { let n = ((edx as u64) << 32) | eax as u64; let d = edi as u64; if d == 0 { return Err(Gap::Insn(0x53FE33)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x54));
                ecx = ecx.wrapping_sub(self.m.r32(esp.wrapping_add(0x54)));
                edi = self.m.r32(esp.wrapping_add(0x2C));
                self.m.w32(esp.wrapping_add(0x1C), (0));
                if (fl_a.wrapping_sub(fl_b) as i32) < 0 { pc = 0x53FE82; continue; }
                pc = 0x53FE47;
                continue;
            }
            0x53FE47 => {
                ebp = self.m.r32(esp.wrapping_add(0x20));
                pc = 0x53FE4B;
                continue;
            }
            0x53FE4B => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebp & ebp; fl_b = 0;
                esi = edi.wrapping_sub(1);
                if (fl_a as i32) < 0 { pc = 0x53FE6F; continue; }
                pc = 0x53FE54;
                continue;
            }
            0x53FE54 => {
                fl_a = (((eax & 0xFF) & 7) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x53FE5D; continue; }
                pc = 0x53FE58;
                continue;
            }
            0x53FE58 => {
                ebx = (ebx & !0xFF) | ((1) & 0xFF);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                pc = 0x53FE5D;
                continue;
            }
            0x53FE5D => {
                fl_a = (((self.m.r8(esi) as u32) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x53FE66; continue; }
                pc = 0x53FE61;
                continue;
            }
            0x53FE61 => {
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if (fl_a.wrapping_sub(fl_b) as i32) < 0 { pc = 0x53FEA7; continue; }
                pc = 0x53FE66;
                continue;
            }
            0x53FE66 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = (((ebx & 0xFF)) & 0xFF);
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add((ebx & 0xFF))) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = addo;
                fl_a = eax; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x53FE54; continue; }
                pc = 0x53FE6F;
                continue;
            }
            0x53FE6F => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                let addo = self.m.r32(esp.wrapping_add(0x18));
                edi = edi.wrapping_add(self.m.r32(esp.wrapping_add(0x18)));
                fl_a = edi; fl_b = addo;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = ecx;
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x53FE4B; continue; }
                pc = 0x53FE82;
                continue;
            }
            0x53FE82 => {
                ecx = self.m.r32(esp.wrapping_add(0x24));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53FE8F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53FE8F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53F8A0, 0x53FE8F);
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                ecx = self.m.r32(esp.wrapping_add(0x38));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x34;
                esp = esp.wrapping_add(0x34);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x2C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x53FEA7 => {
                fl_a = self.m.r32(esp.wrapping_add(0x68)); fl_b = 0;
                ecx = eax;
                if fl_a == fl_b { pc = 0x53FEFB; continue; }
                pc = 0x53FEB0;
                continue;
            }
            0x53FEB0 => {
                ecx = !ecx;
                ecx = ecx & 7;
                fl_a = ecx; fl_b = 0;
                edx = 0xFF;
                edx = (((edx as i32) >> ((ecx & 0xFF) & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = eax & 0xFFFFFFF8;
                fl_a = eax; fl_b = 0;
                { let v = ((self.m.r8(esi) as u32) | (edx & 0xFF)) as u8; self.m.w8(esi, v); }
                fl_a = (((self.m.r8(esi) as u32)) & 0xFF); fl_b = 0;
                fl_a = (((self.m.r8(esi) as u32)) & 0xFF); fl_b = ((0xFF) & 0xFF);
                if fl_a != fl_b { pc = 0x53FEDF; continue; }
                pc = 0x53FEC6;
                continue;
            }
            0x53FEC6 => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                pc = 0x53FED0;
                continue;
            }
            0x53FED0 => {
                fl_a = esi; fl_b = ecx;
                if fl_a >= fl_b { pc = 0x53FEDF; continue; }
                pc = 0x53FED4;
                continue;
            }
            0x53FED4 => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 8;
                eax = eax.wrapping_add(8);
                fl_a = eax; fl_b = addo;
                fl_a = (((self.m.r8(esi) as u32)) & 0xFF); fl_b = ((0xFF) & 0xFF);
                if fl_a == fl_b { pc = 0x53FED0; continue; }
                pc = 0x53FEDF;
                continue;
            }
            0x53FEDF => {
                edx = (edx & !0xFF) | (((self.m.r8(esi) as u32)) & 0xFF);
                ecx = (ecx & !0xFF) | ((1) & 0xFF);
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                fl_a = (((ecx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x53FF4E; continue; }
                pc = 0x53FEEA;
                continue;
            }
            0x53FEEA => {
                pc = 0x53FEF0;
                continue;
            }
            0x53FEF0 => {
                let addo = (((ecx & 0xFF)) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_add((ecx & 0xFF))) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = addo;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = (((ecx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x53FEF0; continue; }
                pc = 0x53FEF9;
                continue;
            }
            0x53FEF9 => {
                pc = 0x53FF4E;
                continue;
            }
            0x53FEFB => {
                ecx = ecx & 7;
                fl_a = ecx; fl_b = 0;
                edx = (edx & !0xFF) | (((edx & 0xFF) | 0xFF) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = 0;
                edx = (edx & !0xFF) | (((edx & 0xFF).wrapping_shl((ecx & 0xFF) & 31)) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = 0;
                eax = eax | 7;
                fl_a = eax; fl_b = 0;
                { let v = ((self.m.r8(esi) as u32) | (edx & 0xFF)) as u8; self.m.w8(esi, v); }
                fl_a = (((self.m.r8(esi) as u32)) & 0xFF); fl_b = 0;
                fl_a = (((self.m.r8(esi) as u32)) & 0xFF); fl_b = ((0xFF) & 0xFF);
                if fl_a != fl_b { pc = 0x53FF1F; continue; }
                pc = 0x53FF0D;
                continue;
            }
            0x53FF0D => {
                pc = 0x53FF10;
                continue;
            }
            0x53FF10 => {
                fl_a = esi; fl_b = edi;
                if fl_a <= fl_b { pc = 0x53FF1F; continue; }
                pc = 0x53FF14;
                continue;
            }
            0x53FF14 => {
                fl_a = esi; fl_b = 1;
                esi = esi.wrapping_sub(1);
                fl_a = eax; fl_b = 8;
                eax = eax.wrapping_sub(8);
                fl_a = (((self.m.r8(esi) as u32)) & 0xFF); fl_b = ((0xFF) & 0xFF);
                if fl_a == fl_b { pc = 0x53FF10; continue; }
                pc = 0x53FF1F;
                continue;
            }
            0x53FF1F => {
                edx = (edx & !0xFF) | (((self.m.r8(esi) as u32)) & 0xFF);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                ecx = (ecx & !0xFF) | ((0x80) & 0xFF);
                if (fl_a as u8 as i8) >= 0 { pc = 0x53FF39; continue; }
                pc = 0x53FF2A;
                continue;
            }
            0x53FF2A => {
                pc = 0x53FF30;
                continue;
            }
            0x53FF30 => {
                fl_c = ((((ecx & 0xFF)) & 0xFF) >> (1 - 1)) & 1;
                ecx = (ecx & !0xFF) | ((((((ecx & 0xFF)) & 0xFF) >> (1 & 31))) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                fl_a = (((ecx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x53FF30; continue; }
                pc = 0x53FF39;
                continue;
            }
            0x53FF39 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x53FF4E; continue; }
                pc = 0x53FF3D;
                continue;
            }
            0x53FF3D => {
                ecx = self.m.r32(esp.wrapping_add(0x48));
                fl_a = self.m.r32(ecx.wrapping_add(0x777C)); fl_b = eax;
                if fl_a != fl_b { pc = 0x53FF4E; continue; }
                pc = 0x53FF49;
                continue;
            }
            0x53FF49 => {
                eax = 0xFFFFFF00;
                pc = 0x53FF4E;
                continue;
            }
            0x53FF4E => {
                ecx = self.m.r32(esp.wrapping_add(0x5C));
                edx = self.m.r32(esp.wrapping_add(0x1C));
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                ecx = self.m.r32(esp.wrapping_add(0x4C));
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                self.m.w32(ecx, (edx));
                edx = self.m.r32(esp.wrapping_add(0x60));
                ecx = self.m.r32(esp.wrapping_add(0x50));
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                self.m.w32(ecx, (eax));
                ecx = self.m.r32(esp.wrapping_add(0x24));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x53FF7D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x53FF7D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53F8A0, 0x53FF7D);
                ecx = self.m.r32(esp.wrapping_add(0x38));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x34;
                esp = esp.wrapping_add(0x34);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x2C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x53ffc0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_53ffc0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x53FFC0, 0);
        let mut pc = 0x53FFC0u32;
        loop {
            match pc {
            0x53FFC0 => {
                eax = esi.wrapping_sub(0xA);
                fl_a = eax; fl_b = 0x3B;
                if fl_a > fl_b { pc = 0x54003D; continue; }
                pc = 0x53FFC8;
                continue;
            }
            0x53FFC8 => {
                eax = (self.m.r8(eax.wrapping_add(0x5400E8)) as u32);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x5400D4));
                continue;
            }
            0x53FFD6 => {
                eax = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD946)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x54003D; continue; }
                pc = 0x53FFE2;
                continue;
            }
            0x53FFE2 => {
                fl_a = (((self.m.r8(eax.wrapping_add(0xD9A2)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x54003D; continue; }
                pc = 0x53FFEB;
                continue;
            }
            0x53FFEB => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x53FFEE => {
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(0xD94C)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x54003D; continue; }
                pc = 0x53FFFA;
                continue;
            }
            0x53FFFA => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x53FFFD => {
                eax = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xDB08)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x540013; continue; }
                pc = 0x540009;
                continue;
            }
            0x540009 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0x1C)); fl_b = eax;
                eax = (eax & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                pc = 0x54001C;
                continue;
            }
            0x540013 => {
                edx = (edx & !0xFF) | ((1) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = (((self.m.r8(eax) as u32)) & 0xFF);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                pc = 0x54001C;
                continue;
            }
            0x54001C => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54003D; continue; }
                pc = 0x540020;
                continue;
            }
            0x540020 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x540023 => {
                eax = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0xD2;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x54003D; continue; }
                pc = 0x540032;
                continue;
            }
            0x540032 => {
                fl_a = (((self.m.r16(eax.wrapping_add(0xD932)) as u32)) & 0xFFFF); fl_b = ((0x8000) & 0xFFFF);
                if fl_a >= fl_b { pc = 0x53FFEB; continue; }
                pc = 0x54003D;
                continue;
            }
            0x54003D => {
                fl_a = self.m.r32(ecx.wrapping_add(0x777C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x54007A; continue; }
                pc = 0x540046;
                continue;
            }
            0x540046 => {
                edx = self.m.r32(ecx.wrapping_add(0x510));
                eax = esi;
                eax = eax.wrapping_mul(0x1D0);
                fl_a = self.m.r32(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x10)); fl_b = 0;
                if fl_a != fl_b { pc = 0x54007A; continue; }
                pc = 0x54005B;
                continue;
            }
            0x54005B => {
                ecx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x2A;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x53FFEB; continue; }
                pc = 0x540067;
                continue;
            }
            0x540067 => {
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD959)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x53FFEB; continue; }
                pc = 0x540074;
                continue;
            }
            0x540074 => {
                eax = 0xFFFFFFFE;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x54007A => {
                eax = (self.m.r8(ecx.wrapping_add(0x7E3F)) as u32);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x540089);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565960(&mut r) { self.gen_bt.push(0x540089); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x53FFC0, 0x540089);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5400AB; continue; }
                pc = 0x54008D;
                continue;
            }
            0x54008D => {
                eax = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD93C)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x5400AB; continue; }
                pc = 0x540099;
                continue;
            }
            0x540099 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x2A;
                ecx = (ecx & !0xFF) | ((((fl_a as i32) < (fl_b as i32)) as u32) & 0xFF);
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                eax = ecx;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5400AB => {
                fl_a = (((self.m.r8(ecx.wrapping_add(0x7E25)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5400CC; continue; }
                pc = 0x5400B4;
                continue;
            }
            0x5400B4 => {
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = (eax & !0xFF) | (((self.m.r8(edx.wrapping_add(0xD956)) as u32)) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = 0x19;
                eax = eax.wrapping_add(0x19);
                fl_a = eax; fl_b = addo;
                fl_a = esi; fl_b = eax;
                if fl_a == fl_b { pc = 0x53FFEB; continue; }
                pc = 0x5400CC;
                continue;
            }
            0x5400CC => {
                eax = 1;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x53ea30: the hand-written shim `sh_resolve`, below the caller's stack (it may enter
    /// transliterated code again)
    pub(in crate::wa) fn f_53ea30(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let sp_save = self.gen_sp;
        self.gen_sp = r.esp;
        let res = self.sh_resolve(r);
        self.gen_sp = sp_save;
        res
    }

    /// WA 0x53ec70: the hand-written shim `sh_resolve_split`, below the caller's stack (it may enter
    /// transliterated code again)
    pub(in crate::wa) fn f_53ec70(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let sp_save = self.gen_sp;
        self.gen_sp = r.esp;
        let res = self.sh_resolve_split(r);
        self.gen_sp = sp_save;
        res
    }

}
