//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x4f8030 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f8030(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F8030, 0);
        let mut pc = 0x4F8030u32;
        loop {
            match pc {
            0x4F8030 => {
                self.m.w32(esi, (0x6640EC));
                eax = self.m.r32(edi.wrapping_add(4));
                self.m.w32(esi.wrapping_add(4), (eax));
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = 0;
                ecx = self.m.r32(edi.wrapping_add(0xC));
                self.m.w32(esi.wrapping_add(0xC), (ecx));
                edx = self.m.r32(edi.wrapping_add(0x10));
                self.m.w32(esi.wrapping_add(0x10), (edx));
                eax = self.m.r32(edi.wrapping_add(0x14));
                self.m.w32(esi.wrapping_add(0x14), (eax));
                ecx = self.m.r32(edi.wrapping_add(0x18));
                self.m.w32(esi.wrapping_add(0x18), (ecx));
                edx = self.m.r32(edi.wrapping_add(0x1C));
                self.m.w32(esi.wrapping_add(0x1C), (edx));
                eax = self.m.r32(edi.wrapping_add(0x20));
                self.m.w32(esi.wrapping_add(0x20), (eax));
                ecx = self.m.r32(edi.wrapping_add(0x24));
                self.m.w32(esi.wrapping_add(0x24), (ecx));
                edx = self.m.r32(edi.wrapping_add(0x28));
                self.m.w32(esi.wrapping_add(0x28), (edx));
                eax = self.m.r32(edi.wrapping_add(8));
                self.m.w32(esi.wrapping_add(8), (eax));
                if fl_a != fl_b { pc = 0x4F80B5; continue; }
                pc = 0x4F8078;
                continue;
            }
            0x4F8078 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esi.wrapping_add(0x18));
                ebx = ebx.wrapping_mul(self.m.r32(esi.wrapping_add(0x10)));
                ecx = ebx.wrapping_add(3);
                ecx = ecx & 0xFFFFFFFC;
                fl_a = ecx; fl_b = 0;
                let addo = 0x20;
                ecx = ecx.wrapping_add(0x20);
                fl_a = ecx; fl_b = addo;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F8090);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x4F8090); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8030, 0x4F8090);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F809B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x4F809B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8030, 0x4F809B);
                edx = self.m.r32(esi.wrapping_add(0x18));
                edx = edx.wrapping_mul(self.m.r32(esi.wrapping_add(0x10)));
                self.m.w32(esi.wrapping_add(8), (ebp));
                eax = self.m.r32(edi.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F80B0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x4F80B0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8030, 0x4F80B0);
                let addo = 0x1C;
                esp = esp.wrapping_add(0x1C);
                fl_a = esp; fl_b = addo;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x4F80B5;
                continue;
            }
            0x4F80B5 => {
                eax = esi;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4f80c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f80c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F80C0, 0);
        let mut pc = 0x4F80C0u32;
        loop {
            match pc {
            0x4F80C0 => {
                eax = self.m.r32(esp.wrapping_add(8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x28));
                ebx = ecx;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x28));
                ebx = ebx & 0xFFFF;
                fl_a = ebx; fl_b = 0;
                fl_a = ebx; fl_b = 5;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x28));
                if fl_a > fl_b { pc = 0x4F8108; continue; }
                pc = 0x4F80E1;
                continue;
            }
            0x4F80E1 => {
                pc = self.m.r32(ebx.wrapping_mul(4).wrapping_add(0x4F840C));
                continue;
            }
            0x4F80E8 => {
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x4F8114; continue; }
                pc = 0x4F80EC;
                continue;
            }
            0x4F80EC => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x30));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x30));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x30));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x2C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F8108);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f8430(&mut r) { self.gen_bt.push(0x4F8108); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F80C0, 0x4F8108);
                pc = 0x4F8108;
                continue;
            }
            0x4F8108 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x24);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F8114 => {
                self.m.w8(esp.wrapping_add(0x30), (0) as u8);
                ebx = self.m.r32(esp.wrapping_add(0x30));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x2C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x2C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x2C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x28));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F813A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f8a20(&mut r) { self.gen_bt.push(0x4F813A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F80C0, 0x4F813A);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x24);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F8146 => {
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x20));
                ecx = eax;
                self.m.w32(esp.wrapping_add(0x30), (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F8108; continue; }
                pc = 0x4F8152;
                continue;
            }
            0x4F8152 => {
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                self.m.w32(esp.wrapping_add(0x2C), (edx));
                pc = 0x4F8160;
                continue;
            }
            0x4F8160 => {
                ebx = self.m.r32(esp.wrapping_add(0x14));
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F81CF; continue; }
                pc = 0x4F816A;
                continue;
            }
            0x4F816A => {
                eax = self.m.r32(esp.wrapping_add(0x24));
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                self.m.w32(esp.wrapping_add(0x28), (edx));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                pc = 0x4F8184;
                continue;
            }
            0x4F8180 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x4F8184;
                continue;
            }
            0x4F8184 => {
                ecx = self.m.r32(esp.wrapping_add(0x28));
                edx = self.m.r32(edi);
                edx = self.m.r32(edx.wrapping_add(0x18));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F8195);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F8195); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F80C0, 0x4F8195);
                ebp = eax;
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x4F81BE; continue; }
                pc = 0x4F819B;
                continue;
            }
            0x4F819B => {
                ecx = self.m.r32(esp.wrapping_add(0x30));
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x18));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F81AA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F81AA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F80C0, 0x4F81AA);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4F81BE; continue; }
                pc = 0x4F81AE;
                continue;
            }
            0x4F81AE => {
                ecx = self.m.r32(esp.wrapping_add(0x30));
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x1C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F81BE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F81BE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F80C0, 0x4F81BE);
                pc = 0x4F81BE;
                continue;
            }
            0x4F81BE => {
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F8180; continue; }
                pc = 0x4F81C7;
                continue;
            }
            0x4F81C7 => {
                edx = self.m.r32(esp.wrapping_add(0x2C));
                ecx = self.m.r32(esp.wrapping_add(0x30));
                pc = 0x4F81CF;
                continue;
            }
            0x4F81CF => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(esp.wrapping_add(0x30), (ecx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F8160; continue; }
                pc = 0x4F81DC;
                continue;
            }
            0x4F81DC => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x24);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F81E8 => {
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x20));
                ecx = eax;
                self.m.w32(esp.wrapping_add(0x30), (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F8108; continue; }
                pc = 0x4F81F8;
                continue;
            }
            0x4F81F8 => {
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                self.m.w32(esp.wrapping_add(0x2C), (edx));
                pc = 0x4F8200;
                continue;
            }
            0x4F8200 => {
                ebx = self.m.r32(esp.wrapping_add(0x14));
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F826F; continue; }
                pc = 0x4F820A;
                continue;
            }
            0x4F820A => {
                eax = self.m.r32(esp.wrapping_add(0x24));
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                self.m.w32(esp.wrapping_add(0x28), (edx));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                pc = 0x4F8224;
                continue;
            }
            0x4F8220 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x4F8224;
                continue;
            }
            0x4F8224 => {
                ecx = self.m.r32(esp.wrapping_add(0x28));
                edx = self.m.r32(edi);
                edx = self.m.r32(edx.wrapping_add(0x18));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F8235);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F8235); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F80C0, 0x4F8235);
                ebp = eax;
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x4F825E; continue; }
                pc = 0x4F823B;
                continue;
            }
            0x4F823B => {
                ecx = self.m.r32(esp.wrapping_add(0x30));
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x18));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F824A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F824A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F80C0, 0x4F824A);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x4F825E; continue; }
                pc = 0x4F824E;
                continue;
            }
            0x4F824E => {
                ecx = self.m.r32(esp.wrapping_add(0x30));
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x1C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F825E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F825E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F80C0, 0x4F825E);
                pc = 0x4F825E;
                continue;
            }
            0x4F825E => {
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F8220; continue; }
                pc = 0x4F8267;
                continue;
            }
            0x4F8267 => {
                ecx = self.m.r32(esp.wrapping_add(0x30));
                edx = self.m.r32(esp.wrapping_add(0x2C));
                pc = 0x4F826F;
                continue;
            }
            0x4F826F => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(esp.wrapping_add(0x30), (ecx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F8200; continue; }
                pc = 0x4F827C;
                continue;
            }
            0x4F827C => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x24);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F8288 => {
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(esp.wrapping_add(0x30), (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F8108; continue; }
                pc = 0x4F8296;
                continue;
            }
            0x4F8296 => {
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                self.m.w32(esp.wrapping_add(0x2C), (edx));
                pc = 0x4F82A0;
                continue;
            }
            0x4F82A0 => {
                ebp = self.m.r32(esp.wrapping_add(0x14));
                fl_a = ebp; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F82F8; continue; }
                pc = 0x4F82AA;
                continue;
            }
            0x4F82AA => {
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                eax = self.m.r32(esp.wrapping_add(0x24));
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                self.m.w32(esp.wrapping_add(0x28), (edx));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                pc = 0x4F82C4;
                continue;
            }
            0x4F82C0 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x4F82C4;
                continue;
            }
            0x4F82C4 => {
                ecx = self.m.r32(esp.wrapping_add(0x28));
                edx = self.m.r32(edi);
                ebx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(0x18));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let addo = 0x1C;
                ebx = ebx.wrapping_add(0x1C);
                fl_a = ebx; fl_b = addo;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F82DA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F82DA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F80C0, 0x4F82DA);
                edx = self.m.r32(ebx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x34));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F82E7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F82E7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F80C0, 0x4F82E7);
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = ebp; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F82C0; continue; }
                pc = 0x4F82F0;
                continue;
            }
            0x4F82F0 => {
                eax = self.m.r32(esp.wrapping_add(0x30));
                edx = self.m.r32(esp.wrapping_add(0x2C));
                pc = 0x4F82F8;
                continue;
            }
            0x4F82F8 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(esp.wrapping_add(0x30), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F82A0; continue; }
                pc = 0x4F8305;
                continue;
            }
            0x4F8305 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x24);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F8311 => {
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x20));
                ecx = eax;
                self.m.w32(esp.wrapping_add(0x30), (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F8108; continue; }
                pc = 0x4F8321;
                continue;
            }
            0x4F8321 => {
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                self.m.w32(esp.wrapping_add(0x2C), (edx));
                pc = 0x4F8330;
                continue;
            }
            0x4F8330 => {
                ebx = self.m.r32(esp.wrapping_add(0x14));
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F837E; continue; }
                pc = 0x4F833A;
                continue;
            }
            0x4F833A => {
                ebp = self.m.r32(esp.wrapping_add(0x24));
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x28), (edx));
                fl_a = ebp; fl_b = ebx;
                ebp = ebp.wrapping_sub(ebx);
                pc = 0x4F8346;
                continue;
            }
            0x4F8346 => {
                ecx = self.m.r32(esp.wrapping_add(0x28));
                eax = self.m.r32(edi);
                eax = self.m.r32(eax.wrapping_add(0x18));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebx.wrapping_add(ebp.wrapping_mul(1));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F8358);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F8358); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F80C0, 0x4F8358);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4F836D; continue; }
                pc = 0x4F835C;
                continue;
            }
            0x4F835C => {
                eax = self.m.r32(esp.wrapping_add(0x30));
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(0x1C));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F836D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F836D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F80C0, 0x4F836D);
                pc = 0x4F836D;
                continue;
            }
            0x4F836D => {
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F8346; continue; }
                pc = 0x4F8376;
                continue;
            }
            0x4F8376 => {
                edx = self.m.r32(esp.wrapping_add(0x2C));
                ecx = self.m.r32(esp.wrapping_add(0x30));
                pc = 0x4F837E;
                continue;
            }
            0x4F837E => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(esp.wrapping_add(0x30), (ecx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F8330; continue; }
                pc = 0x4F838B;
                continue;
            }
            0x4F838B => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x24);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F8397 => {
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x20));
                ebp = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F8400; continue; }
                pc = 0x4F839F;
                continue;
            }
            0x4F839F => {
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                self.m.w32(esp.wrapping_add(0x2C), (edx));
                pc = 0x4F83A5;
                continue;
            }
            0x4F83A5 => {
                ebx = self.m.r32(esp.wrapping_add(0x14));
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F83F7; continue; }
                pc = 0x4F83AF;
                continue;
            }
            0x4F83AF => {
                eax = self.m.r32(esp.wrapping_add(0x24));
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                self.m.w32(esp.wrapping_add(0x18), (eax));
                pc = 0x4F83C0;
                continue;
            }
            0x4F83C0 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x18));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F83CB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F83CB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F80C0, 0x4F83CB);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4F83EE; continue; }
                pc = 0x4F83CF;
                continue;
            }
            0x4F83CF => {
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                edx = self.m.r32(esp.wrapping_add(0x18));
                eax = self.m.r32(edi);
                eax = self.m.r32(eax.wrapping_add(0x18));
                let addo = ebp;
                ecx = ecx.wrapping_add(ebp);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = ebx;
                edx = edx.wrapping_add(ebx);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F83E6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F83E6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F80C0, 0x4F83E6);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x4F8108; continue; }
                pc = 0x4F83EE;
                continue;
            }
            0x4F83EE => {
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F83C0; continue; }
                pc = 0x4F83F7;
                continue;
            }
            0x4F83F7 => {
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = ebp; fl_b = self.m.r32(esp.wrapping_add(0x20));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F83A5; continue; }
                pc = 0x4F8400;
                continue;
            }
            0x4F8400 => {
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
                esp = esp.wrapping_add(0x24);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4f8430 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f8430(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F8430, 0);
        let mut pc = 0x4F8430u32;
        loop {
            match pc {
            0x4F8430 => {
                edx = self.m.r32(esp.wrapping_add(0xC));
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x10));
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x28));
                let addo = 0xFFFFFFFF;
                ecx = ecx.wrapping_add(0xFFFFFFFF);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 0xE;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x24));
                if fl_a > fl_b { pc = 0x4F8919; continue; }
                pc = 0x4F8455;
                continue;
            }
            0x4F8455 => {
                ecx = (self.m.r8(ecx.wrapping_add(0x4F8A04)) as u32);
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x4F89E4));
                continue;
            }
            0x4F8463 => {
                fl_a = eax; fl_b = edx;
                edi = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F89DA; continue; }
                pc = 0x4F846D;
                continue;
            }
            0x4F846D => {
                ecx = self.m.r32(esp.wrapping_add(0x28));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                pc = 0x4F8484;
                continue;
            }
            0x4F8480 => {
                ebx = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x4F8484;
                continue;
            }
            0x4F8484 => {
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F84F6; continue; }
                pc = 0x4F848A;
                continue;
            }
            0x4F848A => {
                edx = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = edx; fl_b = self.m.r32(esp.wrapping_add(0x18));
                edx = edx.wrapping_sub(self.m.r32(esp.wrapping_add(0x18)));
                eax = self.m.r32(esp.wrapping_add(0x24));
                ecx = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(1);
                self.m.w32(esp.wrapping_add(0x28), (ecx));
                pc = 0x4F84A0;
                continue;
            }
            0x4F84A0 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                ecx = self.m.r32(esp.wrapping_add(0x28));
                edx = self.m.r32(ebp);
                edx = self.m.r32(edx.wrapping_add(0x18));
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F84B6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F84B6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8430, 0x4F84B6);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0xC), (eax));
                if fl_a == 0 { pc = 0x4F84E8; continue; }
                pc = 0x4F84BE;
                continue;
            }
            0x4F84BE => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x18));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F84C9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F84C9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8430, 0x4F84C9);
                ecx = (self.m.r8(esp.wrapping_add(0xC)) as u32);
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(0x1C));
                eax = (eax & 0xFF);
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x30));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x30)));
                fl_a = eax; fl_b = addo;
                eax = (self.m.r8(ecx.wrapping_add(eax.wrapping_mul(1))) as u32);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F84E8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F84E8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8430, 0x4F84E8);
                pc = 0x4F84E8;
                continue;
            }
            0x4F84E8 => {
                fl_a = self.m.r32(esp.wrapping_add(0x28)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x28)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x28), v); }
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F84A0; continue; }
                pc = 0x4F84F6;
                continue;
            }
            0x4F84F6 => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x20));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F8480; continue; }
                pc = 0x4F84FF;
                continue;
            }
            0x4F84FF => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x20);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F8508 => {
                fl_a = eax; fl_b = edx;
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F89DA; continue; }
                pc = 0x4F8514;
                continue;
            }
            0x4F8514 => {
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                eax = self.m.r32(esp.wrapping_add(0x28));
                ecx = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(1);
                self.m.w32(esp.wrapping_add(0x28), (ecx));
                edi = ebx;
                pc = 0x4F852A;
                continue;
            }
            0x4F8526 => {
                edi = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x4F852A;
                continue;
            }
            0x4F852A => {
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F8595; continue; }
                pc = 0x4F8530;
                continue;
            }
            0x4F8530 => {
                eax = self.m.r32(esp.wrapping_add(0x24));
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x18));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x18)));
                self.m.w32(esp.wrapping_add(0xC), (eax));
                pc = 0x4F8540;
                continue;
            }
            0x4F8540 => {
                eax = self.m.r32(esp.wrapping_add(0x28));
                ecx = self.m.r32(esp.wrapping_add(0xC));
                edx = self.m.r32(ebp);
                edx = self.m.r32(edx.wrapping_add(0x18));
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F8556);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F8556); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8430, 0x4F8556);
                ebx = eax;
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x4F858C; continue; }
                pc = 0x4F855C;
                continue;
            }
            0x4F855C => {
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x18));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F856B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F856B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8430, 0x4F856B);
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(0x1C));
                eax = (eax & 0xFF);
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x30));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x30)));
                fl_a = eax; fl_b = addo;
                ecx = (ebx & 0xFF);
                eax = (self.m.r8(ecx.wrapping_add(eax.wrapping_mul(1))) as u32);
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F858C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F858C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8430, 0x4F858C);
                pc = 0x4F858C;
                continue;
            }
            0x4F858C => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F8540; continue; }
                pc = 0x4F8595;
                continue;
            }
            0x4F8595 => {
                eax = self.m.r32(esp.wrapping_add(0x2C));
                fl_a = self.m.r32(esp.wrapping_add(0x28)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x28)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x28), v); }
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F8526; continue; }
                pc = 0x4F85AF;
                continue;
            }
            0x4F85AF => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x20);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F85B8 => {
                fl_a = eax; fl_b = edx;
                ebx = eax;
                self.m.w32(esp.wrapping_add(0x2C), (ebx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F89DA; continue; }
                pc = 0x4F85C6;
                continue;
            }
            0x4F85C6 => {
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                eax = self.m.r32(esp.wrapping_add(0x28));
                ecx = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(1);
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                pc = 0x4F85D4;
                continue;
            }
            0x4F85D4 => {
                edi = self.m.r32(esp.wrapping_add(0x18));
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F8648; continue; }
                pc = 0x4F85DE;
                continue;
            }
            0x4F85DE => {
                edx = self.m.r32(esp.wrapping_add(0x1C));
                eax = self.m.r32(esp.wrapping_add(0x24));
                fl_a = edx; fl_b = edi;
                edx = edx.wrapping_sub(edi);
                ecx = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(1);
                self.m.w32(esp.wrapping_add(0x28), (ecx));
                pc = 0x4F85F0;
                continue;
            }
            0x4F85F0 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                ecx = self.m.r32(esp.wrapping_add(0x28));
                edx = self.m.r32(ebp);
                edx = self.m.r32(edx.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F8604);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F8604); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8430, 0x4F8604);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0xC), (eax));
                if fl_a == 0 { pc = 0x4F863A; continue; }
                pc = 0x4F860C;
                continue;
            }
            0x4F860C => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x18));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F8617);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F8617); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8430, 0x4F8617);
                ecx = (self.m.r8(esp.wrapping_add(0xC)) as u32);
                ebx = self.m.r32(esp.wrapping_add(0x2C));
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(0x1C));
                eax = (eax & 0xFF);
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x30));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x30)));
                fl_a = eax; fl_b = addo;
                eax = (self.m.r8(ecx.wrapping_add(eax.wrapping_mul(1))) as u32);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F863A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F863A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8430, 0x4F863A);
                pc = 0x4F863A;
                continue;
            }
            0x4F863A => {
                fl_a = self.m.r32(esp.wrapping_add(0x28)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x28)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x28), v); }
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F85F0; continue; }
                pc = 0x4F8648;
                continue;
            }
            0x4F8648 => {
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x10), v); }
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(esp.wrapping_add(0x2C), (ebx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F85D4; continue; }
                pc = 0x4F865E;
                continue;
            }
            0x4F865E => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x20);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F8667 => {
                fl_a = eax; fl_b = edx;
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F89DA; continue; }
                pc = 0x4F8673;
                continue;
            }
            0x4F8673 => {
                ecx = edi;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                edi = ebx;
                pc = 0x4F8684;
                continue;
            }
            0x4F8680 => {
                edi = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x4F8684;
                continue;
            }
            0x4F8684 => {
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F86F9; continue; }
                pc = 0x4F868A;
                continue;
            }
            0x4F868A => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0xC), (eax));
                eax = self.m.r32(esp.wrapping_add(0x28));
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x18));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x18)));
                self.m.w32(esp.wrapping_add(0x24), (eax));
                pc = 0x4F86A4;
                continue;
            }
            0x4F86A4 => {
                eax = self.m.r32(esp.wrapping_add(0x24));
                ecx = self.m.r32(esp.wrapping_add(0xC));
                edx = self.m.r32(ebp);
                edx = self.m.r32(edx.wrapping_add(0x18));
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F86BA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F86BA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8430, 0x4F86BA);
                ebx = eax;
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x4F86F0; continue; }
                pc = 0x4F86C0;
                continue;
            }
            0x4F86C0 => {
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x18));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F86CF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F86CF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8430, 0x4F86CF);
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(0x1C));
                eax = (eax & 0xFF);
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x30));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x30)));
                fl_a = eax; fl_b = addo;
                ecx = (ebx & 0xFF);
                eax = (self.m.r8(ecx.wrapping_add(eax.wrapping_mul(1))) as u32);
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F86F0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F86F0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8430, 0x4F86F0);
                pc = 0x4F86F0;
                continue;
            }
            0x4F86F0 => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F86A4; continue; }
                pc = 0x4F86F9;
                continue;
            }
            0x4F86F9 => {
                eax = self.m.r32(esp.wrapping_add(0x2C));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F8680; continue; }
                pc = 0x4F870E;
                continue;
            }
            0x4F870E => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x20);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F8717 => {
                ecx = edx;
                fl_a = eax; fl_b = ecx;
                ebx = eax;
                self.m.w32(esp.wrapping_add(0x2C), (ebx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F89DA; continue; }
                pc = 0x4F8727;
                continue;
            }
            0x4F8727 => {
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = edi;
                ecx = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(1);
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                pc = 0x4F8733;
                continue;
            }
            0x4F8733 => {
                edi = self.m.r32(esp.wrapping_add(0x18));
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F87A8; continue; }
                pc = 0x4F873D;
                continue;
            }
            0x4F873D => {
                edx = self.m.r32(esp.wrapping_add(0x1C));
                eax = self.m.r32(esp.wrapping_add(0x28));
                fl_a = edx; fl_b = edi;
                edx = edx.wrapping_sub(edi);
                ecx = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(1);
                self.m.w32(esp.wrapping_add(0x24), (ecx));
                pc = 0x4F8750;
                continue;
            }
            0x4F8750 => {
                eax = self.m.r32(esp.wrapping_add(0x24));
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(ebp);
                edx = self.m.r32(edx.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F8764);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F8764); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8430, 0x4F8764);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0xC), (eax));
                if fl_a == 0 { pc = 0x4F879A; continue; }
                pc = 0x4F876C;
                continue;
            }
            0x4F876C => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x18));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F8777);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F8777); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8430, 0x4F8777);
                ecx = (self.m.r8(esp.wrapping_add(0xC)) as u32);
                ebx = self.m.r32(esp.wrapping_add(0x2C));
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(0x1C));
                eax = (eax & 0xFF);
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x30));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x30)));
                fl_a = eax; fl_b = addo;
                eax = (self.m.r8(ecx.wrapping_add(eax.wrapping_mul(1))) as u32);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F879A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F879A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8430, 0x4F879A);
                pc = 0x4F879A;
                continue;
            }
            0x4F879A => {
                fl_a = self.m.r32(esp.wrapping_add(0x24)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x24)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x24), v); }
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F8750; continue; }
                pc = 0x4F87A8;
                continue;
            }
            0x4F87A8 => {
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x10), v); }
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(esp.wrapping_add(0x2C), (ebx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F8733; continue; }
                pc = 0x4F87BE;
                continue;
            }
            0x4F87BE => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x20);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F87C7 => {
                fl_a = eax; fl_b = edx;
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F89DA; continue; }
                pc = 0x4F87D3;
                continue;
            }
            0x4F87D3 => {
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                eax = edx.wrapping_add(edi.wrapping_mul(1)).wrapping_sub(1);
                self.m.w32(esp.wrapping_add(0x10), (eax));
                edi = ebx;
                pc = 0x4F87E5;
                continue;
            }
            0x4F87E1 => {
                edi = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x4F87E5;
                continue;
            }
            0x4F87E5 => {
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F8855; continue; }
                pc = 0x4F87EF;
                continue;
            }
            0x4F87EF => {
                eax = self.m.r32(esp.wrapping_add(0x28));
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x18));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x18)));
                self.m.w32(esp.wrapping_add(0x24), (eax));
                pc = 0x4F8800;
                continue;
            }
            0x4F8800 => {
                eax = self.m.r32(esp.wrapping_add(0x24));
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(ebp);
                edx = self.m.r32(edx.wrapping_add(0x18));
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F8816);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F8816); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8430, 0x4F8816);
                ebx = eax;
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x4F884C; continue; }
                pc = 0x4F881C;
                continue;
            }
            0x4F881C => {
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x18));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F882B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F882B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8430, 0x4F882B);
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(0x1C));
                eax = (eax & 0xFF);
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x30));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x30)));
                fl_a = eax; fl_b = addo;
                ecx = (ebx & 0xFF);
                eax = (self.m.r8(ecx.wrapping_add(eax.wrapping_mul(1))) as u32);
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F884C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F884C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8430, 0x4F884C);
                pc = 0x4F884C;
                continue;
            }
            0x4F884C => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F8800; continue; }
                pc = 0x4F8855;
                continue;
            }
            0x4F8855 => {
                eax = self.m.r32(esp.wrapping_add(0x2C));
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x10), v); }
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F87E1; continue; }
                pc = 0x4F886F;
                continue;
            }
            0x4F886F => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x20);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F8878 => {
                fl_a = eax; fl_b = edx;
                edi = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F89DA; continue; }
                pc = 0x4F8882;
                continue;
            }
            0x4F8882 => {
                ecx = self.m.r32(esp.wrapping_add(0x24));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                pc = 0x4F8890;
                continue;
            }
            0x4F8890 => {
                ebx = self.m.r32(esp.wrapping_add(0x18));
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F8907; continue; }
                pc = 0x4F889E;
                continue;
            }
            0x4F889E => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                ecx = self.m.r32(esp.wrapping_add(0x28));
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                edx = eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(1);
                self.m.w32(esp.wrapping_add(0x24), (edx));
                pc = 0x4F88B0;
                continue;
            }
            0x4F88B0 => {
                eax = self.m.r32(esp.wrapping_add(0x24));
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(ebp);
                edx = self.m.r32(edx.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ecx.wrapping_add(edi.wrapping_mul(1));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F88C7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F88C7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8430, 0x4F88C7);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0xC), (eax));
                if fl_a == 0 { pc = 0x4F88F9; continue; }
                pc = 0x4F88CF;
                continue;
            }
            0x4F88CF => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x18));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F88DA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F88DA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8430, 0x4F88DA);
                ecx = (self.m.r8(esp.wrapping_add(0xC)) as u32);
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(0x1C));
                eax = (eax & 0xFF);
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x30));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x30)));
                fl_a = eax; fl_b = addo;
                eax = (self.m.r8(ecx.wrapping_add(eax.wrapping_mul(1))) as u32);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F88F9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F88F9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8430, 0x4F88F9);
                pc = 0x4F88F9;
                continue;
            }
            0x4F88F9 => {
                fl_a = self.m.r32(esp.wrapping_add(0x24)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x24)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x24), v); }
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F88B0; continue; }
                pc = 0x4F8907;
                continue;
            }
            0x4F8907 => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x20));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F8890; continue; }
                pc = 0x4F8910;
                continue;
            }
            0x4F8910 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x20);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F8919 => {
                fl_a = eax; fl_b = edx;
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F89DA; continue; }
                pc = 0x4F8925;
                continue;
            }
            0x4F8925 => {
                ecx = self.m.r32(esp.wrapping_add(0x28));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                edi = ebx;
                pc = 0x4F8944;
                continue;
            }
            0x4F8940 => {
                edi = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x4F8944;
                continue;
            }
            0x4F8944 => {
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F89C5; continue; }
                pc = 0x4F894E;
                continue;
            }
            0x4F894E => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x28), (eax));
                eax = self.m.r32(esp.wrapping_add(0x24));
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x18));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x18)));
                self.m.w32(esp.wrapping_add(0xC), (eax));
                pc = 0x4F8970;
                continue;
            }
            0x4F8970 => {
                eax = self.m.r32(esp.wrapping_add(0x28));
                ecx = self.m.r32(esp.wrapping_add(0xC));
                edx = self.m.r32(ebp);
                edx = self.m.r32(edx.wrapping_add(0x18));
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F8986);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F8986); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8430, 0x4F8986);
                ebx = eax;
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x4F89BC; continue; }
                pc = 0x4F898C;
                continue;
            }
            0x4F898C => {
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x18));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F899B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F899B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8430, 0x4F899B);
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(0x1C));
                eax = (eax & 0xFF);
                fl_c = ((eax as u64) >> (32 - 8)) as u32 & 1;
                eax = eax.wrapping_shl(8 & 31);
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x30));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x30)));
                fl_a = eax; fl_b = addo;
                ecx = (ebx & 0xFF);
                eax = (self.m.r8(ecx.wrapping_add(eax.wrapping_mul(1))) as u32);
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F89BC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F89BC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8430, 0x4F89BC);
                pc = 0x4F89BC;
                continue;
            }
            0x4F89BC => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F8970; continue; }
                pc = 0x4F89C5;
                continue;
            }
            0x4F89C5 => {
                eax = self.m.r32(esp.wrapping_add(0x2C));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F8940; continue; }
                pc = 0x4F89DA;
                continue;
            }
            0x4F89DA => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x20);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4f8a20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f8a20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F8A20, 0);
        let mut pc = 0x4F8A20u32;
        loop {
            match pc {
            0x4F8A20 => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x18));
                let addo = 0xFFFFFFFF;
                edx = edx.wrapping_add(0xFFFFFFFF);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = 0xE;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x2C));
                if fl_a > fl_b { pc = 0x4F8EB6; continue; }
                pc = 0x4F8A40;
                continue;
            }
            0x4F8A40 => {
                edx = (self.m.r8(edx.wrapping_add(0x4F8F74)) as u32);
                pc = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x4F8F54));
                continue;
            }
            0x4F8A4E => {
                fl_a = eax; fl_b = ecx;
                self.m.w32(esp.wrapping_add(8), (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F8F4B; continue; }
                pc = 0x4F8A5A;
                continue;
            }
            0x4F8A5A => {
                fl_a = ebp; fl_b = eax;
                ebp = ebp.wrapping_sub(eax);
                self.m.w32(esp.wrapping_add(0x10), (ebp));
                pc = 0x4F8A66;
                continue;
            }
            0x4F8A62 => {
                ebx = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x4F8A66;
                continue;
            }
            0x4F8A66 => {
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x20));
                ebp = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F8AD9; continue; }
                pc = 0x4F8A6E;
                continue;
            }
            0x4F8A6E => {
                ecx = self.m.r32(esp.wrapping_add(8));
                eax = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(esp.wrapping_add(0x20));
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                fl_a = edx; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                edx = edx.wrapping_sub(self.m.r32(esp.wrapping_add(0x1C)));
                self.m.w32(esp.wrapping_add(0xC), (eax));
                eax = self.m.r32(esp.wrapping_add(0x28));
                ecx = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(1);
                self.m.w32(esp.wrapping_add(0x2C), (ecx));
                pc = 0x4F8A90;
                continue;
            }
            0x4F8A90 => {
                eax = self.m.r32(esp.wrapping_add(0xC));
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                edx = self.m.r32(edi);
                edx = self.m.r32(edx.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F8AA3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F8AA3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8A20, 0x4F8AA3);
                ebx = eax;
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x4F8ACB; continue; }
                pc = 0x4F8AA9;
                continue;
            }
            0x4F8AA9 => {
                ecx = self.m.r32(esp.wrapping_add(8));
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x18));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F8AB8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F8AB8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8A20, 0x4F8AB8);
                edx = self.m.r32(esp.wrapping_add(8));
                eax = self.m.r32(esi);
                eax = self.m.r32(eax.wrapping_add(0x1C));
                ecx = (ebx & 0xFF);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F8ACB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F8ACB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8A20, 0x4F8ACB);
                pc = 0x4F8ACB;
                continue;
            }
            0x4F8ACB => {
                fl_a = self.m.r32(esp.wrapping_add(0x2C)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x2C)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x2C), v); }
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = ebp; fl_b = self.m.r32(esp.wrapping_add(0x20));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F8A90; continue; }
                pc = 0x4F8AD9;
                continue;
            }
            0x4F8AD9 => {
                eax = self.m.r32(esp.wrapping_add(8));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x24));
                self.m.w32(esp.wrapping_add(8), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F8A62; continue; }
                pc = 0x4F8AEE;
                continue;
            }
            0x4F8AEE => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x1C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F8AF6 => {
                fl_a = eax; fl_b = ecx;
                self.m.w32(esp.wrapping_add(8), (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F8F4B; continue; }
                pc = 0x4F8B02;
                continue;
            }
            0x4F8B02 => {
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                ecx = ecx.wrapping_add(ebp.wrapping_mul(1)).wrapping_sub(1);
                self.m.w32(esp.wrapping_add(0x2C), (ecx));
                ebp = ebx;
                pc = 0x4F8B14;
                continue;
            }
            0x4F8B10 => {
                ebp = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x4F8B14;
                continue;
            }
            0x4F8B14 => {
                fl_a = ebp; fl_b = self.m.r32(esp.wrapping_add(0x20));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F8B6C; continue; }
                pc = 0x4F8B1A;
                continue;
            }
            0x4F8B1A => {
                eax = self.m.r32(esp.wrapping_add(0x28));
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x1C)));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                pc = 0x4F8B26;
                continue;
            }
            0x4F8B26 => {
                eax = self.m.r32(esp.wrapping_add(0x2C));
                ecx = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(edi);
                edx = self.m.r32(edx.wrapping_add(0x18));
                let addo = ebp;
                ecx = ecx.wrapping_add(ebp);
                fl_a = ecx; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F8B3B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F8B3B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8A20, 0x4F8B3B);
                ebx = eax;
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x4F8B63; continue; }
                pc = 0x4F8B41;
                continue;
            }
            0x4F8B41 => {
                ecx = self.m.r32(esp.wrapping_add(8));
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x18));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F8B50);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F8B50); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8A20, 0x4F8B50);
                edx = self.m.r32(esp.wrapping_add(8));
                eax = self.m.r32(esi);
                eax = self.m.r32(eax.wrapping_add(0x1C));
                ecx = (ebx & 0xFF);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F8B63);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F8B63); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8A20, 0x4F8B63);
                pc = 0x4F8B63;
                continue;
            }
            0x4F8B63 => {
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = ebp; fl_b = self.m.r32(esp.wrapping_add(0x20));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F8B26; continue; }
                pc = 0x4F8B6C;
                continue;
            }
            0x4F8B6C => {
                eax = self.m.r32(esp.wrapping_add(8));
                fl_a = self.m.r32(esp.wrapping_add(0x2C)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x2C)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x2C), v); }
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x24));
                self.m.w32(esp.wrapping_add(8), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F8B10; continue; }
                pc = 0x4F8B82;
                continue;
            }
            0x4F8B82 => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x1C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F8B8A => {
                fl_a = eax; fl_b = ecx;
                self.m.w32(esp.wrapping_add(8), (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F8F4B; continue; }
                pc = 0x4F8B96;
                continue;
            }
            0x4F8B96 => {
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                ecx = ecx.wrapping_add(ebp.wrapping_mul(1)).wrapping_sub(1);
                self.m.w32(esp.wrapping_add(0x2C), (ecx));
                pc = 0x4F8BA6;
                continue;
            }
            0x4F8BA2 => {
                ebx = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x4F8BA6;
                continue;
            }
            0x4F8BA6 => {
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x20));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F8C07; continue; }
                pc = 0x4F8BAC;
                continue;
            }
            0x4F8BAC => {
                edx = self.m.r32(esp.wrapping_add(0x20));
                fl_a = edx; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                edx = edx.wrapping_sub(self.m.r32(esp.wrapping_add(0x1C)));
                eax = self.m.r32(esp.wrapping_add(0x28));
                ebp = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(1);
                pc = 0x4F8BC0;
                continue;
            }
            0x4F8BC0 => {
                eax = self.m.r32(esp.wrapping_add(0x2C));
                edx = self.m.r32(edi);
                edx = self.m.r32(edx.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F8BCF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F8BCF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8A20, 0x4F8BCF);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0xC), (eax));
                if fl_a == 0 { pc = 0x4F8BFB; continue; }
                pc = 0x4F8BD7;
                continue;
            }
            0x4F8BD7 => {
                ecx = self.m.r32(esp.wrapping_add(8));
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x18));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F8BE6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F8BE6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8A20, 0x4F8BE6);
                ecx = (self.m.r8(esp.wrapping_add(0xC)) as u32);
                edx = self.m.r32(esp.wrapping_add(8));
                eax = self.m.r32(esi);
                eax = self.m.r32(eax.wrapping_add(0x1C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F8BFB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F8BFB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8A20, 0x4F8BFB);
                pc = 0x4F8BFB;
                continue;
            }
            0x4F8BFB => {
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebp; fl_b = 1;
                ebp = ebp.wrapping_sub(1);
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x20));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F8BC0; continue; }
                pc = 0x4F8C07;
                continue;
            }
            0x4F8C07 => {
                eax = self.m.r32(esp.wrapping_add(8));
                fl_a = self.m.r32(esp.wrapping_add(0x2C)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x2C)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x2C), v); }
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x24));
                self.m.w32(esp.wrapping_add(8), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F8BA2; continue; }
                pc = 0x4F8C1D;
                continue;
            }
            0x4F8C1D => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x1C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F8C25 => {
                fl_a = eax; fl_b = ecx;
                self.m.w32(esp.wrapping_add(8), (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F8F4B; continue; }
                pc = 0x4F8C31;
                continue;
            }
            0x4F8C31 => {
                ecx = self.m.r32(esp.wrapping_add(0x28));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                self.m.w32(esp.wrapping_add(0xC), (ecx));
                ebp = ebx;
                pc = 0x4F8C44;
                continue;
            }
            0x4F8C40 => {
                ebp = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x4F8C44;
                continue;
            }
            0x4F8C44 => {
                fl_a = ebp; fl_b = self.m.r32(esp.wrapping_add(0x20));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F8CAA; continue; }
                pc = 0x4F8C4A;
                continue;
            }
            0x4F8C4A => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                edx = self.m.r32(esp.wrapping_add(8));
                eax = self.m.r32(esp.wrapping_add(0x2C));
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x1C)));
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                self.m.w32(esp.wrapping_add(0x28), (eax));
                pc = 0x4F8C64;
                continue;
            }
            0x4F8C64 => {
                ecx = self.m.r32(esp.wrapping_add(0x28));
                eax = self.m.r32(edi);
                edx = self.m.r32(esp.wrapping_add(0x10));
                eax = self.m.r32(eax.wrapping_add(0x18));
                let addo = ebp;
                ecx = ecx.wrapping_add(ebp);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F8C79);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F8C79); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8A20, 0x4F8C79);
                ebx = eax;
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x4F8CA1; continue; }
                pc = 0x4F8C7F;
                continue;
            }
            0x4F8C7F => {
                eax = self.m.r32(esp.wrapping_add(8));
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F8C8E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F8C8E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8A20, 0x4F8C8E);
                edx = self.m.r32(esp.wrapping_add(8));
                eax = self.m.r32(esi);
                eax = self.m.r32(eax.wrapping_add(0x1C));
                ecx = (ebx & 0xFF);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F8CA1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F8CA1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8A20, 0x4F8CA1);
                pc = 0x4F8CA1;
                continue;
            }
            0x4F8CA1 => {
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = ebp; fl_b = self.m.r32(esp.wrapping_add(0x20));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F8C64; continue; }
                pc = 0x4F8CAA;
                continue;
            }
            0x4F8CAA => {
                eax = self.m.r32(esp.wrapping_add(8));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x24));
                self.m.w32(esp.wrapping_add(8), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F8C40; continue; }
                pc = 0x4F8CBB;
                continue;
            }
            0x4F8CBB => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x1C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F8CC3 => {
                fl_a = eax; fl_b = ecx;
                self.m.w32(esp.wrapping_add(8), (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F8F4B; continue; }
                pc = 0x4F8CCF;
                continue;
            }
            0x4F8CCF => {
                edx = self.m.r32(esp.wrapping_add(0x28));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                self.m.w32(esp.wrapping_add(0x28), (eax));
                pc = 0x4F8CE4;
                continue;
            }
            0x4F8CE0 => {
                ebx = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x4F8CE4;
                continue;
            }
            0x4F8CE4 => {
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x20));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F8D47; continue; }
                pc = 0x4F8CEA;
                continue;
            }
            0x4F8CEA => {
                ecx = self.m.r32(esp.wrapping_add(0x20));
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                ecx = ecx.wrapping_sub(self.m.r32(esp.wrapping_add(0x1C)));
                edx = self.m.r32(esp.wrapping_add(0x2C));
                ebp = ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                pc = 0x4F8D00;
                continue;
            }
            0x4F8D00 => {
                ecx = self.m.r32(esp.wrapping_add(0x28));
                eax = self.m.r32(edi);
                edx = self.m.r32(eax.wrapping_add(0x18));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F8D0F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F8D0F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8A20, 0x4F8D0F);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0xC), (eax));
                if fl_a == 0 { pc = 0x4F8D3B; continue; }
                pc = 0x4F8D17;
                continue;
            }
            0x4F8D17 => {
                ecx = self.m.r32(esp.wrapping_add(8));
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x18));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F8D26);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F8D26); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8A20, 0x4F8D26);
                ecx = (self.m.r8(esp.wrapping_add(0xC)) as u32);
                edx = self.m.r32(esp.wrapping_add(8));
                eax = self.m.r32(esi);
                eax = self.m.r32(eax.wrapping_add(0x1C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F8D3B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F8D3B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8A20, 0x4F8D3B);
                pc = 0x4F8D3B;
                continue;
            }
            0x4F8D3B => {
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebp; fl_b = 1;
                ebp = ebp.wrapping_sub(1);
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x20));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F8D00; continue; }
                pc = 0x4F8D47;
                continue;
            }
            0x4F8D47 => {
                eax = self.m.r32(esp.wrapping_add(8));
                fl_a = self.m.r32(esp.wrapping_add(0x28)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x28)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x28), v); }
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x24));
                self.m.w32(esp.wrapping_add(8), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F8CE0; continue; }
                pc = 0x4F8D5D;
                continue;
            }
            0x4F8D5D => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x1C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F8D65 => {
                fl_a = eax; fl_b = ecx;
                self.m.w32(esp.wrapping_add(8), (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F8F4B; continue; }
                pc = 0x4F8D71;
                continue;
            }
            0x4F8D71 => {
                edx = self.m.r32(esp.wrapping_add(0x28));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                self.m.w32(esp.wrapping_add(0xC), (eax));
                ebp = ebx;
                pc = 0x4F8D87;
                continue;
            }
            0x4F8D83 => {
                ebp = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x4F8D87;
                continue;
            }
            0x4F8D87 => {
                fl_a = ebp; fl_b = self.m.r32(esp.wrapping_add(0x20));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F8DE6; continue; }
                pc = 0x4F8D8D;
                continue;
            }
            0x4F8D8D => {
                eax = self.m.r32(esp.wrapping_add(0x2C));
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x1C)));
                self.m.w32(esp.wrapping_add(0x28), (eax));
                pc = 0x4F8DA0;
                continue;
            }
            0x4F8DA0 => {
                eax = self.m.r32(esp.wrapping_add(0x28));
                ecx = self.m.r32(esp.wrapping_add(0xC));
                edx = self.m.r32(edi);
                edx = self.m.r32(edx.wrapping_add(0x18));
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F8DB5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F8DB5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8A20, 0x4F8DB5);
                ebx = eax;
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x4F8DDD; continue; }
                pc = 0x4F8DBB;
                continue;
            }
            0x4F8DBB => {
                ecx = self.m.r32(esp.wrapping_add(8));
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x18));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F8DCA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F8DCA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8A20, 0x4F8DCA);
                edx = self.m.r32(esp.wrapping_add(8));
                eax = self.m.r32(esi);
                eax = self.m.r32(eax.wrapping_add(0x1C));
                ecx = (ebx & 0xFF);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F8DDD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F8DDD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8A20, 0x4F8DDD);
                pc = 0x4F8DDD;
                continue;
            }
            0x4F8DDD => {
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = ebp; fl_b = self.m.r32(esp.wrapping_add(0x20));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F8DA0; continue; }
                pc = 0x4F8DE6;
                continue;
            }
            0x4F8DE6 => {
                eax = self.m.r32(esp.wrapping_add(8));
                fl_a = self.m.r32(esp.wrapping_add(0xC)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0xC)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0xC), v); }
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x24));
                self.m.w32(esp.wrapping_add(8), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F8D83; continue; }
                pc = 0x4F8DFC;
                continue;
            }
            0x4F8DFC => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x1C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F8E04 => {
                fl_a = eax; fl_b = ecx;
                self.m.w32(esp.wrapping_add(8), (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F8F4B; continue; }
                pc = 0x4F8E10;
                continue;
            }
            0x4F8E10 => {
                ecx = self.m.r32(esp.wrapping_add(0x28));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                self.m.w32(esp.wrapping_add(0xC), (ecx));
                pc = 0x4F8E20;
                continue;
            }
            0x4F8E20 => {
                ebp = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = ebp; fl_b = self.m.r32(esp.wrapping_add(0x20));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F8E99; continue; }
                pc = 0x4F8E2E;
                continue;
            }
            0x4F8E2E => {
                edx = self.m.r32(esp.wrapping_add(8));
                ecx = self.m.r32(esp.wrapping_add(0xC));
                eax = self.m.r32(esp.wrapping_add(0x20));
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                edx = eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(1);
                self.m.w32(esp.wrapping_add(0x28), (edx));
                pc = 0x4F8E50;
                continue;
            }
            0x4F8E50 => {
                ecx = self.m.r32(esp.wrapping_add(0x28));
                eax = self.m.r32(edi);
                edx = self.m.r32(esp.wrapping_add(0x10));
                eax = self.m.r32(eax.wrapping_add(0x18));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F8E63);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F8E63); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8A20, 0x4F8E63);
                ebx = eax;
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x4F8E8B; continue; }
                pc = 0x4F8E69;
                continue;
            }
            0x4F8E69 => {
                eax = self.m.r32(esp.wrapping_add(8));
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F8E78);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F8E78); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8A20, 0x4F8E78);
                edx = self.m.r32(esp.wrapping_add(8));
                eax = self.m.r32(esi);
                eax = self.m.r32(eax.wrapping_add(0x1C));
                ecx = (ebx & 0xFF);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F8E8B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F8E8B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8A20, 0x4F8E8B);
                pc = 0x4F8E8B;
                continue;
            }
            0x4F8E8B => {
                fl_a = self.m.r32(esp.wrapping_add(0x28)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x28)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x28), v); }
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = ebp; fl_b = self.m.r32(esp.wrapping_add(0x20));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F8E50; continue; }
                pc = 0x4F8E99;
                continue;
            }
            0x4F8E99 => {
                eax = self.m.r32(esp.wrapping_add(8));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x24));
                self.m.w32(esp.wrapping_add(8), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F8E20; continue; }
                pc = 0x4F8EAE;
                continue;
            }
            0x4F8EAE => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x1C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F8EB6 => {
                fl_a = eax; fl_b = ecx;
                self.m.w32(esp.wrapping_add(8), (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F8F4B; continue; }
                pc = 0x4F8EC2;
                continue;
            }
            0x4F8EC2 => {
                fl_a = ebp; fl_b = eax;
                ebp = ebp.wrapping_sub(eax);
                self.m.w32(esp.wrapping_add(0x10), (ebp));
                ebp = ebx;
                pc = 0x4F8ED4;
                continue;
            }
            0x4F8ED0 => {
                ebp = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x4F8ED4;
                continue;
            }
            0x4F8ED4 => {
                fl_a = ebp; fl_b = self.m.r32(esp.wrapping_add(0x20));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F8F3A; continue; }
                pc = 0x4F8EDA;
                continue;
            }
            0x4F8EDA => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(esp.wrapping_add(8));
                eax = self.m.r32(esp.wrapping_add(0x28));
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x1C)));
                self.m.w32(esp.wrapping_add(0xC), (ecx));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                pc = 0x4F8EF4;
                continue;
            }
            0x4F8EF4 => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                edx = self.m.r32(esp.wrapping_add(0x14));
                eax = self.m.r32(edi);
                eax = self.m.r32(eax.wrapping_add(0x18));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = ebp;
                edx = edx.wrapping_add(ebp);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F8F09);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F8F09); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8A20, 0x4F8F09);
                ebx = eax;
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x4F8F31; continue; }
                pc = 0x4F8F0F;
                continue;
            }
            0x4F8F0F => {
                eax = self.m.r32(esp.wrapping_add(8));
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F8F1E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F8F1E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8A20, 0x4F8F1E);
                edx = self.m.r32(esp.wrapping_add(8));
                eax = self.m.r32(esi);
                eax = self.m.r32(eax.wrapping_add(0x1C));
                ecx = (ebx & 0xFF);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F8F31);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F8F31); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8A20, 0x4F8F31);
                pc = 0x4F8F31;
                continue;
            }
            0x4F8F31 => {
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = ebp; fl_b = self.m.r32(esp.wrapping_add(0x20));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F8EF4; continue; }
                pc = 0x4F8F3A;
                continue;
            }
            0x4F8F3A => {
                eax = self.m.r32(esp.wrapping_add(8));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x24));
                self.m.w32(esp.wrapping_add(8), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F8ED0; continue; }
                pc = 0x4F8F4B;
                continue;
            }
            0x4F8F4B => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x1C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4f8f90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f8f90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F8F90, 0);
        let mut pc = 0x4F8F90u32;
        loop {
            match pc {
            0x4F8F90 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0xC));
                eax = ebp;
                eax = eax & 0x80000007;
                fl_a = eax; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                if (fl_a as i32) >= 0 { pc = 0x4F8FA7; continue; }
                pc = 0x4F8FA2;
                continue;
            }
            0x4F8FA2 => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                eax = eax | 0xFFFFFFF8;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x4F8FA7;
                continue;
            }
            0x4F8FA7 => {
                ebx = self.m.r32(esp.wrapping_add(0x18));
                if (fl_a.wrapping_sub(fl_b) as u32) != 0 { pc = 0x4F8FFC; continue; }
                pc = 0x4F8FAD;
                continue;
            }
            0x4F8FAD => {
                ecx = ebx;
                ecx = ecx & 0x80000007;
                fl_a = ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x4F8FBC; continue; }
                pc = 0x4F8FB7;
                continue;
            }
            0x4F8FB7 => {
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                ecx = ecx | 0xFFFFFFF8;
                fl_a = ecx; fl_b = 0;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = 0;
                pc = 0x4F8FBC;
                continue;
            }
            0x4F8FBC => {
                if (fl_a.wrapping_sub(fl_b) as u32) != 0 { pc = 0x4F8FFC; continue; }
                pc = 0x4F8FBE;
                continue;
            }
            0x4F8FBE => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x18));
                fl_a = esi; fl_b = self.m.r32(esp.wrapping_add(0x20));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F8FF5; continue; }
                pc = 0x4F8FC9;
                continue;
            }
            0x4F8FC9 => {
                fl_a = ebx; fl_b = ebp;
                ebx = ebx.wrapping_sub(ebp);
                fl_c = (((ebx as i32) >> (3 - 1)) as u32) & 1;
                ebx = (((ebx as i32) >> (3 & 31)) as u32);
                fl_a = ebx; fl_b = 0;
                fl_c = (((ebp as i32) >> (3 - 1)) as u32) & 1;
                ebp = (((ebp as i32) >> (3 & 31)) as u32);
                fl_a = ebp; fl_b = 0;
                pc = 0x4F8FD1;
                continue;
            }
            0x4F8FD1 => {
                edx = self.m.r32(edi.wrapping_add(0x10));
                eax = (self.m.r8(esp.wrapping_add(0x24)) as u32);
                edx = edx.wrapping_mul(esi);
                let addo = ebp;
                edx = edx.wrapping_add(ebp);
                fl_a = edx; fl_b = addo;
                let addo = self.m.r32(edi.wrapping_add(8));
                edx = edx.wrapping_add(self.m.r32(edi.wrapping_add(8)));
                fl_a = edx; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F8FE9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x4F8FE9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8F90, 0x4F8FE9);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = esi; fl_b = self.m.r32(esp.wrapping_add(0x20));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F8FD1; continue; }
                pc = 0x4F8FF5;
                continue;
            }
            0x4F8FF5 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F8FFC => {
                eax = self.m.r32(esp.wrapping_add(0x20));
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                edx = self.m.r32(esp.wrapping_add(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F9014);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6760(&mut r) { self.gen_bt.push(0x4F9014); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F8F90, 0x4F9014);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4f9020 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f9020(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F9020, 0);
        let mut pc = 0x4F9020u32;
        loop {
            match pc {
            0x4F9020 => {
                edx = self.m.r32(esp.wrapping_add(4));
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0x1C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F904A; continue; }
                pc = 0x4F9029;
                continue;
            }
            0x4F9029 => {
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0x24));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F904A; continue; }
                pc = 0x4F902E;
                continue;
            }
            0x4F902E => {
                eax = self.m.r32(esp.wrapping_add(8));
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0x20));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F904A; continue; }
                pc = 0x4F9037;
                continue;
            }
            0x4F9037 => {
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0x28));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F904A; continue; }
                pc = 0x4F903C;
                continue;
            }
            0x4F903C => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x18));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F9046);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F9046); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F9020, 0x4F9046);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F904A => {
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

    /// WA 0x4f9050 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f9050(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F9050, 0);
        let mut pc = 0x4F9050u32;
        loop {
            match pc {
            0x4F9050 => {
                edx = self.m.r32(esp.wrapping_add(4));
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0x1C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F907E; continue; }
                pc = 0x4F9059;
                continue;
            }
            0x4F9059 => {
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0x24));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F907E; continue; }
                pc = 0x4F905E;
                continue;
            }
            0x4F905E => {
                eax = self.m.r32(esp.wrapping_add(8));
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0x20));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F907E; continue; }
                pc = 0x4F9067;
                continue;
            }
            0x4F9067 => {
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0x28));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F907E; continue; }
                pc = 0x4F906C;
                continue;
            }
            0x4F906C => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ecx);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x1C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F907C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F907C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F9050, 0x4F907C);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x4F907E;
                continue;
            }
            0x4F907E => {
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4f9090 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f9090(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F9090, 0);
        let mut pc = 0x4F9090u32;
        loop {
            match pc {
            0x4F9090 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0xC));
                fl_a = esi; fl_b = self.m.r32(esp.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F90D6; continue; }
                pc = 0x4F909E;
                continue;
            }
            0x4F909E => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x18));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x14));
                fl_a = ebx; fl_b = ebp;
                ebx = ebx.wrapping_sub(ebp);
                pc = 0x4F90B0;
                continue;
            }
            0x4F90B0 => {
                eax = (self.m.r8(esp.wrapping_add(0x24)) as u32);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi.wrapping_add(0x10));
                eax = eax.wrapping_mul(esi);
                let addo = self.m.r32(edi.wrapping_add(8));
                eax = eax.wrapping_add(self.m.r32(edi.wrapping_add(8)));
                fl_a = eax; fl_b = addo;
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F90C8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x4F90C8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F9090, 0x4F90C8);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = esi; fl_b = self.m.r32(esp.wrapping_add(0x20));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F90B0; continue; }
                pc = 0x4F90D4;
                continue;
            }
            0x4F90D4 => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x4F90D6;
                continue;
            }
            0x4F90D6 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4f90e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f90e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F90E0, 0);
        let mut pc = 0x4F90E0u32;
        loop {
            match pc {
            0x4F90E0 => {
                eax = self.m.r32(esp.wrapping_add(4));
                edx = self.m.r32(esp.wrapping_add(8));
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = (self.m.r8(esp.wrapping_add(0x14)) as u32);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ecx.wrapping_add(0x10));
                edx = edx.wrapping_mul(self.m.r32(esp.wrapping_add(0x14)));
                let addo = self.m.r32(ecx.wrapping_add(8));
                edx = edx.wrapping_add(self.m.r32(ecx.wrapping_add(8)));
                fl_a = edx; fl_b = addo;
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F9104);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x4F9104); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F90E0, 0x4F9104);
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

    /// WA 0x4f9110 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f9110(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F9110, 0);
        let mut pc = 0x4F9110u32;
        loop {
            match pc {
            0x4F9110 => {
                eax = self.m.r32(ecx.wrapping_add(0x10));
                edx = self.m.r32(esp.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0xC));
                eax = eax.wrapping_mul(esi);
                let addo = self.m.r32(ecx.wrapping_add(8));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(8)));
                fl_a = eax; fl_b = addo;
                let addo = self.m.r32(esp.wrapping_add(8));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(8)));
                fl_a = eax; fl_b = addo;
                fl_a = esi; fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F913C; continue; }
                pc = 0x4F912A;
                continue;
            }
            0x4F912A => {
                fl_a = edx; fl_b = esi;
                edx = edx.wrapping_sub(esi);
                esi = edx;
                edx = (edx & !0xFF) | (((self.m.r8(esp.wrapping_add(0x14)) as u32)) & 0xFF);
                pc = 0x4F9132;
                continue;
            }
            0x4F9132 => {
                self.m.w8(eax, ((edx & 0xFF)) as u8);
                let addo = self.m.r32(ecx.wrapping_add(0x10));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(0x10)));
                fl_a = eax; fl_b = addo;
                fl_a = esi; fl_b = 1;
                esi = esi.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x4F9132; continue; }
                pc = 0x4F913C;
                continue;
            }
            0x4F913C => {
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

    /// WA 0x4f9140 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f9140(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F9140, 0);
        let mut pc = 0x4F9140u32;
        loop {
            match pc {
            0x4F9140 => {
                edx = self.m.r32(esp.wrapping_add(4));
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0x1C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F916E; continue; }
                pc = 0x4F9149;
                continue;
            }
            0x4F9149 => {
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0x24));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F916E; continue; }
                pc = 0x4F914E;
                continue;
            }
            0x4F914E => {
                eax = self.m.r32(esp.wrapping_add(8));
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0x20));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F916E; continue; }
                pc = 0x4F9157;
                continue;
            }
            0x4F9157 => {
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0x28));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F916E; continue; }
                pc = 0x4F915C;
                continue;
            }
            0x4F915C => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ecx.wrapping_add(0x10));
                esi = esi.wrapping_mul(eax);
                let addo = self.m.r32(ecx.wrapping_add(8));
                esi = esi.wrapping_add(self.m.r32(ecx.wrapping_add(8)));
                fl_a = esi; fl_b = addo;
                eax = (self.m.r8(esi.wrapping_add(edx.wrapping_mul(1))) as u32);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F916E => {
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

    /// WA 0x4f9180 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f9180(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F9180, 0);
        let mut pc = 0x4F9180u32;
        loop {
            match pc {
            0x4F9180 => {
                edx = self.m.r32(esp.wrapping_add(4));
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0x1C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F91AE; continue; }
                pc = 0x4F9189;
                continue;
            }
            0x4F9189 => {
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0x24));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F91AE; continue; }
                pc = 0x4F918E;
                continue;
            }
            0x4F918E => {
                eax = self.m.r32(esp.wrapping_add(8));
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0x20));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F91AE; continue; }
                pc = 0x4F9197;
                continue;
            }
            0x4F9197 => {
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0x28));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F91AE; continue; }
                pc = 0x4F919C;
                continue;
            }
            0x4F919C => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ecx.wrapping_add(0x10));
                esi = esi.wrapping_mul(eax);
                let addo = self.m.r32(ecx.wrapping_add(8));
                esi = esi.wrapping_add(self.m.r32(ecx.wrapping_add(8)));
                fl_a = esi; fl_b = addo;
                eax = (eax & !0xFF) | (((self.m.r8(esp.wrapping_add(0x10)) as u32)) & 0xFF);
                self.m.w8(esi.wrapping_add(edx.wrapping_mul(1)), ((eax & 0xFF)) as u8);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x4F91AE;
                continue;
            }
            0x4F91AE => {
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4f91c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f91c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F91C0, 0);
        let mut pc = 0x4F91C0u32;
        loop {
            match pc {
            0x4F91C0 => {
                ecx = self.m.r32(esp.wrapping_add(4));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = self.m.r32(esi.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x40;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F9228; continue; }
                pc = 0x4F91D3;
                continue;
            }
            0x4F91D3 => {
                fl_a = ecx; fl_b = self.m.r32(esi.wrapping_add(0x1C));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F9228; continue; }
                pc = 0x4F91D8;
                continue;
            }
            0x4F91D8 => {
                ebx = self.m.r32(esi.wrapping_add(0x18));
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x4F9228; continue; }
                pc = 0x4F91DF;
                continue;
            }
            0x4F91DF => {
                edx = self.m.r32(esi.wrapping_add(0x10));
                fl_a = edx; fl_b = edi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F9228; continue; }
                pc = 0x4F91E6;
                continue;
            }
            0x4F91E6 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x4F91EC; continue; }
                pc = 0x4F91EA;
                continue;
            }
            0x4F91EA => {
                eax = edx;
                pc = 0x4F91EC;
                continue;
            }
            0x4F91EC => {
                fl_a = ebx; fl_b = edi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F91F2; continue; }
                pc = 0x4F91F0;
                continue;
            }
            0x4F91F0 => {
                edi = ebx;
                pc = 0x4F91F2;
                continue;
            }
            0x4F91F2 => {
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F921D; continue; }
                pc = 0x4F91F6;
                continue;
            }
            0x4F91F6 => {
                ebx = self.m.r32(esp.wrapping_add(0x18));
                ebp = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x4F9204;
                continue;
            }
            0x4F9200 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x4F9204;
                continue;
            }
            0x4F9204 => {
                edx = self.m.r32(esi.wrapping_add(4));
                edx = edx.wrapping_mul(ecx);
                ecx = edx.wrapping_add(eax.wrapping_mul(8));
                edx = self.m.r32(esi);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = edi;
                self.m.w32(ecx.wrapping_add(edx.wrapping_mul(1)), (ebp));
                self.m.w32(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(4), (ebx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F9200; continue; }
                pc = 0x4F921D;
                continue;
            }
            0x4F921D => {
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F9228 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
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

    /// WA 0x4f9230 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f9230(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F9230, 0);
        let mut pc = 0x4F9230u32;
        loop {
            match pc {
            0x4F9230 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                edx = 1;
                pc = 0x4F9240;
                continue;
            }
            0x4F9240 => {
                fl_a = edi; fl_b = edx;
                edi = edi.wrapping_sub(edx);
                ebx = ebp;
                ecx = edi;
                ebx = (((ebx as i32) >> ((ecx & 0xFF) & 31)) as u32);
                fl_a = ebx; fl_b = 0;
                fl_a = (((edx & 0xFF) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x4F9260; continue; }
                pc = 0x4F924C;
                continue;
            }
            0x4F924C => {
                ecx = self.m.r32(eax.wrapping_add(0xC));
                esi = self.m.r32(eax.wrapping_add(4));
                let addo = ecx;
                esi = esi.wrapping_add(ecx);
                fl_a = esi; fl_b = addo;
                ecx = self.m.r32(eax.wrapping_add(8));
                ebx = 0x80;
                ebx = (((ebx as i32) >> ((ecx & 0xFF) & 31)) as u32);
                fl_a = ebx; fl_b = 0;
                { let v = ((self.m.r8(esi) as u32) | (ebx & 0xFF)) as u8; self.m.w8(esi, v); }
                fl_a = (((self.m.r8(esi) as u32)) & 0xFF); fl_b = 0;
                pc = 0x4F9260;
                continue;
            }
            0x4F9260 => {
                let addo = edx;
                { let v = (self.m.r32(eax.wrapping_add(8)).wrapping_add(edx)); self.m.w32(eax.wrapping_add(8), v); }
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = addo;
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 8;
                if fl_a != fl_b { pc = 0x4F9283; continue; }
                pc = 0x4F9269;
                continue;
            }
            0x4F9269 => {
                ecx = self.m.r32(eax);
                self.m.w32(eax.wrapping_add(4), (ecx));
                esi = self.m.r32(eax.wrapping_add(4));
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax, (ecx));
                ecx = self.m.r32(eax.wrapping_add(0xC));
                self.m.w8(ecx.wrapping_add(esi.wrapping_mul(1)), (0) as u8);
                self.m.w32(eax.wrapping_add(8), (0));
                pc = 0x4F9283;
                continue;
            }
            0x4F9283 => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x4F9240; continue; }
                pc = 0x4F9287;
                continue;
            }
            0x4F9287 => {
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

    /// WA 0x4f9300 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f9300(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F9300, 0);
        let mut pc = 0x4F9300u32;
        loop {
            match pc {
            0x4F9300 => {
                ecx = self.m.r32(esi.wrapping_add(8));
                edx = self.m.r32(esi.wrapping_add(0xC));
                fl_a = ecx; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F9316; continue; }
                pc = 0x4F930A;
                continue;
            }
            0x4F930A => {
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                eax = ecx;
                eax = eax.wrapping_mul(0x64);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = self.m.r32(esi.wrapping_add(4)) as i32 as i64; if d == 0 { return Err(Gap::Insn(0x4F9312)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F9316 => {
                eax = self.m.r32(esi.wrapping_add(4));
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                eax = eax.wrapping_mul(0x64);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = self.m.r32(esi.wrapping_add(4)) as i32 as i64; if d == 0 { return Err(Gap::Insn(0x4F9321)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4f9330 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f9330(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F9330, 0);
        let mut pc = 0x4F9330u32;
        loop {
            match pc {
            0x4F9330 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(eax.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                ecx = self.m.r32(eax.wrapping_add(0xC));
                edx = edi.wrapping_add(0xB);
                edx = edx & 0xFFFFFFFC;
                fl_a = edx; fl_b = 0;
                fl_a = esi; fl_b = ecx;
                ebx = esi.wrapping_add(edx.wrapping_mul(1));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F9352; continue; }
                pc = 0x4F9348;
                continue;
            }
            0x4F9348 => {
                fl_a = ebx; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F9363; continue; }
                pc = 0x4F934C;
                continue;
            }
            0x4F934C => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F9352 => {
                fl_a = ebx; fl_b = self.m.r32(eax.wrapping_add(4));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F9363; continue; }
                pc = 0x4F9357;
                continue;
            }
            0x4F9357 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F9363; continue; }
                pc = 0x4F935D;
                continue;
            }
            0x4F935D => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F9363 => {
                ecx = self.m.r32(eax);
                let addo = esi;
                ecx = ecx.wrapping_add(esi);
                fl_a = ecx; fl_b = addo;
                self.m.w32(ecx, (edi));
                self.m.w32(ecx.wrapping_add(4), (0));
                edi = self.m.r32(eax.wrapping_add(0x10));
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x4F937A; continue; }
                pc = 0x4F9377;
                continue;
            }
            0x4F9377 => {
                self.m.w32(edi.wrapping_add(4), (ecx));
                pc = 0x4F937A;
                continue;
            }
            0x4F937A => {
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = 0;
                self.m.w32(eax.wrapping_add(0x10), (ecx));
                if fl_a != fl_b { pc = 0x4F9386; continue; }
                pc = 0x4F9383;
                continue;
            }
            0x4F9383 => {
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                pc = 0x4F9386;
                continue;
            }
            0x4F9386 => {
                let addo = 1;
                { let v = (self.m.r32(eax.wrapping_add(0x18)).wrapping_add(1)); self.m.w32(eax.wrapping_add(0x18), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x18)); fl_b = addo;
                let addo = edx;
                esi = esi.wrapping_add(edx);
                fl_a = esi; fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax.wrapping_add(8), (esi));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ecx.wrapping_add(8);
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

    /// WA 0x4f93a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f93a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F93A0, 0);
        let mut pc = 0x4F93A0u32;
        loop {
            match pc {
            0x4F93A0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(eax.wrapping_add(0x14));
                fl_a = ebx & ebx; fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x4F941C; continue; }
                pc = 0x4F93AA;
                continue;
            }
            0x4F93AA => {
                pc = 0x4F93B0;
                continue;
            }
            0x4F93B0 => {
                edi = self.m.r32(ebx);
                edx = self.m.r32(esi.wrapping_add(8));
                eax = self.m.r32(esi.wrapping_add(0xC));
                ecx = edi.wrapping_add(0xB);
                ecx = ecx & 0xFFFFFFFC;
                fl_a = ecx; fl_b = 0;
                fl_a = edx; fl_b = eax;
                ebp = edx.wrapping_add(ecx.wrapping_mul(1));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F93C9; continue; }
                pc = 0x4F93C5;
                continue;
            }
            0x4F93C5 => {
                fl_a = ebp; fl_b = eax;
                pc = 0x4F93D2;
                continue;
            }
            0x4F93C9 => {
                fl_a = ebp; fl_b = self.m.r32(esi.wrapping_add(4));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F93D4; continue; }
                pc = 0x4F93CE;
                continue;
            }
            0x4F93CE => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = eax;
                pc = 0x4F93D2;
                continue;
            }
            0x4F93D2 => {
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F9425; continue; }
                pc = 0x4F93D4;
                continue;
            }
            0x4F93D4 => {
                eax = self.m.r32(esi);
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                self.m.w32(eax, (edi));
                self.m.w32(eax.wrapping_add(4), (0));
                edi = self.m.r32(esi.wrapping_add(0x10));
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x4F93EB; continue; }
                pc = 0x4F93E8;
                continue;
            }
            0x4F93E8 => {
                self.m.w32(edi.wrapping_add(4), (eax));
                pc = 0x4F93EB;
                continue;
            }
            0x4F93EB => {
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = 0;
                self.m.w32(esi.wrapping_add(0x10), (eax));
                if fl_a != fl_b { pc = 0x4F93F7; continue; }
                pc = 0x4F93F4;
                continue;
            }
            0x4F93F4 => {
                self.m.w32(esi.wrapping_add(0x14), (eax));
                pc = 0x4F93F7;
                continue;
            }
            0x4F93F7 => {
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0x18)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0x18), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x18)); fl_b = addo;
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                let addo = 8;
                eax = eax.wrapping_add(8);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_add(8), (edx));
                if fl_a == 0 { pc = 0x4F9425; continue; }
                pc = 0x4F9405;
                continue;
            }
            0x4F9405 => {
                ecx = self.m.r32(ebx);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebx.wrapping_add(8);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F9412);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x4F9412); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F93A0, 0x4F9412);
                ebx = self.m.r32(ebx.wrapping_add(4));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a != 0 { pc = 0x4F93B0; continue; }
                pc = 0x4F941C;
                continue;
            }
            0x4F941C => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F9425 => {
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

    /// WA 0x4f9430 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f9430(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F9430, 0);
        let mut pc = 0x4F9430u32;
        loop {
            match pc {
            0x4F9430 => {
                fl_a = (((self.m.r8(esp.wrapping_add(4)) as u32) & 1) & 0xFF); fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                self.m.w32(esi, (0x664178));
                if fl_a == 0 { pc = 0x4F9449; continue; }
                pc = 0x4F9440;
                continue;
            }
            0x4F9440 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F9446);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x4F9446); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F9430, 0x4F9446);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x4F9449;
                continue;
            }
            0x4F9449 => {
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

    /// WA 0x4f9450 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f9450(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F9450, 0);
        let mut pc = 0x4F9450u32;
        loop {
            match pc {
            0x4F9450 => {
                self.m.w32(esi.wrapping_add(4), (eax));
                self.m.w32(esi, (0x664180));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x13C), (8));
                self.m.w32(esi.wrapping_add(0x144), (edi));
                self.m.w32(esi.wrapping_add(0x148), (edi));
                self.m.w32(esi.wrapping_add(0x140), (edi));
                self.m.w32(esi.wrapping_add(0x138), (edi));
                self.m.w32(esi.wrapping_add(0x14C), (edi));
                self.m.w32(esi.wrapping_add(0x150), (edi));
                self.m.w32(esi.wrapping_add(0x154), (edi));
                self.m.w32(esi.wrapping_add(0x158), (edi));
                self.m.w32(esi.wrapping_add(0x134), (1));
                self.m.w32(esi.wrapping_add(0x130), (0x664144));
                { let v = 0x100; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi.wrapping_add(0x30);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0xC), (edi));
                self.m.w32(esi.wrapping_add(0x10), (edi));
                self.m.w32(esi.wrapping_add(0x14), (edi));
                self.m.w32(esi.wrapping_add(0x18), (edi));
                self.m.w32(esi.wrapping_add(0x1C), (edi));
                self.m.w32(esi.wrapping_add(0x20), (edi));
                self.m.w32(esi.wrapping_add(0x24), (edi));
                self.m.w32(esi.wrapping_add(0x28), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F94D1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x4F94D1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F9450, 0x4F94D1);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x2C), (edi));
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

    /// WA 0x4f94e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f94e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F94E0, 0);
        let mut pc = 0x4F94E0u32;
        loop {
            match pc {
            0x4F94E0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F94E8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9500(&mut r) { self.gen_bt.push(0x4F94E8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F94E0, 0x4F94E8);
                fl_a = (((self.m.r8(esp.wrapping_add(8)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x4F94F8; continue; }
                pc = 0x4F94EF;
                continue;
            }
            0x4F94EF => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F94F5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x4F94F5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F94E0, 0x4F94F5);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x4F94F8;
                continue;
            }
            0x4F94F8 => {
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

    /// WA 0x4f9500 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f9500(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F9500, 0);
        let mut pc = 0x4F9500u32;
        loop {
            match pc {
            0x4F9500 => {
                fl_a = self.m.r32(esi.wrapping_add(0x20)); fl_b = 0;
                self.m.w32(esi, (0x664180));
                if fl_a == fl_b { pc = 0x4F953F; continue; }
                pc = 0x4F950C;
                continue;
            }
            0x4F950C => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x24)); fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4F953F; continue; }
                pc = 0x4F9513;
                continue;
            }
            0x4F9513 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4F9520;
                continue;
            }
            0x4F9520 => {
                eax = self.m.r32(esi.wrapping_add(0x20));
                fl_a = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(8)); fl_b = 0;
                eax = eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(8);
                if fl_a == fl_b { pc = 0x4F9534; continue; }
                pc = 0x4F952E;
                continue;
            }
            0x4F952E => {
                self.m.w32(eax, (0));
                pc = 0x4F9534;
                continue;
            }
            0x4F9534 => {
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                let addo = 0xC;
                ecx = ecx.wrapping_add(0xC);
                fl_a = ecx; fl_b = addo;
                fl_a = edx; fl_b = self.m.r32(esi.wrapping_add(0x24));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F9520; continue; }
                pc = 0x4F953F;
                continue;
            }
            0x4F953F => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4F954F; continue; }
                pc = 0x4F9546;
                continue;
            }
            0x4F9546 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F954C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x4F954C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F9500, 0x4F954C);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x4F954F;
                continue;
            }
            0x4F954F => {
                fl_a = self.m.r32(esi.wrapping_add(0x134)); fl_b = 0;
                self.m.w32(esi.wrapping_add(0x130), (0x6640EC));
                if fl_a != fl_b { pc = 0x4F9571; continue; }
                pc = 0x4F9562;
                continue;
            }
            0x4F9562 => {
                ecx = self.m.r32(esi.wrapping_add(0x138));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F956E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x4F956E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F9500, 0x4F956E);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x4F9571;
                continue;
            }
            0x4F9571 => {
                self.m.w32(esi, (0x664178));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4f9580 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f9580(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F9580, 0);
        let mut pc = 0x4F9580u32;
        loop {
            match pc {
            0x4F9580 => {
                eax = self.m.r32(esp.wrapping_add(4));
                ecx = self.m.r32(ecx.wrapping_add(0x20));
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                self.m.w32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(8), (0));
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4f95a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f95a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F95A0, 0);
        let mut pc = 0x4F95A0u32;
        loop {
            match pc {
            0x4F95A0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                edi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F95B3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_566520(&mut r) { self.gen_bt.push(0x4F95B3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F95A0, 0x4F95B3);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4F95C8; continue; }
                pc = 0x4F95B7;
                continue;
            }
            0x4F95B7 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(eax.wrapping_add(4));
                edx = self.m.r32(edx.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F95C4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F95C4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F95A0, 0x4F95C4);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x4F961F; continue; }
                pc = 0x4F95C8;
                continue;
            }
            0x4F95C8 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F95CE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5666d0(&mut r) { self.gen_bt.push(0x4F95CE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F95A0, 0x4F95CE);
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x4F95DA; continue; }
                pc = 0x4F95D4;
                continue;
            }
            0x4F95D4 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F95DA => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x10));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F95E4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F95E4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F95A0, 0x4F95E4);
                ebx = eax;
                eax = ebx.wrapping_add(3);
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                let addo = 0x20;
                eax = eax.wrapping_add(0x20);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F95F5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x4F95F5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F95A0, 0x4F95F5);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F9600);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x4F9600); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F95A0, 0x4F9600);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(edi.wrapping_add(0x2C), (ebp));
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x14));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F9611);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F9611); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F95A0, 0x4F9611);
                edx = self.m.r32(esi);
                eax = self.m.r32(edx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F961B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F961B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F95A0, 0x4F961B);
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x4F961F;
                continue;
            }
            0x4F961F => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x20));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F9632);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9640(&mut r) { self.gen_bt.push(0x4F9632); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F95A0, 0x4F9632);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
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

    /// WA 0x4f9640 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f9640(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F9640, 0);
        let mut pc = 0x4F9640u32;
        loop {
            match pc {
            0x4F9640 => {
                edx = self.m.r32(esp.wrapping_add(8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(8), (eax));
                eax = self.m.r32(esp.wrapping_add(8));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(0xC), (edx));
                edx = self.m.r32(eax.wrapping_add(4));
                let addo = edx;
                { let v = (self.m.r32(0x7A0864).wrapping_add(edx)); self.m.w32(0x7A0864, v); }
                fl_a = self.m.r32(0x7A0864); fl_b = addo;
                esi = eax.wrapping_add(4);
                edx = (self.m.r16(esi.wrapping_add(4)) as u32);
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                ebp = (edx & 0xFFFF);
                edx = self.m.r32(0x7A0870);
                let addo = ebp;
                edx = edx.wrapping_add(ebp);
                fl_a = edx; fl_b = addo;
                let addo = 2;
                esi = esi.wrapping_add(2);
                fl_a = esi; fl_b = addo;
                edx = edx.wrapping_add(ebp.wrapping_mul(2));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebp & ebp; fl_b = 0;
                self.m.w32(0x7A0870, (edx));
                self.m.w8(edi.wrapping_add(0x30), (0) as u8);
                if (fl_a as i32) <= 0 { pc = 0x4F969F; continue; }
                pc = 0x4F9685;
                continue;
            }
            0x4F9685 => {
                eax = self.m.r32(esi);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F968D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5412b0(&mut r) { self.gen_bt.push(0x4F968D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F9640, 0x4F968D);
                self.m.w8(edi.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x31), ((eax & 0xFF)) as u8);
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                let addo = 3;
                esi = esi.wrapping_add(3);
                fl_a = esi; fl_b = addo;
                fl_a = ebx; fl_b = ebp;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F9685; continue; }
                pc = 0x4F969B;
                continue;
            }
            0x4F969B => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x4F969F;
                continue;
            }
            0x4F969F => {
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                let addo = 3;
                esi = esi.wrapping_add(3);
                fl_a = esi; fl_b = addo;
                esi = esi & 0xFFFFFFFC;
                fl_a = esi; fl_b = 0;
                let addo = eax;
                esi = esi.wrapping_add(eax);
                fl_a = esi; fl_b = addo;
                eax = self.m.r32(esi);
                self.m.w32(edi.wrapping_add(0x14), (eax));
                ecx = esi.wrapping_add(4);
                self.m.w32(edi.wrapping_add(0x10), (ecx));
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                ecx = ecx.wrapping_add(eax.wrapping_mul(4));
                eax = self.m.r32(ecx);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                self.m.w32(edi.wrapping_add(0x18), (ecx));
                edx = eax.wrapping_add(eax.wrapping_mul(2));
                ecx = ecx.wrapping_add(edx.wrapping_mul(4));
                self.m.w32(edi.wrapping_add(0x1C), (eax));
                eax = self.m.r32(ecx);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                edx = eax.wrapping_add(eax.wrapping_mul(2));
                self.m.w32(edi.wrapping_add(0x20), (ecx));
                edx = ecx.wrapping_add(edx.wrapping_mul(4));
                esi = 0;
                fl_a = 0; fl_b = 0;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = esi;
                self.m.w32(edi.wrapping_add(0x24), (eax));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4F96F8; continue; }
                pc = 0x4F96E4;
                continue;
            }
            0x4F96E4 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4F96E6;
                continue;
            }
            0x4F96E6 => {
                ebx = self.m.r32(edi.wrapping_add(0x20));
                self.m.w32(ebx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(8), (esi));
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 0xC;
                eax = eax.wrapping_add(0xC);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(edi.wrapping_add(0x24));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F96E6; continue; }
                pc = 0x4F96F8;
                continue;
            }
            0x4F96F8 => {
                eax = self.m.r32(edi.wrapping_add(0x14));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(edi.wrapping_add(0x28), (edx));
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

    /// WA 0x4f9710 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f9710(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F9710, 0);
        let mut pc = 0x4F9710u32;
        loop {
            match pc {
            0x4F9710 => {
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(8));
                eax = eax.wrapping_sub(self.m.r32(esi.wrapping_add(8)));
                ecx = self.m.r32(esi.wrapping_add(0xC));
                eax = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(4)));
                ecx = self.m.r32(esi.wrapping_add(0x10));
                fl_a = ecx & ecx; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x14));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x1C));
                if fl_a == 0 { pc = 0x4F98B2; continue; }
                pc = 0x4F972E;
                continue;
            }
            0x4F972E => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x4F98B2; continue; }
                pc = 0x4F9736;
                continue;
            }
            0x4F9736 => {
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x14));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F98B2; continue; }
                pc = 0x4F973F;
                continue;
            }
            0x4F973F => {
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                ecx = ecx.wrapping_add(eax.wrapping_mul(4));
                eax = (self.m.r16(ecx) as u32);
                fl_a = (((eax & 0xFF) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x4F9754; continue; }
                pc = 0x4F974C;
                continue;
            }
            0x4F974C => {
                edx = edx & 0xFFFF;
                fl_a = edx; fl_b = 0;
                pc = 0x4F9769;
                continue;
            }
            0x4F9754 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x4F975C; continue; }
                pc = 0x4F9758;
                continue;
            }
            0x4F9758 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4F9769;
                continue;
            }
            0x4F975C => {
                fl_a = edx; fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F9769; continue; }
                pc = 0x4F9764;
                continue;
            }
            0x4F9764 => {
                edx = 0xFFFF;
                pc = 0x4F9769;
                continue;
            }
            0x4F9769 => {
                fl_a = (((eax & 0xFF) & 2) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x4F9786; continue; }
                pc = 0x4F976D;
                continue;
            }
            0x4F976D => {
                edx = edx & 0xFFFF;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F9786; continue; }
                pc = 0x4F977D;
                continue;
            }
            0x4F977D => {
                eax = 0x1FFFE;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = eax;
                pc = 0x4F9786;
                continue;
            }
            0x4F9786 => {
                eax = (self.m.r16(ecx.wrapping_add(8)) as u32);
                fl_a = eax & 0x8000; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x4F97C6; continue; }
                pc = 0x4F9792;
                continue;
            }
            0x4F9792 => {
                eax = (self.m.r16(ecx.wrapping_add(8)) as u32);
                edi = eax;
                eax = eax & 0x7F;
                fl_a = eax; fl_b = 0;
                fl_c = (edi >> (8 - 1)) & 1;
                edi = (edi >> (8 & 31));
                fl_a = edi; fl_b = 0;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edi = edi & 0x7F;
                fl_a = edi; fl_b = 0;
                fl_c = (((eax as i32) >> (5 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (5 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_c = ((edi as u64) >> (32 - 16)) as u32 & 1;
                edi = edi.wrapping_shl(0x10 & 31);
                fl_a = edi; fl_b = 0;
                fl_c = (((edi as i32) >> (5 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (5 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(esp.wrapping_add(0x28));
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                self.m.w32(edx, (eax));
                eax = (self.m.r16(ecx.wrapping_add(6)) as u32);
                pc = 0x4F97DF;
                continue;
            }
            0x4F97C6 => {
                eax = (eax & 0xFFFF);
                eax = eax.wrapping_mul(edx);
                edx = (self.m.r16(ecx.wrapping_add(6)) as u32);
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = self.m.r32(esp.wrapping_add(0x28));
                self.m.w32(edx, (0));
                pc = 0x4F97DF;
                continue;
            }
            0x4F97DF => {
                edi = eax.wrapping_add(eax.wrapping_mul(2));
                eax = self.m.r32(esi.wrapping_add(0x18));
                let addo = edi;
                edi = edi.wrapping_add(edi);
                fl_a = edi; fl_b = addo;
                let addo = edi;
                edi = edi.wrapping_add(edi);
                fl_a = edi; fl_b = addo;
                edx = (self.m.r16(eax.wrapping_add(edi.wrapping_mul(1)).wrapping_add(4)) as u32);
                eax = self.m.r32(esp.wrapping_add(0x18));
                self.m.w32(eax, (edx));
                edx = self.m.r32(esi.wrapping_add(0x18));
                eax = (self.m.r16(edx.wrapping_add(edi.wrapping_mul(1)).wrapping_add(6)) as u32);
                self.m.w32(ebx, (eax));
                edx = self.m.r32(esi.wrapping_add(0x18));
                eax = (self.m.r16(edx.wrapping_add(edi.wrapping_mul(1)).wrapping_add(8)) as u32);
                self.m.w32(ebp, (eax));
                edx = self.m.r32(esi.wrapping_add(0x18));
                eax = (self.m.r16(edx.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0xA)) as u32);
                edx = self.m.r32(esp.wrapping_add(0x24));
                self.m.w32(edx, (eax));
                fl_a = eax; fl_b = self.m.r32(ebx);
                eax = eax.wrapping_sub(self.m.r32(ebx));
                ebp = self.m.r32(ebp);
                edx = self.m.r32(esp.wrapping_add(0x18));
                fl_a = ebp; fl_b = self.m.r32(edx);
                ebp = ebp.wrapping_sub(self.m.r32(edx));
                edx = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(esp.wrapping_add(0x28), (eax));
                eax = (self.m.r16(ecx.wrapping_add(2)) as u32);
                self.m.w32(edx, (eax));
                eax = (self.m.r16(ecx.wrapping_add(4)) as u32);
                ecx = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(ecx, (eax));
                edx = self.m.r32(esi.wrapping_add(0x18));
                ecx = (self.m.r16(edx.wrapping_add(edi.wrapping_mul(1))) as u32);
                eax = self.m.r32(esi.wrapping_add(0x20));
                ebx = ecx.wrapping_add(ecx.wrapping_mul(2));
                let addo = ebx;
                ebx = ebx.wrapping_add(ebx);
                fl_a = ebx; fl_b = addo;
                let addo = ebx;
                ebx = ebx.wrapping_add(ebx);
                fl_a = ebx; fl_b = addo;
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4F9881; continue; }
                pc = 0x4F9853;
                continue;
            }
            0x4F9853 => {
                eax = self.m.r32(eax.wrapping_add(4));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(4));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F9861);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fa950(&mut r) { self.gen_bt.push(0x4F9861); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F9710, 0x4F9861);
                edx = self.m.r32(esi.wrapping_add(0x20));
                self.m.w32(edx.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(8), (eax));
                eax = self.m.r32(esi.wrapping_add(0x20));
                edx = self.m.r32(esi.wrapping_add(0x28));
                let addo = self.m.r32(eax.wrapping_add(ebx.wrapping_mul(1)));
                edx = edx.wrapping_add(self.m.r32(eax.wrapping_add(ebx.wrapping_mul(1))));
                fl_a = edx; fl_b = addo;
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                eax = self.m.r32(eax.wrapping_add(8));
                ecx = esi.wrapping_add(0x30);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F9881);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b29e0(&mut r) { self.gen_bt.push(0x4F9881); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F9710, 0x4F9881);
                pc = 0x4F9881;
                continue;
            }
            0x4F9881 => {
                ecx = self.m.r32(esi.wrapping_add(0x18));
                edx = (self.m.r16(ecx.wrapping_add(edi.wrapping_mul(1)).wrapping_add(2)) as u32);
                ecx = self.m.r32(esi.wrapping_add(0x20));
                let addo = self.m.r32(ecx.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(8));
                edx = edx.wrapping_add(self.m.r32(ecx.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(8)));
                fl_a = edx; fl_b = addo;
                ecx = self.m.r32(esp.wrapping_add(0x28));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(0x130);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp;
                self.m.w32(esp.wrapping_add(0x24), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F98A8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6470(&mut r) { self.gen_bt.push(0x4F98A8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F9710, 0x4F98A8);
                eax = self.m.r32(esp.wrapping_add(0x18));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x20);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F98B2 => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x20);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4f98c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f98c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F98C0, 0);
        let mut pc = 0x4F98C0u32;
        loop {
            match pc {
            0x4F98C0 => {
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(8));
                eax = eax.wrapping_sub(self.m.r32(ecx.wrapping_add(8)));
                edx = self.m.r32(ecx.wrapping_add(0xC));
                eax = self.m.r32(edx.wrapping_add(eax.wrapping_mul(4)));
                edx = self.m.r32(ecx.wrapping_add(0x10));
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x4F9936; continue; }
                pc = 0x4F98D0;
                continue;
            }
            0x4F98D0 => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x4F9936; continue; }
                pc = 0x4F98D4;
                continue;
            }
            0x4F98D4 => {
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0x14));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4F9936; continue; }
                pc = 0x4F98D9;
                continue;
            }
            0x4F98D9 => {
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                ecx = (self.m.r16(edx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0xA)) as u32);
                eax = edx.wrapping_add(eax.wrapping_mul(4));
                edx = self.m.r32(esp.wrapping_add(4));
                fl_c = ((ecx as u64) >> (32 - 8)) as u32 & 1;
                ecx = ecx.wrapping_shl(8 & 31);
                fl_a = ecx; fl_b = 0;
                self.m.w32(edx, (ecx));
                ecx = (self.m.r8(eax) as u32);
                edx = self.m.r32(esp.wrapping_add(8));
                ecx = ecx & 1;
                fl_a = ecx; fl_b = 0;
                self.m.w32(edx, (ecx));
                ecx = (self.m.r16(eax.wrapping_add(8)) as u32);
                fl_a = ecx & 0x8000; fl_b = 0;
                if fl_a == 0 { pc = 0x4F9913; continue; }
                pc = 0x4F9905;
                continue;
            }
            0x4F9905 => {
                self.m.w32(esi, (1));
                eax = 0x664170;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F9913 => {
                fl_a = (((self.m.r8(eax) as u32) & 2) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x4F9929; continue; }
                pc = 0x4F9918;
                continue;
            }
            0x4F9918 => {
                eax = (ecx & 0xFFFF);
                ecx = eax.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(1);
                self.m.w32(esi, (ecx));
                eax = 0x664170;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F9929 => {
                edx = (ecx & 0xFFFF);
                self.m.w32(esi, (edx));
                eax = 0x664170;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F9936 => {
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

    /// WA 0x4f9940 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f9940(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F9940, 0);
        let mut pc = 0x4F9940u32;
        loop {
            match pc {
            0x4F9940 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                edi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F9953);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_566520(&mut r) { self.gen_bt.push(0x4F9953); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F9940, 0x4F9953);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4F9968; continue; }
                pc = 0x4F9957;
                continue;
            }
            0x4F9957 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(eax.wrapping_add(4));
                edx = self.m.r32(edx.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F9964);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F9964); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F9940, 0x4F9964);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x4F99BF; continue; }
                pc = 0x4F9968;
                continue;
            }
            0x4F9968 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F996E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5666d0(&mut r) { self.gen_bt.push(0x4F996E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F9940, 0x4F996E);
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x4F997A; continue; }
                pc = 0x4F9974;
                continue;
            }
            0x4F9974 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F997A => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x10));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F9984);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F9984); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F9940, 0x4F9984);
                ebx = eax;
                eax = ebx.wrapping_add(3);
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                let addo = 0x20;
                eax = eax.wrapping_add(0x20);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F9995);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x4F9995); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F9940, 0x4F9995);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F99A0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x4F99A0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F9940, 0x4F99A0);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(edi.wrapping_add(0x14), (ebp));
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x14));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F99B1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F99B1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F9940, 0x4F99B1);
                edx = self.m.r32(esi);
                eax = self.m.r32(edx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F99BB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4F99BB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F9940, 0x4F99BB);
                eax = self.m.r32(edi.wrapping_add(0x14));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x4F99BF;
                continue;
            }
            0x4F99BF => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F99C9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f99d0(&mut r) { self.gen_bt.push(0x4F99C9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F9940, 0x4F99C9);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x4f99d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f99d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F99D0, 0);
        let mut pc = 0x4F99D0u32;
        loop {
            match pc {
            0x4F99D0 => {
                fl_a = esp; fl_b = 0x108;
                esp = esp.wrapping_sub(0x108);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x118));
                eax = self.m.r32(esi.wrapping_add(4));
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                let addo = 6;
                esi = esi.wrapping_add(6);
                fl_a = esi; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                eax = (self.m.r16(esi) as u32);
                self.m.w8(esp.wrapping_add(0xC), (0) as u8);
                self.m.w8(esp.wrapping_add(0xD), (0) as u8);
                self.m.w8(esp.wrapping_add(0xE), (0) as u8);
                self.m.w8(esp.wrapping_add(0xF), (0) as u8);
                edx = self.m.r32(esp.wrapping_add(0xC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 2;
                esi = esi.wrapping_add(2);
                fl_a = esi; fl_b = addo;
                ebx = (eax & 0xFFFF);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F9A14);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5412b0(&mut r) { self.gen_bt.push(0x4F9A14); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F99D0, 0x4F9A14);
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebx & ebx; fl_b = 0;
                self.m.w8(esp.wrapping_add(0x14), ((eax & 0xFF)) as u8);
                if (fl_a as i32) <= 0 { pc = 0x4F9A36; continue; }
                pc = 0x4F9A1E;
                continue;
            }
            0x4F9A1E => {
                pc = 0x4F9A20;
                continue;
            }
            0x4F9A20 => {
                eax = self.m.r32(esi);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F9A28);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5412b0(&mut r) { self.gen_bt.push(0x4F9A28); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F99D0, 0x4F9A28);
                self.m.w8(esp.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(0x15), ((eax & 0xFF)) as u8);
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                let addo = 3;
                esi = esi.wrapping_add(3);
                fl_a = esi; fl_b = addo;
                fl_a = ebp; fl_b = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F9A20; continue; }
                pc = 0x4F9A36;
                continue;
            }
            0x4F9A36 => {
                self.m.w32(edi.wrapping_add(0xC), (esi));
                eax = (self.m.r16(esi.wrapping_add(0x100)) as u32);
                let addo = 0x100;
                esi = esi.wrapping_add(0x100);
                fl_a = esi; fl_b = addo;
                ecx = (((eax & 0xFFFF) as u16 as i16 as i32) as u32);
                self.m.w16(edi, ((eax & 0xFFFF)) as u16);
                eax = 0x66666667;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (1 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (1 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                ecx = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(1);
                edx = self.m.r32(esp.wrapping_add(0x118));
                let addo = 2;
                esi = esi.wrapping_add(2);
                fl_a = esi; fl_b = addo;
                self.m.w16(edi.wrapping_add(2), ((ecx & 0xFFFF)) as u16);
                eax = (self.m.r16(esi) as u32);
                let addo = 2;
                esi = esi.wrapping_add(2);
                fl_a = esi; fl_b = addo;
                ecx = esi;
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                fl_a = (((ecx & 0xFF) & 3) & 0xFF); fl_b = 0;
                self.m.w16(edi.wrapping_add(4), ((eax & 0xFFFF)) as u16);
                self.m.w16(edi.wrapping_add(6), ((eax & 0xFFFF)) as u16);
                if fl_a == 0 { pc = 0x4F9A8E; continue; }
                pc = 0x4F9A83;
                continue;
            }
            0x4F9A83 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = (((ecx & 0xFF) & 3) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x4F9A83; continue; }
                pc = 0x4F9A8E;
                continue;
            }
            0x4F9A8E => {
                eax = (((eax & 0xFFFF) as u16 as i16 as i32) as u32);
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                ecx = esi.wrapping_add(eax.wrapping_mul(4));
                eax = self.m.r32(esp.wrapping_add(0x10));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x1C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(8), (esi));
                self.m.w32(edi.wrapping_add(0x10), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F9ABE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b2beb(&mut r) { self.gen_bt.push(0x4F9ABE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F99D0, 0x4F9ABE);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x108;
                esp = esp.wrapping_add(0x108);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4f9ad0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f9ad0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F9AD0, 0);
        let mut pc = 0x4F9AD0u32;
        loop {
            match pc {
            0x4F9AD0 => {
                fl_a = esp; fl_b = 0x138;
                esp = esp.wrapping_sub(0x138);
                { let v = 0x64EE58; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F9AE1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3271(&mut r) { self.gen_bt.push(0x4F9AE1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F9AD0, 0x4F9AE1);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                if fl_a == 0 { pc = 0x4F9F0E; continue; }
                pc = 0x4F9AF0;
                continue;
            }
            0x4F9AF0 => {
                eax = (self.m.r16(esi) as u32);
                fl_a = (((eax & 0xFFFF)) & 0xFFFF); fl_b = ((0x10) & 0xFFFF);
                edx = (((eax & 0xFFFF) as u16 as i16 as i32) as u32);
                if (fl_a as u16 as i16) < (fl_b as u16 as i16) { pc = 0x4F9B05; continue; }
                pc = 0x4F9AFC;
                continue;
            }
            0x4F9AFC => {
                ecx = edx.wrapping_add(1);
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                pc = 0x4F9B09;
                continue;
            }
            0x4F9B05 => {
                self.m.w32(esp.wrapping_add(0x18), (edx));
                pc = 0x4F9B09;
                continue;
            }
            0x4F9B09 => {
                eax = self.m.r32(esp.wrapping_add(0x140));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax.wrapping_add(1);
                pc = 0x4F9B16;
                continue;
            }
            0x4F9B16 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x4F9B16; continue; }
                pc = 0x4F9B1F;
                continue;
            }
            0x4F9B1F => {
                ecx = (ecx & !0xFFFF) | (((self.m.r16(esi.wrapping_add(4)) as u32)) & 0xFFFF);
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                eax = (eax & 0xFFFF);
                ebx = (((eax & 0xFFFF) as u16 as i16 as i32) as u32);
                self.m.w32(esp.wrapping_add(0x30), (ebx));
                ebx = ebx.wrapping_mul(edx);
                ebx = ebx.wrapping_mul(self.m.r32(esp.wrapping_add(0x24)));
                let addo = (((eax & 0xFFFF)) & 0xFFFF);
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF).wrapping_add((eax & 0xFFFF))) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = addo;
                ecx = (ecx & 0xFFFF);
                ebp = (((ecx & 0xFFFF) as u16 as i16 as i32) as u32);
                ebp = ebp.wrapping_add(ebp.wrapping_mul(2));
                let addo = ebp;
                ebp = ebp.wrapping_add(ebp);
                fl_a = ebp; fl_b = addo;
                let addo = ebp;
                ebp = ebp.wrapping_add(ebp);
                fl_a = ebp; fl_b = addo;
                let addo = ebp;
                ebx = ebx.wrapping_add(ebp);
                fl_a = ebx; fl_b = addo;
                edx = ebx.wrapping_add(3);
                edx = edx & 0xFFFFFFFC;
                fl_a = edx; fl_b = 0;
                let addo = 0x20;
                edx = edx.wrapping_add(0x20);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x14), (eax));
                self.m.w32(esp.wrapping_add(0x40), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F9B61);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x4F9B61); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F9AD0, 0x4F9B61);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x48), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F9B70);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x4F9B70); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F9AD0, 0x4F9B70);
                let addo = edi;
                ebp = ebp.wrapping_add(edi);
                fl_a = ebp; fl_b = addo;
                edx = 0;
                fl_a = 0; fl_b = 0;
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = (((self.m.r16(esi.wrapping_add(4)) as u32)) & 0xFFFF); fl_b = (((edx & 0xFFFF)) & 0xFFFF);
                self.m.w32(esi.wrapping_add(0x18), (edi));
                self.m.w32(esp.wrapping_add(0x1C), (ebp));
                if (fl_a as u16 as i16) <= (fl_b as u16 as i16) { pc = 0x4F9BAF; continue; }
                pc = 0x4F9B84;
                continue;
            }
            0x4F9B84 => {
                eax = self.m.r32(esi.wrapping_add(8));
                ecx = (((edx & 0xFFFF) as u16 as i16 as i32) as u32);
                ecx = ecx.wrapping_add(ecx.wrapping_mul(2));
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                ebx = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)));
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                self.m.w32(ecx, (ebx));
                ebx = self.m.r32(eax.wrapping_add(4));
                self.m.w32(ecx.wrapping_add(4), (ebx));
                eax = self.m.r32(eax.wrapping_add(8));
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                self.m.w32(ecx.wrapping_add(8), (eax));
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = (((self.m.r16(esi.wrapping_add(4)) as u32)) & 0xFFFF);
                if (fl_a as u16 as i16) < (fl_b as u16 as i16) { pc = 0x4F9B84; continue; }
                pc = 0x4F9BAF;
                continue;
            }
            0x4F9BAF => {
                edi = self.m.r32(esp.wrapping_add(0x10));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((edi & 0xFFFF) & (edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if (fl_a as u16 as i16) <= 0 { pc = 0x4F9BDD; continue; }
                pc = 0x4F9BBA;
                continue;
            }
            0x4F9BBA => {
                ecx = self.m.r32(esp.wrapping_add(0x14C));
                pc = 0x4F9BC1;
                continue;
            }
            0x4F9BC1 => {
                edx = (edx & !0xFF) | (((self.m.r8(esi.wrapping_add(4)) as u32)) & 0xFF);
                ebx = (self.m.r8(ecx) as u32);
                ebp = self.m.r32(esi.wrapping_add(0xC));
                let addo = (((eax & 0xFF)) & 0xFF);
                edx = (edx & !0xFF) | (((edx & 0xFF).wrapping_add((eax & 0xFF))) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = addo;
                let addo = ((1) & 0xFF);
                edx = (edx & !0xFF) | (((edx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = addo;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((eax & 0xFFFF)) & 0xFFFF); fl_b = (((edi & 0xFFFF)) & 0xFFFF);
                self.m.w8(ebx.wrapping_add(ebp.wrapping_mul(1)), ((edx & 0xFF)) as u8);
                if (fl_a as u16 as i16) < (fl_b as u16 as i16) { pc = 0x4F9BC1; continue; }
                pc = 0x4F9BDD;
                continue;
            }
            0x4F9BDD => {
                eax = self.m.r32(esp.wrapping_add(0x150));
                ecx = (eax & 0xFF);
                edx = ((eax >> 8) & 0xFF);
                edi = 0;
                fl_a = 0; fl_b = 0;
                eax = esp.wrapping_add(0x44);
                ebp = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x2C), (ecx));
                self.m.w32(esp.wrapping_add(0x28), (edx));
                self.m.w8(esp.wrapping_add(0xF), (0) as u8);
                self.m.w32(esp.wrapping_add(0x18), (eax));
                self.m.w32(esp.wrapping_add(0x14), (edi));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x34), (0x100));
                pc = 0x4F9C17;
                continue;
            }
            0x4F9C13 => {
                edi = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x4F9C17;
                continue;
            }
            0x4F9C17 => {
                eax = 0x80808081;
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                let addo = ebx;
                edx = edx.wrapping_add(ebx);
                fl_a = edx; fl_b = addo;
                fl_c = (((edx as i32) >> (7 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (7 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ecx = edx;
                fl_c = (ecx >> (31 - 1)) & 1;
                ecx = (ecx >> (0x1F & 31));
                fl_a = ecx; fl_b = 0;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                eax = 0x80808081;
                { let p = (eax as i32 as i64) * (ebp as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                let addo = ebp;
                edx = edx.wrapping_add(ebp);
                fl_a = edx; fl_b = addo;
                fl_c = (((edx as i32) >> (7 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (7 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                self.m.w8(esp.wrapping_add(0xD), ((eax & 0xFF)) as u8);
                eax = 0x80808081;
                { let p = (eax as i32 as i64) * (edi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                let addo = edi;
                edx = edx.wrapping_add(edi);
                fl_a = edx; fl_b = addo;
                edi = self.m.r32(esp.wrapping_add(0x148));
                self.m.w8(esp.wrapping_add(0xC), ((ecx & 0xFF)) as u8);
                fl_c = (((edx as i32) >> (7 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (7 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ecx = edx;
                fl_c = (ecx >> (31 - 1)) & 1;
                ecx = (ecx >> (0x1F & 31));
                fl_a = ecx; fl_b = 0;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = esp.wrapping_add(0x40);
                self.m.w8(esp.wrapping_add(0xE), ((ecx & 0xFF)) as u8);
                eax = self.m.r32(esp.wrapping_add(0xC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F9C72);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541340(&mut r) { self.gen_bt.push(0x4F9C72); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F9AD0, 0x4F9C72);
                ecx = self.m.r32(esp.wrapping_add(0x18));
                let addo = self.m.r32(esp.wrapping_add(0x2C));
                ebx = ebx.wrapping_add(self.m.r32(esp.wrapping_add(0x2C)));
                fl_a = ebx; fl_b = addo;
                let addo = self.m.r32(esp.wrapping_add(0x28));
                ebp = ebp.wrapping_add(self.m.r32(esp.wrapping_add(0x28)));
                fl_a = ebp; fl_b = addo;
                self.m.w8(ecx, ((eax & 0xFF)) as u8);
                eax = (self.m.r8(esp.wrapping_add(0x152)) as u32);
                let addo = eax;
                { let v = (self.m.r32(esp.wrapping_add(0x14)).wrapping_add(eax)); self.m.w32(esp.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = addo;
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x34)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x34)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x34), v); }
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                if fl_a != fl_b { pc = 0x4F9C13; continue; }
                pc = 0x4F9C9E;
                continue;
            }
            0x4F9C9E => {
                edx = (((self.m.r16(esi) as u32) as u16 as i16 as i32) as u32);
                ebp = self.m.r32(esp.wrapping_add(0x24));
                ecx = self.m.r32(esp.wrapping_add(0x20));
                edx = edx.wrapping_mul(ebp);
                edi = self.m.r32(esp.wrapping_add(0x30));
                ebx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F9CBD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d4531(&mut r) { self.gen_bt.push(0x4F9CBD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F9AD0, 0x4F9CBD);
                eax = self.m.r32(esp.wrapping_add(0x30));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F9CC7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d399b(&mut r) { self.gen_bt.push(0x4F9CC7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F9AD0, 0x4F9CC7);
                eax = self.m.r32(esp.wrapping_add(0x24));
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                fl_a = (((eax & 0xFFFF) & (eax & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if (fl_a as u16 as i16) <= 0 { pc = 0x4F9EC9; continue; }
                pc = 0x4F9CD7;
                continue;
            }
            0x4F9CD7 => {
                ecx = (eax & 0xFFFF);
                self.m.w32(esp.wrapping_add(0x14), (0));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x20), (ecx));
                pc = 0x4F9CE8;
                continue;
            }
            0x4F9CE8 => {
                eax = (self.m.r16(esi) as u32);
                ebp = (((eax & 0xFFFF) as u16 as i16 as i32) as u32);
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebp & ebp; fl_b = 0;
                self.m.w32(esp.wrapping_add(0xC), (edx));
                self.m.w32(esp.wrapping_add(0x2C), (ebp));
                if (fl_a as i32) <= 0 { pc = 0x4F9D3A; continue; }
                pc = 0x4F9CFC;
                continue;
            }
            0x4F9CFC => {
                pc = 0x4F9D00;
                continue;
            }
            0x4F9D00 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                eax = 0;
                fl_a = 0; fl_b = 0;
                edx = (edx & 0xFFFF);
                pc = 0x4F9D07;
                continue;
            }
            0x4F9D07 => {
                edi = self.m.r32(esp.wrapping_add(0x1C));
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                eax = eax.wrapping_mul(ebp);
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_a = (((self.m.r8(eax.wrapping_add(edi.wrapping_mul(1))) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x4F9D3A; continue; }
                pc = 0x4F9D18;
                continue;
            }
            0x4F9D18 => {
                edi = (((self.m.r16(esi) as u32) as u16 as i16 as i32) as u32);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                eax = (ecx & 0xFFFF);
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F9D07; continue; }
                pc = 0x4F9D25;
                continue;
            }
            0x4F9D25 => {
                edx = self.m.r32(esp.wrapping_add(0xC));
                eax = (((self.m.r16(esi) as u32) as u16 as i16 as i32) as u32);
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                ecx = (edx & 0xFFFF);
                fl_a = ecx; fl_b = eax;
                self.m.w32(esp.wrapping_add(0xC), (edx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F9D00; continue; }
                pc = 0x4F9D3A;
                continue;
            }
            0x4F9D3A => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebp & ebp; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (eax));
                if (fl_a as i32) <= 0 { pc = 0x4F9D7E; continue; }
                pc = 0x4F9D44;
                continue;
            }
            0x4F9D44 => {
                eax = (eax & 0xFFFF);
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                edx = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_mul(ebp);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4F9D50;
                continue;
            }
            0x4F9D50 => {
                edi = self.m.r32(esp.wrapping_add(0x1C));
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                fl_a = (((self.m.r8(ecx.wrapping_add(edi.wrapping_mul(1))) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x4F9D7E; continue; }
                pc = 0x4F9D5C;
                continue;
            }
            0x4F9D5C => {
                edi = (((self.m.r16(esi) as u32) as u16 as i16 as i32) as u32);
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                ecx = (edx & 0xFFFF);
                fl_a = ecx; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F9D50; continue; }
                pc = 0x4F9D69;
                continue;
            }
            0x4F9D69 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                edx = (((self.m.r16(esi) as u32) as u16 as i16 as i32) as u32);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                ecx = (eax & 0xFFFF);
                fl_a = ecx; fl_b = edx;
                self.m.w32(esp.wrapping_add(0x18), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F9D44; continue; }
                pc = 0x4F9D7E;
                continue;
            }
            0x4F9D7E => {
                eax = (self.m.r16(esi) as u32);
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                edi = (eax & 0xFFFF);
                fl_a = (((edi & 0xFFFF) & (edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                self.m.w32(esp.wrapping_add(0x28), (eax));
                if fl_a == 0 { pc = 0x4F9DD2; continue; }
                pc = 0x4F9D90;
                continue;
            }
            0x4F9D90 => {
                fl_a = ebp & ebp; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (0));
                if (fl_a as i32) <= 0 { pc = 0x4F9DC7; continue; }
                pc = 0x4F9D9C;
                continue;
            }
            0x4F9D9C => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                ecx = (edi & 0xFFFF);
                pc = 0x4F9DA1;
                continue;
            }
            0x4F9DA1 => {
                edx = self.m.r32(esp.wrapping_add(0x1C));
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                eax = eax.wrapping_mul(ebp);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                fl_a = (((self.m.r8(eax.wrapping_add(edx.wrapping_mul(1))) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x4F9DD2; continue; }
                pc = 0x4F9DB2;
                continue;
            }
            0x4F9DB2 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                edx = (((self.m.r16(esi) as u32) as u16 as i16 as i32) as u32);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                eax = (eax & 0xFFFF);
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F9DA1; continue; }
                pc = 0x4F9DC7;
                continue;
            }
            0x4F9DC7 => {
                let addo = 0xFFFF;
                edi = edi.wrapping_add(0xFFFF);
                fl_a = edi; fl_b = addo;
                fl_a = (((edi & 0xFFFF) & (edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x4F9D90; continue; }
                pc = 0x4F9DD2;
                continue;
            }
            0x4F9DD2 => {
                ecx = (self.m.r16(esp.wrapping_add(0x28)) as u32);
                fl_a = (((ecx & 0xFFFF) & (ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a == 0 { pc = 0x4F9E26; continue; }
                pc = 0x4F9DDC;
                continue;
            }
            0x4F9DDC => {
                pc = 0x4F9DE0;
                continue;
            }
            0x4F9DE0 => {
                fl_a = ebp & ebp; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (0));
                if (fl_a as i32) <= 0 { pc = 0x4F9E1B; continue; }
                pc = 0x4F9DEC;
                continue;
            }
            0x4F9DEC => {
                eax = (ecx & 0xFFFF);
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                eax = eax.wrapping_mul(ebp);
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4F9DF6;
                continue;
            }
            0x4F9DF6 => {
                ebp = self.m.r32(esp.wrapping_add(0x1C));
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                fl_a = (((self.m.r8(edx.wrapping_add(ebp.wrapping_mul(1))) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x4F9E26; continue; }
                pc = 0x4F9E02;
                continue;
            }
            0x4F9E02 => {
                edx = self.m.r32(esp.wrapping_add(0x10));
                ebp = (((self.m.r16(esi) as u32) as u16 as i16 as i32) as u32);
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x10), (edx));
                edx = (edx & 0xFFFF);
                fl_a = edx; fl_b = ebp;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F9DF6; continue; }
                pc = 0x4F9E17;
                continue;
            }
            0x4F9E17 => {
                ebp = self.m.r32(esp.wrapping_add(0x2C));
                pc = 0x4F9E1B;
                continue;
            }
            0x4F9E1B => {
                let addo = 0xFFFF;
                ecx = ecx.wrapping_add(0xFFFF);
                fl_a = ecx; fl_b = addo;
                fl_a = (((ecx & 0xFFFF) & (ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x4F9DE0; continue; }
                pc = 0x4F9E26;
                continue;
            }
            0x4F9E26 => {
                eax = (((self.m.r16(esi.wrapping_add(4)) as u32) as u16 as i16 as i32) as u32);
                let addo = self.m.r32(esp.wrapping_add(0x14));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x14)));
                fl_a = eax; fl_b = addo;
                edx = self.m.r32(esp.wrapping_add(0x38));
                ebp = (ebp & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0xC));
                edi = edi.wrapping_sub(self.m.r32(esp.wrapping_add(0xC)));
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                self.m.w16(edx.wrapping_add(eax.wrapping_mul(4)), ((ebp & 0xFFFF)) as u16);
                eax = (((self.m.r16(esi.wrapping_add(4)) as u32) as u16 as i16 as i32) as u32);
                let addo = self.m.r32(esp.wrapping_add(0x14));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x14)));
                fl_a = eax; fl_b = addo;
                ebp = (ebp & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0x18)) as u32)) & 0xFFFF);
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                self.m.w16(edx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(2), ((ebp & 0xFFFF)) as u16);
                eax = (((self.m.r16(esi.wrapping_add(4)) as u32) as u16 as i16 as i32) as u32);
                ebp = self.m.r32(esp.wrapping_add(0x14));
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                self.m.w16(edx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(4), ((edi & 0xFFFF)) as u16);
                eax = (((self.m.r16(esi.wrapping_add(4)) as u32) as u16 as i16 as i32) as u32);
                edi = self.m.r32(esp.wrapping_add(0x18));
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                self.m.w16(edx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(6), ((ecx & 0xFFFF)) as u16);
                eax = (((self.m.r16(esi) as u32) as u16 as i16 as i32) as u32);
                ecx = (edi & 0xFFFF);
                edi = (self.m.r16(esp.wrapping_add(0xC)) as u32);
                let addo = ebx;
                ecx = ecx.wrapping_add(ebx);
                fl_a = ecx; fl_b = addo;
                ecx = ecx.wrapping_mul(eax);
                eax = (((self.m.r16(esi.wrapping_add(4)) as u32) as u16 as i16 as i32) as u32);
                fl_a = ecx; fl_b = self.m.r32(esi.wrapping_add(0x10));
                ecx = ecx.wrapping_sub(self.m.r32(esi.wrapping_add(0x10)));
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
                let addo = self.m.r32(esp.wrapping_add(0x1C));
                ecx = ecx.wrapping_add(self.m.r32(esp.wrapping_add(0x1C)));
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (ebp));
                ebp = self.m.r32(esp.wrapping_add(0x24));
                ecx = eax.wrapping_add(eax.wrapping_mul(2));
                let addo = ebp;
                ebx = ebx.wrapping_add(ebp);
                fl_a = ebx; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x20)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x20)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x20), v); }
                self.m.w32(edx.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(8), (edi));
                if fl_a != fl_b { pc = 0x4F9CE8; continue; }
                pc = 0x4F9EC1;
                continue;
            }
            0x4F9EC1 => {
                edi = self.m.r32(esp.wrapping_add(0x30));
                ebx = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x4F9EC9;
                continue;
            }
            0x4F9EC9 => {
                edx = (((self.m.r16(esi) as u32) as u16 as i16 as i32) as u32);
                edx = edx.wrapping_mul(edi);
                edx = edx.wrapping_mul(ebp);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x4F9EFB; continue; }
                pc = 0x4F9ED8;
                continue;
            }
            0x4F9ED8 => {
                pc = 0x4F9EE0;
                continue;
            }
            0x4F9EE0 => {
                ecx = (self.m.r8(eax.wrapping_add(ebx.wrapping_mul(1))) as u32);
                edx = (edx & !0xFF) | (((self.m.r8(esp.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x44)) as u32)) & 0xFF);
                self.m.w8(eax.wrapping_add(ebx.wrapping_mul(1)), ((edx & 0xFF)) as u8);
                ecx = (((self.m.r16(esi) as u32) as u16 as i16 as i32) as u32);
                ecx = ecx.wrapping_mul(edi);
                ecx = ecx.wrapping_mul(ebp);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4F9EE0; continue; }
                pc = 0x4F9EFB;
                continue;
            }
            0x4F9EFB => {
                edx = self.m.r32(esp.wrapping_add(0x38));
                eax = (eax & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0x3C)) as u32)) & 0xFFFF);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(8), (edx));
                self.m.w16(esi.wrapping_add(4), ((eax & 0xFFFF)) as u16);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x4F9F0E;
                continue;
            }
            0x4F9F0E => {
                let addo = 0x138;
                esp = esp.wrapping_add(0x138);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4f9f20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4f9f20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4F9F20, 0);
        let mut pc = 0x4F9F20u32;
        loop {
            match pc {
            0x4F9F20 => {
                edx = self.m.r32(esi.wrapping_add(0xC));
                eax = (eax & !0xFF) | (((self.m.r8(edx.wrapping_add(0x2D)) as u32)) & 0xFF);
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x4F9F35; continue; }
                pc = 0x4F9F2D;
                continue;
            }
            0x4F9F2D => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F9F35 => {
                ecx = self.m.r32(esi.wrapping_add(8));
                eax = (eax & 0xFF);
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                eax = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_sub(4));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esi.wrapping_add(0x10));
                eax = (self.m.r8(eax.wrapping_add(edi.wrapping_mul(1)).wrapping_add(5)) as u32);
                self.m.w8(esp.wrapping_add(7), ((eax & 0xFF)) as u8);
                eax = (eax & !0xFF) | (((self.m.r8(edx.wrapping_add(0x38)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x4F9F70; continue; }
                pc = 0x4F9F56;
                continue;
            }
            0x4F9F56 => {
                eax = (eax & 0xFF);
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                eax = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_sub(4));
                eax = (self.m.r8(eax.wrapping_add(edi.wrapping_mul(1)).wrapping_add(5)) as u32);
                self.m.w8(esp.wrapping_add(6), ((eax & 0xFF)) as u8);
                eax = (eax & !0xFF) | (((self.m.r8(edx.wrapping_add(0x3A)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x4F9F79; continue; }
                pc = 0x4F9F70;
                continue;
            }
            0x4F9F70 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4F9F79 => {
                edx = (edx & !0xFFFF) | (((self.m.r16(esi.wrapping_add(4)) as u32)) & 0xFFFF);
                let addo = ((0xFF) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF).wrapping_add(0xFF)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = addo;
                edi = (eax & 0xFF);
                edi = edi.wrapping_add(edi.wrapping_mul(2));
                let addo = edi;
                edi = edi.wrapping_add(edi);
                fl_a = edi; fl_b = addo;
                let addo = edi;
                edi = edi.wrapping_add(edi);
                fl_a = edi; fl_b = addo;
                eax = (self.m.r16(edi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(6)) as u32);
                ecx = (((self.m.r16(esi) as u32) as u16 as i16 as i32) as u32);
                eax = eax.wrapping_mul(ecx);
                let addo = ((2) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF).wrapping_add(2)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = addo;
                edx = (edx & 0xFFFF);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = (((edx & 0xFFFF) as u16 as i16 as i32) as u32);
                self.m.w32(esp.wrapping_add(0x10), (edx));
                edx = ebx.wrapping_add(ebx.wrapping_mul(2));
                eax = eax.wrapping_add(edx.wrapping_mul(2));
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0xC), (eax));
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                let addo = 0x20;
                eax = eax.wrapping_add(0x20);
                fl_a = eax; fl_b = addo;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F9FBF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x4F9FBF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F9F20, 0x4F9FBF);
                ebp = eax;
                eax = self.m.r32(esp.wrapping_add(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4F9FCE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x4F9FCE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F9F20, 0x4F9FCE);
                ecx = ebx.wrapping_add(ebx.wrapping_mul(2));
                edx = 0;
                fl_a = 0; fl_b = 0;
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = (((self.m.r16(esi.wrapping_add(4)) as u32)) & 0xFFFF); fl_b = (((edx & 0xFFFF)) & 0xFFFF);
                ecx = ebp.wrapping_add(ecx.wrapping_mul(4));
                self.m.w32(esi.wrapping_add(0x18), (ebp));
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                if (fl_a as u16 as i16) <= (fl_b as u16 as i16) { pc = 0x4FA016; continue; }
                pc = 0x4F9FE7;
                continue;
            }
            0x4F9FE7 => {
                eax = (((edx & 0xFFFF) as u16 as i16 as i32) as u32);
                ecx = eax.wrapping_add(eax.wrapping_mul(2));
                eax = self.m.r32(esi.wrapping_add(8));
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                ebx = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)));
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                let addo = ebp;
                ecx = ecx.wrapping_add(ebp);
                fl_a = ecx; fl_b = addo;
                self.m.w32(ecx, (ebx));
                ebx = self.m.r32(eax.wrapping_add(4));
                self.m.w32(ecx.wrapping_add(4), (ebx));
                eax = self.m.r32(eax.wrapping_add(8));
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                self.m.w32(ecx.wrapping_add(8), (eax));
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = (((self.m.r16(esi.wrapping_add(4)) as u32)) & 0xFFFF);
                if (fl_a as u16 as i16) < (fl_b as u16 as i16) { pc = 0x4F9FE7; continue; }
                pc = 0x4FA012;
                continue;
            }
            0x4FA012 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x4FA016;
                continue;
            }
            0x4FA016 => {
                edx = (self.m.r8(esi.wrapping_add(4)) as u32);
                eax = self.m.r32(esi.wrapping_add(0xC));
                let addo = ((1) & 0xFF);
                edx = (edx & !0xFF) | (((edx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = addo;
                self.m.w8(eax.wrapping_add(0x2E), ((edx & 0xFF)) as u8);
                edx = (self.m.r8(esi.wrapping_add(4)) as u32);
                eax = self.m.r32(esi.wrapping_add(0xC));
                let addo = ((2) & 0xFF);
                edx = (edx & !0xFF) | (((edx & 0xFF).wrapping_add(2)) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = addo;
                self.m.w8(eax.wrapping_add(0x3B), ((edx & 0xFF)) as u8);
                edx = self.m.r32(esi.wrapping_add(8));
                edx = (self.m.r16(edi.wrapping_add(edx.wrapping_mul(1))) as u32);
                eax = (((self.m.r16(esi.wrapping_add(4)) as u32) as u16 as i16 as i32) as u32);
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                self.m.w16(ebp.wrapping_add(eax.wrapping_mul(4)), ((edx & 0xFFFF)) as u16);
                edx = self.m.r32(esi.wrapping_add(8));
                edx = (self.m.r16(edi.wrapping_add(edx.wrapping_mul(1)).wrapping_add(2)) as u32);
                eax = (((self.m.r16(esi.wrapping_add(4)) as u32) as u16 as i16 as i32) as u32);
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                self.m.w16(ebp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(2), ((edx & 0xFFFF)) as u16);
                edx = self.m.r32(esi.wrapping_add(8));
                edx = (self.m.r16(edi.wrapping_add(edx.wrapping_mul(1)).wrapping_add(4)) as u32);
                eax = (((self.m.r16(esi.wrapping_add(4)) as u32) as u16 as i16 as i32) as u32);
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                self.m.w16(ebp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(4), ((edx & 0xFFFF)) as u16);
                edx = self.m.r32(esi.wrapping_add(8));
                edx = (self.m.r16(edi.wrapping_add(edx.wrapping_mul(1)).wrapping_add(6)) as u32);
                eax = (((self.m.r16(esi.wrapping_add(4)) as u32) as u16 as i16 as i32) as u32);
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                self.m.w16(ebp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(6), ((edx & 0xFFFF)) as u16);
                eax = (((self.m.r16(esi.wrapping_add(4)) as u32) as u16 as i16 as i32) as u32);
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                edx = ecx;
                fl_a = edx; fl_b = self.m.r32(esi.wrapping_add(0x10));
                edx = edx.wrapping_sub(self.m.r32(esi.wrapping_add(0x10)));
                self.m.w32(ebp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(8), (edx));
                eax = (((self.m.r16(esi.wrapping_add(4)) as u32) as u16 as i16 as i32) as u32);
                edx = eax.wrapping_add(eax.wrapping_mul(2));
                eax = ebp.wrapping_add(edx.wrapping_mul(4));
                edx = self.m.r32(eax);
                self.m.w32(eax.wrapping_add(0xC), (edx));
                edx = self.m.r32(eax.wrapping_add(4));
                self.m.w32(eax.wrapping_add(0x10), (edx));
                edx = self.m.r32(eax.wrapping_add(8));
                self.m.w32(eax.wrapping_add(0x14), (edx));
                edx = self.m.r32(esi.wrapping_add(8));
                edx = (self.m.r16(edi.wrapping_add(edx.wrapping_mul(1)).wrapping_add(6)) as u32);
                ebx = (((self.m.r16(esi) as u32) as u16 as i16 as i32) as u32);
                eax = (((self.m.r16(esi.wrapping_add(4)) as u32) as u16 as i16 as i32) as u32);
                edx = edx.wrapping_mul(ebx);
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                let addo = edx;
                { let v = (self.m.r32(ebp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x14)).wrapping_add(edx)); self.m.w32(ebp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x14), v); }
                fl_a = self.m.r32(ebp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x14)); fl_b = addo;
                edx = (((self.m.r16(esi) as u32) as u16 as i16 as i32) as u32);
                eax = ebp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x14);
                eax = self.m.r32(esi.wrapping_add(8));
                eax = (self.m.r16(edi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(6)) as u32);
                eax = eax.wrapping_mul(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x20));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FA0E7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x4FA0E7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F9F20, 0x4FA0E7);
                ecx = self.m.r32(esi.wrapping_add(8));
                eax = (self.m.r16(edi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(6)) as u32);
                ebx = eax;
                fl_c = (ebx >> (1 - 1)) & 1;
                ebx = (ebx >> (1 & 31));
                fl_a = ebx; fl_b = 0;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = ebx; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FA138; continue; }
                pc = 0x4FA0FA;
                continue;
            }
            0x4FA0FA => {
                pc = 0x4FA100;
                continue;
            }
            0x4FA100 => {
                edx = self.m.r32(esi.wrapping_add(8));
                eax = (self.m.r16(edi.wrapping_add(edx.wrapping_mul(1)).wrapping_add(4)) as u32);
                ecx = edi.wrapping_add(edx.wrapping_mul(1));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = eax.wrapping_mul(ebx);
                let addo = self.m.r32(ecx.wrapping_add(8));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(8)));
                fl_a = eax; fl_b = addo;
                let addo = self.m.r32(esi.wrapping_add(0x10));
                eax = eax.wrapping_add(self.m.r32(esi.wrapping_add(0x10)));
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (((self.m.r16(esi) as u32) as u16 as i16 as i32) as u32);
                eax = eax.wrapping_mul(ebx);
                let addo = self.m.r32(esp.wrapping_add(0x18));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x18)));
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FA126);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x4FA126); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4F9F20, 0x4FA126);
                ecx = self.m.r32(esi.wrapping_add(8));
                edx = (self.m.r16(edi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(6)) as u32);
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = ebx; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FA100; continue; }
                pc = 0x4FA138;
                continue;
            }
            0x4FA138 => {
                eax = self.m.r32(esi.wrapping_add(8));
                fl_a = (((self.m.r16(edi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(6)) as u32)) & 0xFFFF); fl_b = ((0) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0x1C), (0));
                if fl_a <= fl_b { pc = 0x4FA1C6; continue; }
                pc = 0x4FA14B;
                continue;
            }
            0x4FA14B => {
                pc = 0x4FA150;
                continue;
            }
            0x4FA150 => {
                ecx = self.m.r32(esi.wrapping_add(8));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r16(edi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4)) as u32)) & 0xFFFF); fl_b = (((ebx & 0xFFFF)) & 0xFFFF);
                if fl_a <= fl_b { pc = 0x4FA1AF; continue; }
                pc = 0x4FA15C;
                continue;
            }
            0x4FA15C => {
                pc = 0x4FA160;
                continue;
            }
            0x4FA160 => {
                edx = self.m.r32(esi.wrapping_add(8));
                ecx = (self.m.r16(edx.wrapping_add(edi.wrapping_mul(1)).wrapping_add(6)) as u32);
                let addo = self.m.r32(esp.wrapping_add(0x1C));
                ecx = ecx.wrapping_add(self.m.r32(esp.wrapping_add(0x1C)));
                fl_a = ecx; fl_b = addo;
                eax = (((self.m.r16(esi) as u32) as u16 as i16 as i32) as u32);
                let addo = edi;
                edx = edx.wrapping_add(edi);
                fl_a = edx; fl_b = addo;
                ecx = ecx.wrapping_mul(eax);
                eax = (self.m.r16(edx.wrapping_add(4)) as u32);
                eax = eax.wrapping_mul(self.m.r32(esp.wrapping_add(0x1C)));
                let addo = self.m.r32(edx.wrapping_add(8));
                eax = eax.wrapping_add(self.m.r32(edx.wrapping_add(8)));
                fl_a = eax; fl_b = addo;
                let addo = ebx;
                ecx = ecx.wrapping_add(ebx);
                fl_a = ecx; fl_b = addo;
                let addo = self.m.r32(esi.wrapping_add(0x10));
                eax = eax.wrapping_add(self.m.r32(esi.wrapping_add(0x10)));
                fl_a = eax; fl_b = addo;
                edx = (self.m.r8(eax.wrapping_add(ebx.wrapping_mul(1))) as u32);
                let addo = self.m.r32(esp.wrapping_add(0x10));
                ecx = ecx.wrapping_add(self.m.r32(esp.wrapping_add(0x10)));
                fl_a = ecx; fl_b = addo;
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                self.m.w8(ecx, ((edx & 0xFF)) as u8);
                edx = (self.m.r8(esp.wrapping_add(0xE)) as u32);
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = (((edx & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x4FA1A0; continue; }
                pc = 0x4FA19A;
                continue;
            }
            0x4FA19A => {
                eax = (eax & !0xFF) | (((self.m.r8(esp.wrapping_add(0xF)) as u32)) & 0xFF);
                self.m.w8(ecx, ((eax & 0xFF)) as u8);
                pc = 0x4FA1A0;
                continue;
            }
            0x4FA1A0 => {
                ecx = self.m.r32(esi.wrapping_add(8));
                edx = (self.m.r16(edi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4)) as u32);
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FA160; continue; }
                pc = 0x4FA1AF;
                continue;
            }
            0x4FA1AF => {
                ecx = self.m.r32(esi.wrapping_add(8));
                eax = self.m.r32(esp.wrapping_add(0x1C));
                edx = (self.m.r16(edi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(6)) as u32);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = edx;
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FA150; continue; }
                pc = 0x4FA1C6;
                continue;
            }
            0x4FA1C6 => {
                eax = (eax & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0x14)) as u32)) & 0xFFFF);
                self.m.w32(esi.wrapping_add(8), (ebp));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w16(esi.wrapping_add(4), ((eax & 0xFFFF)) as u16);
                eax = 1;
                edi = self.m.r32(esp);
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

    /// WA 0x4fa1e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fa1e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FA1E0, 0);
        let mut pc = 0x4FA1E0u32;
        loop {
            match pc {
            0x4FA1E0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x18));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x4FA211; continue; }
                pc = 0x4FA1E9;
                continue;
            }
            0x4FA1E9 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                eax = self.m.r32(esp.wrapping_add(8));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x4FA200;
                continue;
            }
            0x4FA200 => {
                edx = (edx & !0xFF) | (((self.m.r8(ecx) as u32)) & 0xFF);
                fl_a = esi; fl_b = 1;
                esi = esi.wrapping_sub(1);
                self.m.w8(eax, ((edx & 0xFF)) as u8);
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x4FA200; continue; }
                pc = 0x4FA20F;
                continue;
            }
            0x4FA20F => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x4FA211;
                continue;
            }
            0x4FA211 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4fa220 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fa220(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FA220, 0);
        let mut pc = 0x4FA220u32;
        loop {
            match pc {
            0x4FA220 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x18));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x4FA259; continue; }
                pc = 0x4FA229;
                continue;
            }
            0x4FA229 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                eax = self.m.r32(esp.wrapping_add(8));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x4FA240;
                continue;
            }
            0x4FA240 => {
                edx = (self.m.r8(ecx) as u32);
                self.m.w8(eax, ((edx & 0xFF)) as u8);
                edx = (self.m.r8(ecx.wrapping_add(1)) as u32);
                fl_a = esi; fl_b = 1;
                esi = esi.wrapping_sub(1);
                self.m.w8(eax.wrapping_add(1), ((edx & 0xFF)) as u8);
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x4FA240; continue; }
                pc = 0x4FA257;
                continue;
            }
            0x4FA257 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x4FA259;
                continue;
            }
            0x4FA259 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4fa260 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fa260(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FA260, 0);
        let mut pc = 0x4FA260u32;
        loop {
            match pc {
            0x4FA260 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x18));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x4FA2A0; continue; }
                pc = 0x4FA269;
                continue;
            }
            0x4FA269 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                eax = self.m.r32(esp.wrapping_add(8));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x4FA280;
                continue;
            }
            0x4FA280 => {
                edx = (self.m.r8(ecx) as u32);
                self.m.w8(eax, ((edx & 0xFF)) as u8);
                edx = (self.m.r8(ecx.wrapping_add(1)) as u32);
                self.m.w8(eax.wrapping_add(1), ((edx & 0xFF)) as u8);
                edx = (self.m.r8(ecx.wrapping_add(2)) as u32);
                fl_a = esi; fl_b = 1;
                esi = esi.wrapping_sub(1);
                self.m.w8(eax.wrapping_add(2), ((edx & 0xFF)) as u8);
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x4FA280; continue; }
                pc = 0x4FA29E;
                continue;
            }
            0x4FA29E => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x4FA2A0;
                continue;
            }
            0x4FA2A0 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4fa2b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fa2b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FA2B0, 0);
        let mut pc = 0x4FA2B0u32;
        loop {
            match pc {
            0x4FA2B0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x18));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x4FA2F7; continue; }
                pc = 0x4FA2B9;
                continue;
            }
            0x4FA2B9 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                eax = self.m.r32(esp.wrapping_add(8));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x4FA2D0;
                continue;
            }
            0x4FA2D0 => {
                edx = (self.m.r8(ecx) as u32);
                self.m.w8(eax, ((edx & 0xFF)) as u8);
                edx = (self.m.r8(ecx.wrapping_add(1)) as u32);
                self.m.w8(eax.wrapping_add(1), ((edx & 0xFF)) as u8);
                edx = (self.m.r8(ecx.wrapping_add(2)) as u32);
                self.m.w8(eax.wrapping_add(2), ((edx & 0xFF)) as u8);
                edx = (self.m.r8(ecx.wrapping_add(3)) as u32);
                fl_a = esi; fl_b = 1;
                esi = esi.wrapping_sub(1);
                self.m.w8(eax.wrapping_add(3), ((edx & 0xFF)) as u8);
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x4FA2D0; continue; }
                pc = 0x4FA2F5;
                continue;
            }
            0x4FA2F5 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x4FA2F7;
                continue;
            }
            0x4FA2F7 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4fa300 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fa300(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FA300, 0);
        let mut pc = 0x4FA300u32;
        loop {
            match pc {
            0x4FA300 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x18));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x4FA34E; continue; }
                pc = 0x4FA309;
                continue;
            }
            0x4FA309 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                eax = self.m.r32(esp.wrapping_add(8));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x4FA320;
                continue;
            }
            0x4FA320 => {
                edx = (self.m.r8(ecx) as u32);
                self.m.w8(eax, ((edx & 0xFF)) as u8);
                edx = (self.m.r8(ecx.wrapping_add(1)) as u32);
                self.m.w8(eax.wrapping_add(1), ((edx & 0xFF)) as u8);
                edx = (self.m.r8(ecx.wrapping_add(2)) as u32);
                self.m.w8(eax.wrapping_add(2), ((edx & 0xFF)) as u8);
                edx = (self.m.r8(ecx.wrapping_add(3)) as u32);
                self.m.w8(eax.wrapping_add(3), ((edx & 0xFF)) as u8);
                edx = (self.m.r8(ecx.wrapping_add(4)) as u32);
                fl_a = esi; fl_b = 1;
                esi = esi.wrapping_sub(1);
                self.m.w8(eax.wrapping_add(4), ((edx & 0xFF)) as u8);
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x4FA320; continue; }
                pc = 0x4FA34C;
                continue;
            }
            0x4FA34C => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x4FA34E;
                continue;
            }
            0x4FA34E => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4fa360 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fa360(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FA360, 0);
        let mut pc = 0x4FA360u32;
        loop {
            match pc {
            0x4FA360 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x18));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x4FA3B5; continue; }
                pc = 0x4FA369;
                continue;
            }
            0x4FA369 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                eax = self.m.r32(esp.wrapping_add(8));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x4FA380;
                continue;
            }
            0x4FA380 => {
                edx = (self.m.r8(ecx) as u32);
                self.m.w8(eax, ((edx & 0xFF)) as u8);
                edx = (self.m.r8(ecx.wrapping_add(1)) as u32);
                self.m.w8(eax.wrapping_add(1), ((edx & 0xFF)) as u8);
                edx = (self.m.r8(ecx.wrapping_add(2)) as u32);
                self.m.w8(eax.wrapping_add(2), ((edx & 0xFF)) as u8);
                edx = (self.m.r8(ecx.wrapping_add(3)) as u32);
                self.m.w8(eax.wrapping_add(3), ((edx & 0xFF)) as u8);
                edx = (self.m.r8(ecx.wrapping_add(4)) as u32);
                self.m.w8(eax.wrapping_add(4), ((edx & 0xFF)) as u8);
                edx = (self.m.r8(ecx.wrapping_add(5)) as u32);
                fl_a = esi; fl_b = 1;
                esi = esi.wrapping_sub(1);
                self.m.w8(eax.wrapping_add(5), ((edx & 0xFF)) as u8);
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x4FA380; continue; }
                pc = 0x4FA3B3;
                continue;
            }
            0x4FA3B3 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x4FA3B5;
                continue;
            }
            0x4FA3B5 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4fa3c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fa3c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FA3C0, 0);
        let mut pc = 0x4FA3C0u32;
        loop {
            match pc {
            0x4FA3C0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x18));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x4FA41C; continue; }
                pc = 0x4FA3C9;
                continue;
            }
            0x4FA3C9 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                eax = self.m.r32(esp.wrapping_add(8));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x4FA3E0;
                continue;
            }
            0x4FA3E0 => {
                edx = (self.m.r8(ecx) as u32);
                self.m.w8(eax, ((edx & 0xFF)) as u8);
                edx = (self.m.r8(ecx.wrapping_add(1)) as u32);
                self.m.w8(eax.wrapping_add(1), ((edx & 0xFF)) as u8);
                edx = (self.m.r8(ecx.wrapping_add(2)) as u32);
                self.m.w8(eax.wrapping_add(2), ((edx & 0xFF)) as u8);
                edx = (self.m.r8(ecx.wrapping_add(3)) as u32);
                self.m.w8(eax.wrapping_add(3), ((edx & 0xFF)) as u8);
                edx = (self.m.r8(ecx.wrapping_add(4)) as u32);
                self.m.w8(eax.wrapping_add(4), ((edx & 0xFF)) as u8);
                edx = (self.m.r8(ecx.wrapping_add(5)) as u32);
                self.m.w8(eax.wrapping_add(5), ((edx & 0xFF)) as u8);
                edx = (self.m.r8(ecx.wrapping_add(6)) as u32);
                fl_a = esi; fl_b = 1;
                esi = esi.wrapping_sub(1);
                self.m.w8(eax.wrapping_add(6), ((edx & 0xFF)) as u8);
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x4FA3E0; continue; }
                pc = 0x4FA41A;
                continue;
            }
            0x4FA41A => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x4FA41C;
                continue;
            }
            0x4FA41C => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4fa420 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fa420(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FA420, 0);
        let mut pc = 0x4FA420u32;
        loop {
            match pc {
            0x4FA420 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x18));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x4FA483; continue; }
                pc = 0x4FA429;
                continue;
            }
            0x4FA429 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                eax = self.m.r32(esp.wrapping_add(8));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x4FA440;
                continue;
            }
            0x4FA440 => {
                edx = (self.m.r8(ecx) as u32);
                self.m.w8(eax, ((edx & 0xFF)) as u8);
                edx = (self.m.r8(ecx.wrapping_add(1)) as u32);
                self.m.w8(eax.wrapping_add(1), ((edx & 0xFF)) as u8);
                edx = (self.m.r8(ecx.wrapping_add(2)) as u32);
                self.m.w8(eax.wrapping_add(2), ((edx & 0xFF)) as u8);
                edx = (self.m.r8(ecx.wrapping_add(3)) as u32);
                self.m.w8(eax.wrapping_add(3), ((edx & 0xFF)) as u8);
                edx = (self.m.r8(ecx.wrapping_add(4)) as u32);
                self.m.w8(eax.wrapping_add(4), ((edx & 0xFF)) as u8);
                edx = (self.m.r8(ecx.wrapping_add(5)) as u32);
                self.m.w8(eax.wrapping_add(5), ((edx & 0xFF)) as u8);
                edx = (self.m.r8(ecx.wrapping_add(6)) as u32);
                self.m.w8(eax.wrapping_add(6), ((edx & 0xFF)) as u8);
                edx = (self.m.r8(ecx.wrapping_add(7)) as u32);
                fl_a = esi; fl_b = 1;
                esi = esi.wrapping_sub(1);
                self.m.w8(eax.wrapping_add(7), ((edx & 0xFF)) as u8);
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x4FA440; continue; }
                pc = 0x4FA481;
                continue;
            }
            0x4FA481 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x4FA483;
                continue;
            }
            0x4FA483 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4fa490 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fa490(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FA490, 0);
        let mut pc = 0x4FA490u32;
        loop {
            match pc {
            0x4FA490 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x4FA4D1; continue; }
                pc = 0x4FA4A1;
                continue;
            }
            0x4FA4A1 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x4FA4A2;
                continue;
            }
            0x4FA4A2 => {
                fl_a = edi; fl_b = 8;
                esi = 8;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x4FA4AE; continue; }
                pc = 0x4FA4AC;
                continue;
            }
            0x4FA4AC => {
                esi = edi;
                pc = 0x4FA4AE;
                continue;
            }
            0x4FA4AE => {
                eax = self.m.r32(esp.wrapping_add(0x24));
                ecx = self.m.r32(esp.wrapping_add(0x20));
                edx = self.m.r32(esp.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_mul(4).wrapping_add(0x6A9594));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FA4C8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FA4C8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FA490, 0x4FA4C8);
                let addo = esi;
                ebx = ebx.wrapping_add(esi);
                fl_a = ebx; fl_b = addo;
                let addo = esi;
                ebp = ebp.wrapping_add(esi);
                fl_a = ebp; fl_b = addo;
                fl_a = edi; fl_b = esi;
                edi = edi.wrapping_sub(esi);
                if fl_a != fl_b { pc = 0x4FA4A2; continue; }
                pc = 0x4FA4D0;
                continue;
            }
            0x4FA4D0 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x4FA4D1;
                continue;
            }
            0x4FA4D1 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4fa4e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fa4e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FA4E0, 0);
        let mut pc = 0x4FA4E0u32;
        loop {
            match pc {
            0x4FA4E0 => {
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                ecx = (((self.m.r16(esi) as u32) as u16 as i16 as i32) as u32);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(edx, (ecx));
                ecx = self.m.r32(eax.wrapping_add(0x14));
                edx = self.m.r32(eax.wrapping_add(8));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x18));
                fl_a = ebp & ebp; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                ecx = self.m.r32(eax.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x24));
                self.m.w32(esp.wrapping_add(0xC), (edx));
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                if (fl_a as i32) < 0 { pc = 0x4FA70E; continue; }
                pc = 0x4FA514;
                continue;
            }
            0x4FA514 => {
                ecx = self.m.r32(esp.wrapping_add(0x20));
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x4FA70E; continue; }
                pc = 0x4FA520;
                continue;
            }
            0x4FA520 => {
                edx = (((self.m.r16(esi) as u32) as u16 as i16 as i32) as u32);
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = self.m.r32(eax.wrapping_add(0x18));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x4FA70E; continue; }
                pc = 0x4FA52E;
                continue;
            }
            0x4FA52E => {
                eax = self.m.r32(esp.wrapping_add(0x2C));
                fl_c = (eax >> (1 - 1)) & 1;
                eax = (eax >> (1 & 31));
                fl_a = eax; fl_b = 0;
                fl_a = (((eax & 0xFF) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x4FA625; continue; }
                pc = 0x4FA53C;
                continue;
            }
            0x4FA53C => {
                edx = self.m.r32(esp.wrapping_add(0x10));
                edx = edx.wrapping_mul(ecx);
                let addo = ebp;
                edx = edx.wrapping_add(ebp);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                { let v = (self.m.r32(esp.wrapping_add(0xC)).wrapping_add(edx)); self.m.w32(esp.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esp.wrapping_add(0xC)); fl_b = addo;
                eax = edi;
                self.m.w32(ebx, (0));
                edx = eax.wrapping_add(1);
                pc = 0x4FA554;
                continue;
            }
            0x4FA554 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x4FA554; continue; }
                pc = 0x4FA55D;
                continue;
            }
            0x4FA55D => {
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                ecx = eax.wrapping_sub(1);
                fl_a = ecx & ecx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x28), (ecx));
                if (fl_a as i32) < 0 { pc = 0x4FA703; continue; }
                pc = 0x4FA56E;
                continue;
            }
            0x4FA56E => {
                pc = 0x4FA570;
                continue;
            }
            0x4FA570 => {
                eax = (self.m.r8(ecx.wrapping_add(edi.wrapping_mul(1))) as u32);
                edx = self.m.r32(esi.wrapping_add(0xC));
                eax = (self.m.r8(eax.wrapping_add(edx.wrapping_mul(1))) as u32);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4FA607; continue; }
                pc = 0x4FA583;
                continue;
            }
            0x4FA583 => {
                ecx = self.m.r32(esi.wrapping_add(8));
                edx = self.m.r32(ebx);
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                edi = eax.wrapping_add(eax.wrapping_mul(2));
                let addo = edi;
                edi = edi.wrapping_add(edi);
                fl_a = edi; fl_b = addo;
                let addo = edi;
                edi = edi.wrapping_add(edi);
                fl_a = edi; fl_b = addo;
                ecx = (self.m.r16(ecx.wrapping_add(edi.wrapping_mul(1)).wrapping_add(4)) as u32);
                fl_a = ebp; fl_b = edx;
                ebp = ebp.wrapping_sub(edx);
                fl_a = ebp; fl_b = ecx;
                ebp = ebp.wrapping_sub(ecx);
                if (fl_a.wrapping_sub(fl_b) as i32) < 0 { pc = 0x4FA6FF; continue; }
                pc = 0x4FA5A1;
                continue;
            }
            0x4FA5A1 => {
                ebp = (((self.m.r16(esi.wrapping_add(6)) as u32) as u16 as i16 as i32) as u32);
                fl_a = eax; fl_b = ebp;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FA5AF; continue; }
                pc = 0x4FA5A9;
                continue;
            }
            0x4FA5A9 => {
                self.m.w32(esp.wrapping_add(0x20), (ecx));
                pc = 0x4FA5B6;
                continue;
            }
            0x4FA5AF => {
                eax = (((self.m.r16(esi) as u32) as u16 as i16 as i32) as u32);
                self.m.w32(esp.wrapping_add(0x20), (eax));
                pc = 0x4FA5B6;
                continue;
            }
            0x4FA5B6 => {
                ecx = self.m.r32(esi.wrapping_add(8));
                ebp = (self.m.r16(ecx.wrapping_add(edi.wrapping_mul(1)).wrapping_add(6)) as u32);
                eax = (self.m.r16(ecx.wrapping_add(edi.wrapping_mul(1)).wrapping_add(4)) as u32);
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x24));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(ecx.wrapping_add(8));
                let addo = self.m.r32(esi.wrapping_add(0x10));
                ebp = ebp.wrapping_add(self.m.r32(esi.wrapping_add(0x10)));
                fl_a = ebp; fl_b = addo;
                ecx = (self.m.r16(ecx.wrapping_add(2)) as u32);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x1C));
                ecx = ecx.wrapping_mul(ebp);
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                let addo = self.m.r32(esp.wrapping_add(0x18));
                ecx = ecx.wrapping_add(self.m.r32(esp.wrapping_add(0x18)));
                fl_a = ecx; fl_b = addo;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FA5EC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fa490(&mut r) { self.gen_bt.push(0x4FA5EC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FA4E0, 0x4FA5EC);
                edx = self.m.r32(esi.wrapping_add(8));
                eax = (self.m.r16(edx.wrapping_add(edi.wrapping_mul(1)).wrapping_add(4)) as u32);
                edi = self.m.r32(esp.wrapping_add(0x24));
                ebp = self.m.r32(esp.wrapping_add(0x1C));
                ecx = self.m.r32(esp.wrapping_add(0x28));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                { let v = (self.m.r32(ebx).wrapping_add(eax)); self.m.w32(ebx, v); }
                fl_a = self.m.r32(ebx); fl_b = addo;
                pc = 0x4FA60D;
                continue;
            }
            0x4FA607 => {
                edx = (((self.m.r16(esi.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                let addo = edx;
                { let v = (self.m.r32(ebx).wrapping_add(edx)); self.m.w32(ebx, v); }
                fl_a = self.m.r32(ebx); fl_b = addo;
                pc = 0x4FA60D;
                continue;
            }
            0x4FA60D => {
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                self.m.w32(esp.wrapping_add(0x28), (ecx));
                if (fl_a.wrapping_sub(fl_b) as i32) >= 0 { pc = 0x4FA570; continue; }
                pc = 0x4FA61A;
                continue;
            }
            0x4FA61A => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ecx;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FA625 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                eax = eax.wrapping_mul(ecx);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                { let v = (self.m.r32(esp.wrapping_add(0xC)).wrapping_add(eax)); self.m.w32(esp.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esp.wrapping_add(0xC)); fl_b = addo;
                self.m.w32(ebx, (ecx));
                fl_a = (((self.m.r8(edi) as u32)) & 0xFF); fl_b = (((ecx & 0xFF)) & 0xFF);
                self.m.w32(esp.wrapping_add(0x28), (ecx));
                if fl_a == fl_b { pc = 0x4FA703; continue; }
                pc = 0x4FA642;
                continue;
            }
            0x4FA642 => {
                edx = self.m.r32(ebx);
                eax = edx.wrapping_add(ebp.wrapping_mul(1));
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x14));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FA703; continue; }
                pc = 0x4FA651;
                continue;
            }
            0x4FA651 => {
                eax = (self.m.r8(ecx.wrapping_add(edi.wrapping_mul(1))) as u32);
                edi = self.m.r32(esi.wrapping_add(0xC));
                eax = (self.m.r8(eax.wrapping_add(edi.wrapping_mul(1))) as u32);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4FA6D7; continue; }
                pc = 0x4FA660;
                continue;
            }
            0x4FA660 => {
                ecx = self.m.r32(esi.wrapping_add(8));
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                edi = eax.wrapping_add(eax.wrapping_mul(2));
                let addo = edi;
                edi = edi.wrapping_add(edi);
                fl_a = edi; fl_b = addo;
                let addo = edi;
                edi = edi.wrapping_add(edi);
                fl_a = edi; fl_b = addo;
                ecx = (self.m.r16(ecx.wrapping_add(edi.wrapping_mul(1)).wrapping_add(4)) as u32);
                self.m.w32(esp.wrapping_add(0x20), (ecx));
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                ecx = ecx.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(2);
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x14));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x4FA6FF; continue; }
                pc = 0x4FA682;
                continue;
            }
            0x4FA682 => {
                ecx = (((self.m.r16(esi.wrapping_add(6)) as u32) as u16 as i16 as i32) as u32);
                fl_a = eax; fl_b = ecx;
                ebp = self.m.r32(esp.wrapping_add(0x20));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FA691; continue; }
                pc = 0x4FA68E;
                continue;
            }
            0x4FA68E => {
                ebp = (((self.m.r16(esi) as u32) as u16 as i16 as i32) as u32);
                pc = 0x4FA691;
                continue;
            }
            0x4FA691 => {
                eax = self.m.r32(esi.wrapping_add(8));
                ecx = eax.wrapping_add(edi.wrapping_mul(1));
                eax = (self.m.r16(ecx.wrapping_add(6)) as u32);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (self.m.r16(ecx.wrapping_add(4)) as u32);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(ecx.wrapping_add(8));
                let addo = self.m.r32(esi.wrapping_add(0x10));
                ebp = ebp.wrapping_add(self.m.r32(esi.wrapping_add(0x10)));
                fl_a = ebp; fl_b = addo;
                ecx = (self.m.r16(ecx.wrapping_add(2)) as u32);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x1C));
                ecx = ecx.wrapping_mul(ebp);
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                let addo = self.m.r32(esp.wrapping_add(0x18));
                ecx = ecx.wrapping_add(self.m.r32(esp.wrapping_add(0x18)));
                fl_a = ecx; fl_b = addo;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FA6C0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fa490(&mut r) { self.gen_bt.push(0x4FA6C0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FA4E0, 0x4FA6C0);
                edx = self.m.r32(esi.wrapping_add(8));
                eax = (self.m.r16(edx.wrapping_add(edi.wrapping_mul(1)).wrapping_add(4)) as u32);
                ecx = self.m.r32(esp.wrapping_add(0x28));
                ebp = self.m.r32(esp.wrapping_add(0x1C));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                { let v = (self.m.r32(ebx).wrapping_add(eax)); self.m.w32(ebx, v); }
                fl_a = self.m.r32(ebx); fl_b = addo;
                pc = 0x4FA6DF;
                continue;
            }
            0x4FA6D7 => {
                eax = (((self.m.r16(esi.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebx, (eax));
                pc = 0x4FA6DF;
                continue;
            }
            0x4FA6DF => {
                edi = self.m.r32(esp.wrapping_add(0x24));
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((self.m.r8(ecx.wrapping_add(edi.wrapping_mul(1))) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                self.m.w32(esp.wrapping_add(0x28), (ecx));
                if fl_a != fl_b { pc = 0x4FA642; continue; }
                pc = 0x4FA6F4;
                continue;
            }
            0x4FA6F4 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ecx;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FA6FF => {
                ecx = self.m.r32(esp.wrapping_add(0x28));
                pc = 0x4FA703;
                continue;
            }
            0x4FA703 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ecx;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FA70E => {
                edi = self.m.r32(esp);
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
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4fa720 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fa720(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FA720, 0);
        let mut pc = 0x4FA720u32;
        loop {
            match pc {
            0x4FA720 => {
                eax = (((self.m.r16(edx) as u32) as u16 as i16 as i32) as u32);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(edi, (eax));
                self.m.w32(ecx, (0));
                eax = (eax & !0xFF) | (((self.m.r8(esi) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x4FA76E; continue; }
                pc = 0x4FA73B;
                continue;
            }
            0x4FA73B => {
                pc = 0x4FA740;
                continue;
            }
            0x4FA740 => {
                edi = self.m.r32(edx.wrapping_add(0xC));
                eax = (eax & 0xFF);
                eax = (self.m.r8(eax.wrapping_add(edi.wrapping_mul(1))) as u32);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4FA75E; continue; }
                pc = 0x4FA74E;
                continue;
            }
            0x4FA74E => {
                edi = self.m.r32(edx.wrapping_add(8));
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                eax = (self.m.r16(edi.wrapping_add(eax.wrapping_mul(4)).wrapping_sub(8)) as u32);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                pc = 0x4FA762;
                continue;
            }
            0x4FA75E => {
                eax = (((self.m.r16(edx.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                pc = 0x4FA762;
                continue;
            }
            0x4FA762 => {
                let addo = eax;
                { let v = (self.m.r32(ecx).wrapping_add(eax)); self.m.w32(ecx, v); }
                fl_a = self.m.r32(ecx); fl_b = addo;
                eax = (eax & !0xFF) | (((self.m.r8(esi.wrapping_add(1)) as u32)) & 0xFF);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x4FA740; continue; }
                pc = 0x4FA76E;
                continue;
            }
            0x4FA76E => {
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

    /// WA 0x4fa780 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fa780(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FA780, 0);
        let mut pc = 0x4FA780u32;
        loop {
            match pc {
            0x4FA780 => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x20) & 0xFF);
                ecx = self.m.r32(esp.wrapping_add(4));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = (((self.m.r16(ecx) as u32) as u16 as i16 as i32) as u32);
                self.m.w32(edi, (esi));
                if fl_a == fl_b { pc = 0x4FA7BD; continue; }
                pc = 0x4FA78E;
                continue;
            }
            0x4FA78E => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0xA0) & 0xFF);
                if fl_a == fl_b { pc = 0x4FA7BD; continue; }
                pc = 0x4FA792;
                continue;
            }
            0x4FA792 => {
                esi = self.m.r32(ecx.wrapping_add(0xC));
                eax = (eax & 0xFF);
                eax = (self.m.r8(esi.wrapping_add(eax.wrapping_mul(1))) as u32);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x4FA7A4; continue; }
                pc = 0x4FA7A0;
                continue;
            }
            0x4FA7A0 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FA7A4 => {
                ecx = self.m.r32(ecx.wrapping_add(8));
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                eax = (self.m.r16(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_sub(8)) as u32);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                self.m.w32(edx, (eax));
                eax = 1;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FA7BD => {
                ecx = (((self.m.r16(ecx.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                self.m.w32(edx, (ecx));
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

    /// WA 0x4fa7d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fa7d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FA7D0, 0);
        let mut pc = 0x4FA7D0u32;
        loop {
            match pc {
            0x4FA7D0 => {
                ecx = (((self.m.r16(eax) as u32) as u16 as i16 as i32) as u32);
                self.m.w32(edx, (ecx));
                ecx = (((self.m.r16(eax.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(edi, (ecx));
                fl_a = (((self.m.r16(eax.wrapping_add(4)) as u32)) & 0xFFFF); fl_b = (((esi & 0xFFFF)) & 0xFFFF);
                if (fl_a as u16 as i16) <= (fl_b as u16 as i16) { pc = 0x4FA80F; continue; }
                pc = 0x4FA7E4;
                continue;
            }
            0x4FA7E4 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4FA7F0;
                continue;
            }
            0x4FA7F0 => {
                ecx = self.m.r32(eax.wrapping_add(8));
                ecx = (self.m.r16(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(4)) as u32);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(edi);
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4FA801; continue; }
                pc = 0x4FA7FF;
                continue;
            }
            0x4FA7FF => {
                self.m.w32(edi, (ecx));
                pc = 0x4FA801;
                continue;
            }
            0x4FA801 => {
                ecx = (((self.m.r16(eax.wrapping_add(4)) as u32) as u16 as i16 as i32) as u32);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 0xC;
                edx = edx.wrapping_add(0xC);
                fl_a = edx; fl_b = addo;
                fl_a = esi; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FA7F0; continue; }
                pc = 0x4FA80F;
                continue;
            }
            0x4FA80F => {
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

    /// WA 0x4fa820 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fa820(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FA820, 0);
        let mut pc = 0x4FA820u32;
        loop {
            match pc {
            0x4FA820 => {
                ecx = self.m.r32(eax.wrapping_add(0x14));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = edx;
                if fl_a != fl_b { pc = 0x4FA82C; continue; }
                pc = 0x4FA829;
                continue;
            }
            0x4FA829 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FA82C => {
                ecx = self.m.r32(ecx.wrapping_add(4));
                fl_a = ecx; fl_b = edx;
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                if fl_a != fl_b { pc = 0x4FA849; continue; }
                pc = 0x4FA836;
                continue;
            }
            0x4FA836 => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(eax.wrapping_add(0x18)).wrapping_add(0xFFFFFFFF)); self.m.w32(eax.wrapping_add(0x18), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x18)); fl_b = addo;
                self.m.w32(eax.wrapping_add(0x10), (edx));
                self.m.w32(eax.wrapping_add(0xC), (edx));
                self.m.w32(eax.wrapping_add(8), (edx));
                eax = 1;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FA849 => {
                fl_a = ecx; fl_b = self.m.r32(eax);
                ecx = ecx.wrapping_sub(self.m.r32(eax));
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(eax.wrapping_add(0x18)).wrapping_add(0xFFFFFFFF)); self.m.w32(eax.wrapping_add(0x18), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x18)); fl_b = addo;
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                eax = 1;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4fa860 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fa860(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FA860, 0);
        let mut pc = 0x4FA860u32;
        loop {
            match pc {
            0x4FA860 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B6A8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x3C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi, (0x664188));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FA885);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x4FA885); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FA860, 0x4FA885);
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
                ebp = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x18), (eax));
                self.m.w32(esp.wrapping_add(8), (esi));
                fl_a = esi; fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x14), (ebp));
                if fl_a == fl_b { pc = 0x4FA8F9; continue; }
                pc = 0x4FA8AE;
                continue;
            }
            0x4FA8AE => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x80020; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(4), (0x80000));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FA8C0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x4FA8C0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FA860, 0x4FA8C0);
                { let v = 0x80000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = eax;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FA8CE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x4FA8CE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FA860, 0x4FA8CE);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esi, (ebx));
                self.m.w32(esi.wrapping_add(0x18), (ebp));
                self.m.w32(esi.wrapping_add(0x14), (ebp));
                self.m.w32(esi.wrapping_add(0x10), (ebp));
                self.m.w32(esi.wrapping_add(0xC), (ebp));
                self.m.w32(esi.wrapping_add(8), (ebp));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(edi.wrapping_add(4), (esi));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = edi;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp.wrapping_add(4));
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FA8F9 => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                self.m.w32(edi.wrapping_add(4), (ebp));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = edi;
                ebp = self.m.r32(esp);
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

    /// WA 0x4fa910 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fa910(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FA910, 0);
        let mut pc = 0x4FA910u32;
        loop {
            match pc {
            0x4FA910 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esi.wrapping_add(4));
                fl_a = edi & edi; fl_b = 0;
                self.m.w32(esi, (0x664188));
                if fl_a == 0 { pc = 0x4FA932; continue; }
                pc = 0x4FA921;
                continue;
            }
            0x4FA921 => {
                eax = self.m.r32(edi);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FA929);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x4FA929); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FA910, 0x4FA929);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FA92F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x4FA92F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FA910, 0x4FA92F);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x4FA932;
                continue;
            }
            0x4FA932 => {
                fl_a = (((self.m.r8(esp.wrapping_add(0xC)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x4FA942; continue; }
                pc = 0x4FA939;
                continue;
            }
            0x4FA939 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FA93F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x4FA93F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FA910, 0x4FA93F);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x4FA942;
                continue;
            }
            0x4FA942 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x4fa950 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fa950(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FA950, 0);
        let mut pc = 0x4FA950u32;
        loop {
            match pc {
            0x4FA950 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                let addo = 8;
                edi = edi.wrapping_add(8);
                fl_a = edi; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (edi));
                let addo = 0xB;
                edi = edi.wrapping_add(0xB);
                fl_a = edi; fl_b = addo;
                edi = edi & 0xFFFFFFFC;
                fl_a = edi; fl_b = 0;
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4FA970;
                continue;
            }
            0x4FA970 => {
                eax = self.m.r32(ebp.wrapping_add(4));
                edx = self.m.r32(eax.wrapping_add(8));
                ecx = self.m.r32(eax.wrapping_add(0xC));
                fl_a = edx; fl_b = ecx;
                esi = edx.wrapping_add(edi.wrapping_mul(1));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FA984; continue; }
                pc = 0x4FA980;
                continue;
            }
            0x4FA980 => {
                fl_a = esi; fl_b = ecx;
                pc = 0x4FA98D;
                continue;
            }
            0x4FA984 => {
                fl_a = esi; fl_b = self.m.r32(eax.wrapping_add(4));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FA98F; continue; }
                pc = 0x4FA989;
                continue;
            }
            0x4FA989 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi; fl_b = ecx;
                pc = 0x4FA98D;
                continue;
            }
            0x4FA98D => {
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FA9C1; continue; }
                pc = 0x4FA98F;
                continue;
            }
            0x4FA98F => {
                ecx = self.m.r32(eax);
                esi = self.m.r32(esp.wrapping_add(0x14));
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                self.m.w32(ecx, (esi));
                self.m.w32(ecx.wrapping_add(4), (ebx));
                esi = self.m.r32(eax.wrapping_add(0x10));
                fl_a = esi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x4FA9A6; continue; }
                pc = 0x4FA9A3;
                continue;
            }
            0x4FA9A3 => {
                self.m.w32(esi.wrapping_add(4), (ecx));
                pc = 0x4FA9A6;
                continue;
            }
            0x4FA9A6 => {
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = ebx;
                self.m.w32(eax.wrapping_add(0x10), (ecx));
                if fl_a != fl_b { pc = 0x4FA9B1; continue; }
                pc = 0x4FA9AE;
                continue;
            }
            0x4FA9AE => {
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                pc = 0x4FA9B1;
                continue;
            }
            0x4FA9B1 => {
                let addo = 1;
                { let v = (self.m.r32(eax.wrapping_add(0x18)).wrapping_add(1)); self.m.w32(eax.wrapping_add(0x18), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x18)); fl_b = addo;
                let addo = edi;
                edx = edx.wrapping_add(edi);
                fl_a = edx; fl_b = addo;
                self.m.w32(eax.wrapping_add(8), (edx));
                eax = ecx.wrapping_add(8);
                fl_a = eax; fl_b = ebx;
                if fl_a != fl_b { pc = 0x4FAA16; continue; }
                pc = 0x4FA9C1;
                continue;
            }
            0x4FA9C1 => {
                eax = self.m.r32(ebp.wrapping_add(4));
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x4FA970; continue; }
                pc = 0x4FA9C9;
                continue;
            }
            0x4FA9C9 => {
                eax = self.m.r32(eax.wrapping_add(0x14));
                let addo = 8;
                eax = eax.wrapping_add(8);
                fl_a = eax; fl_b = addo;
                if fl_a == 0 { pc = 0x4FA970; continue; }
                pc = 0x4FA9D1;
                continue;
            }
            0x4FA9D1 => {
                ecx = self.m.r32(eax.wrapping_add(4));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(4));
                esi = eax.wrapping_add(8);
                eax = self.m.r32(eax);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FA9E2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FA9E2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FA950, 0x4FA9E2);
                eax = self.m.r32(ebp.wrapping_add(4));
                ecx = self.m.r32(eax.wrapping_add(0x14));
                fl_a = ecx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x4FA970; continue; }
                pc = 0x4FA9EC;
                continue;
            }
            0x4FA9EC => {
                ecx = self.m.r32(ecx.wrapping_add(4));
                fl_a = ecx; fl_b = ebx;
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                if fl_a != fl_b { pc = 0x4FAA08; continue; }
                pc = 0x4FA9F6;
                continue;
            }
            0x4FA9F6 => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(eax.wrapping_add(0x18)).wrapping_add(0xFFFFFFFF)); self.m.w32(eax.wrapping_add(0x18), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x18)); fl_b = addo;
                self.m.w32(eax.wrapping_add(0x10), (ebx));
                self.m.w32(eax.wrapping_add(0xC), (ebx));
                self.m.w32(eax.wrapping_add(8), (ebx));
                pc = 0x4FA970;
                continue;
            }
            0x4FAA08 => {
                fl_a = ecx; fl_b = self.m.r32(eax);
                ecx = ecx.wrapping_sub(self.m.r32(eax));
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(eax.wrapping_add(0x18)).wrapping_add(0xFFFFFFFF)); self.m.w32(eax.wrapping_add(0x18), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x18)); fl_b = addo;
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                pc = 0x4FA970;
                continue;
            }
            0x4FAA16 => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                edx = self.m.r32(esp.wrapping_add(0x18));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax, (ecx));
                self.m.w32(eax.wrapping_add(4), (edx));
                let addo = 8;
                eax = eax.wrapping_add(8);
                fl_a = eax; fl_b = addo;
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

    /// WA 0x4faa30 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4faa30(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FAA30, 0);
        let mut pc = 0x4FAA30u32;
        loop {
            match pc {
            0x4FAA30 => {
                self.m.w32(eax.wrapping_add(4), (ecx));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax, (0x66418C));
                self.m.w32(eax.wrapping_add(0x40), (8));
                self.m.w32(eax.wrapping_add(0x48), (ecx));
                self.m.w32(eax.wrapping_add(0x4C), (ecx));
                self.m.w32(eax.wrapping_add(0x44), (ecx));
                self.m.w32(eax.wrapping_add(0x3C), (ecx));
                self.m.w32(eax.wrapping_add(0x50), (ecx));
                self.m.w32(eax.wrapping_add(0x54), (ecx));
                self.m.w32(eax.wrapping_add(0x58), (ecx));
                self.m.w32(eax.wrapping_add(0x5C), (ecx));
                self.m.w32(eax.wrapping_add(0x38), (1));
                self.m.w32(eax.wrapping_add(0x34), (0x664144));
                self.m.w16(eax.wrapping_add(0x30), ((ecx & 0xFFFF)) as u16);
                self.m.w16(eax.wrapping_add(0x12), ((ecx & 0xFFFF)) as u16);
                self.m.w16(eax.wrapping_add(0x16), ((ecx & 0xFFFF)) as u16);
                self.m.w16(eax.wrapping_add(0x18), ((ecx & 0xFFFF)) as u16);
                self.m.w32(eax.wrapping_add(0x60), (ecx));
                self.m.w32(eax.wrapping_add(0x6C), (ecx));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4faa80 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4faa80(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FAA80, 0);
        let mut pc = 0x4FAA80u32;
        loop {
            match pc {
            0x4FAA80 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi.wrapping_add(0x6C));
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esi, (0x66418C));
                if fl_a == 0 { pc = 0x4FAA99; continue; }
                pc = 0x4FAA90;
                continue;
            }
            0x4FAA90 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FAA96);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x4FAA96); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FAA80, 0x4FAA96);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x4FAA99;
                continue;
            }
            0x4FAA99 => {
                fl_a = self.m.r32(esi.wrapping_add(0x38)); fl_b = 0;
                self.m.w32(esi.wrapping_add(0x34), (0x6640EC));
                if fl_a != fl_b { pc = 0x4FAAB2; continue; }
                pc = 0x4FAAA6;
                continue;
            }
            0x4FAAA6 => {
                eax = self.m.r32(esi.wrapping_add(0x3C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FAAAF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x4FAAAF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FAA80, 0x4FAAAF);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x4FAAB2;
                continue;
            }
            0x4FAAB2 => {
                fl_a = (((self.m.r8(esp.wrapping_add(8)) as u32) & 1) & 0xFF); fl_b = 0;
                self.m.w32(esi, (0x664178));
                if fl_a == 0 { pc = 0x4FAAC8; continue; }
                pc = 0x4FAABF;
                continue;
            }
            0x4FAABF => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FAAC5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x4FAAC5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FAA80, 0x4FAAC5);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x4FAAC8;
                continue;
            }
            0x4FAAC8 => {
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

    /// WA 0x4faad0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4faad0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FAAD0, 0);
        let mut pc = 0x4FAAD0u32;
        loop {
            match pc {
            0x4FAAD0 => {
                eax = self.m.r32(esp.wrapping_add(4));
                ecx = self.m.r32(ecx.wrapping_add(0x2C));
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                self.m.w32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(4), (0));
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4faaf0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4faaf0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FAAF0, 0);
        let mut pc = 0x4FAAF0u32;
        loop {
            match pc {
            0x4FAAF0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FAB01);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_566520(&mut r) { self.gen_bt.push(0x4FAB01); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FAAF0, 0x4FAB01);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4FAB16; continue; }
                pc = 0x4FAB05;
                continue;
            }
            0x4FAB05 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(eax.wrapping_add(4));
                edx = self.m.r32(edx.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FAB12);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FAB12); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FAAF0, 0x4FAB12);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x4FAB6D; continue; }
                pc = 0x4FAB16;
                continue;
            }
            0x4FAB16 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FAB1C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5666d0(&mut r) { self.gen_bt.push(0x4FAB1C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FAAF0, 0x4FAB1C);
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x4FAB28; continue; }
                pc = 0x4FAB22;
                continue;
            }
            0x4FAB22 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FAB28 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x10));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FAB32);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FAB32); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FAAF0, 0x4FAB32);
                edi = eax;
                eax = edi.wrapping_add(3);
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                let addo = 0x20;
                eax = eax.wrapping_add(0x20);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FAB43);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x4FAB43); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FAAF0, 0x4FAB43);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FAB4E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x4FAB4E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FAAF0, 0x4FAB4E);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(ebp.wrapping_add(0x6C), (ebx));
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FAB5F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FAB5F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FAAF0, 0x4FAB5F);
                edx = self.m.r32(esi);
                eax = self.m.r32(edx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FAB69);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FAB69); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FAAF0, 0x4FAB69);
                eax = self.m.r32(ebp.wrapping_add(0x6C));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x4FAB6D;
                continue;
            }
            0x4FAB6D => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FAB79);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fab80(&mut r) { self.gen_bt.push(0x4FAB79); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FAAF0, 0x4FAB79);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x4fab80 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fab80(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FAB80, 0);
        let mut pc = 0x4FAB80u32;
        loop {
            match pc {
            0x4FAB80 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(0x7A0870);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = edx.wrapping_add(4);
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                eax = self.m.r32(esi.wrapping_sub(4));
                let addo = eax;
                { let v = (self.m.r32(0x7A0864).wrapping_add(eax)); self.m.w32(0x7A0864, v); }
                fl_a = self.m.r32(0x7A0864); fl_b = addo;
                self.m.w32(edi.wrapping_add(0x60), (esi));
                ebx = (self.m.r16(esi) as u32);
                let addo = 2;
                esi = esi.wrapping_add(2);
                fl_a = esi; fl_b = addo;
                self.m.w32(edi.wrapping_add(0x68), (esi));
                self.m.w16(edi.wrapping_add(0x14), ((ebx & 0xFFFF)) as u16);
                ebx = (self.m.r16(esi) as u32);
                ebx = (ebx & 0xFFFF);
                let addo = ebx;
                ebp = ebp.wrapping_add(ebx);
                fl_a = ebp; fl_b = addo;
                ebp = ebp.wrapping_add(ebx.wrapping_mul(2));
                self.m.w32(0x7A0870, (ebp));
                ebp = self.m.r32(edi.wrapping_add(0x68));
                self.m.w8(ebp, (0) as u8);
                ebp = 1;
                let addo = 2;
                esi = esi.wrapping_add(2);
                fl_a = esi; fl_b = addo;
                fl_a = ebx; fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FAC00; continue; }
                pc = 0x4FABD9;
                continue;
            }
            0x4FABD9 => {
                pc = 0x4FABE0;
                continue;
            }
            0x4FABE0 => {
                eax = self.m.r32(esi);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FABE8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5412b0(&mut r) { self.gen_bt.push(0x4FABE8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FAB80, 0x4FABE8);
                edx = self.m.r32(edi.wrapping_add(0x68));
                self.m.w8(edx.wrapping_add(ebp.wrapping_mul(1)), ((eax & 0xFF)) as u8);
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                let addo = 3;
                esi = esi.wrapping_add(3);
                fl_a = esi; fl_b = addo;
                fl_a = ebp; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4FABE0; continue; }
                pc = 0x4FABF8;
                continue;
            }
            0x4FABF8 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x4FAC00;
                continue;
            }
            0x4FAC00 => {
                ebx = (ebx & !0xFFFF) | (((self.m.r16(edi.wrapping_add(0x14)) as u32)) & 0xFFFF);
                ebx = (ebx & !0xFFFF) | (((ebx & 0xFFFF) & 0x4000) & 0xFFFF);
                fl_a = (((ebx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a == 0 { pc = 0x4FAC28; continue; }
                pc = 0x4FAC0B;
                continue;
            }
            0x4FAC0B => {
                ecx = (self.m.r16(esi) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                let addo = 5;
                esi = esi.wrapping_add(5);
                fl_a = esi; fl_b = addo;
                self.m.w16(edi.wrapping_add(0x30), ((ecx & 0xFFFF)) as u16);
                esi = esi & 0xFFFFFFFC;
                fl_a = esi; fl_b = 0;
                ecx = (ecx & 0xFFFF);
                let addo = edx;
                esi = esi.wrapping_add(edx);
                fl_a = esi; fl_b = addo;
                ecx = ecx.wrapping_add(ecx.wrapping_mul(2));
                self.m.w32(edi.wrapping_add(0x2C), (esi));
                esi = esi.wrapping_add(ecx.wrapping_mul(4));
                pc = 0x4FAC28;
                continue;
            }
            0x4FAC28 => {
                ecx = self.m.r32(esi);
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                self.m.w32(edi.wrapping_add(8), (ecx));
                ecx = (self.m.r16(esi) as u32);
                let addo = 2;
                esi = esi.wrapping_add(2);
                fl_a = esi; fl_b = addo;
                self.m.w16(edi.wrapping_add(0x10), ((ecx & 0xFFFF)) as u16);
                ecx = (self.m.r16(esi) as u32);
                let addo = 2;
                esi = esi.wrapping_add(2);
                fl_a = esi; fl_b = addo;
                self.m.w16(edi.wrapping_add(0xC), ((ecx & 0xFFFF)) as u16);
                ecx = (self.m.r16(esi) as u32);
                let addo = 2;
                esi = esi.wrapping_add(2);
                fl_a = esi; fl_b = addo;
                self.m.w16(edi.wrapping_add(0xE), ((ecx & 0xFFFF)) as u16);
                ecx = (self.m.r16(esi) as u32);
                let addo = 2;
                esi = esi.wrapping_add(2);
                fl_a = esi; fl_b = addo;
                fl_a = (((ecx & 0xFFFF) & (ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                self.m.w16(edi.wrapping_add(0x12), ((ecx & 0xFFFF)) as u16);
                self.m.w16(edi.wrapping_add(0x16), ((ecx & 0xFFFF)) as u16);
                if (fl_a as u16 as i16) >= 0 { pc = 0x4FAC93; continue; }
                pc = 0x4FAC61;
                continue;
            }
            0x4FAC61 => {
                ecx = (ecx & 0xFFFF);
                ebp = ecx;
                fl_c = (ebp >> (8 - 1)) & 1;
                ebp = (ebp >> (8 & 31));
                fl_a = ebp; fl_b = 0;
                ebp = ebp & 0x7F;
                fl_a = ebp; fl_b = 0;
                fl_c = ((ebp as u64) >> (32 - 16)) as u32 & 1;
                ebp = ebp.wrapping_shl(0x10 & 31);
                fl_a = ebp; fl_b = 0;
                fl_c = (((ebp as i32) >> (5 - 1)) as u32) & 1;
                ebp = (((ebp as i32) >> (5 & 31)) as u32);
                fl_a = ebp; fl_b = 0;
                ecx = ecx & 0x7F;
                fl_a = ecx; fl_b = 0;
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                self.m.w32(edi.wrapping_add(0x1C), (ebp));
                ebp = 1;
                fl_c = (((ecx as i32) >> (5 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (5 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                self.m.w32(edi.wrapping_add(0x20), (ecx));
                self.m.w16(edi.wrapping_add(0x12), ((ebp & 0xFFFF)) as u16);
                self.m.w16(edi.wrapping_add(0x16), ((ebp & 0xFFFF)) as u16);
                self.m.w32(edi.wrapping_add(0x24), (ebp));
                pc = 0x4FAC9F;
                continue;
            }
            0x4FAC93 => {
                self.m.w32(edi.wrapping_add(0x24), (0));
                ebp = 1;
                pc = 0x4FAC9F;
                continue;
            }
            0x4FAC9F => {
                ecx = (self.m.r16(edi.wrapping_add(0x12)) as u32);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                let addo = 3;
                esi = esi.wrapping_add(3);
                fl_a = esi; fl_b = addo;
                esi = esi & 0xFFFFFFFC;
                fl_a = esi; fl_b = 0;
                let addo = edx;
                esi = esi.wrapping_add(edx);
                fl_a = esi; fl_b = addo;
                fl_a = (((ebx & 0xFFFF) & (ebx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = ecx.wrapping_add(ecx.wrapping_mul(2));
                ecx = esi.wrapping_add(ecx.wrapping_mul(4));
                self.m.w32(edi.wrapping_add(0x28), (esi));
                self.m.w32(edi.wrapping_add(0x64), (ecx));
                if fl_a != 0 { pc = 0x4FACD9; continue; }
                pc = 0x4FACBE;
                continue;
            }
            0x4FACBE => {
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = self.m.r32(edi.wrapping_add(0x68));
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FACD9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b2beb(&mut r) { self.gen_bt.push(0x4FACD9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FAB80, 0x4FACD9);
                pc = 0x4FACD9;
                continue;
            }
            0x4FACD9 => {
                edx = (self.m.r16(edi.wrapping_add(0x12)) as u32);
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x4FAD14; continue; }
                pc = 0x4FACE1;
                continue;
            }
            0x4FACE1 => {
                eax = self.m.r32(edi.wrapping_add(0x28));
                ecx = (self.m.r16(edi.wrapping_add(0x12)) as u32);
                let addo = 6;
                eax = eax.wrapping_add(6);
                fl_a = eax; fl_b = addo;
                pc = 0x4FACF0;
                continue;
            }
            0x4FACF0 => {
                esi = (((self.m.r16(eax.wrapping_sub(2)) as u32) as u16 as i16 as i32) as u32);
                edi = (((self.m.r16(eax.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                ebx = (((self.m.r16(eax) as u32) as u16 as i16 as i32) as u32);
                fl_a = edi; fl_b = esi;
                edi = edi.wrapping_sub(esi);
                esi = (((self.m.r16(eax.wrapping_add(4)) as u32) as u16 as i16 as i32) as u32);
                fl_a = esi; fl_b = ebx;
                esi = esi.wrapping_sub(ebx);
                edi = edi.wrapping_mul(esi);
                let addo = edi;
                { let v = (self.m.r32(0x7A086C).wrapping_add(edi)); self.m.w32(0x7A086C, v); }
                fl_a = self.m.r32(0x7A086C); fl_b = addo;
                let addo = 0xC;
                eax = eax.wrapping_add(0xC);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x4FACF0; continue; }
                pc = 0x4FAD14;
                continue;
            }
            0x4FAD14 => {
                let addo = edx;
                { let v = (self.m.r32(0x7A0868).wrapping_add(edx)); self.m.w32(0x7A0868, v); }
                fl_a = self.m.r32(0x7A0868); fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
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

    /// WA 0x4fad30 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fad30(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FAD30, 0);
        let mut pc = 0x4FAD30u32;
        loop {
            match pc {
            0x4FAD30 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x18));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x18));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                eax = (self.m.r16(esi.wrapping_add(0x10)) as u32);
                fl_a = (((eax & 0xFF) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x4FAD4D; continue; }
                pc = 0x4FAD45;
                continue;
            }
            0x4FAD45 => {
                edx = edx & 0xFFFF;
                fl_a = edx; fl_b = 0;
                pc = 0x4FAD62;
                continue;
            }
            0x4FAD4D => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x4FAD55; continue; }
                pc = 0x4FAD51;
                continue;
            }
            0x4FAD51 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4FAD62;
                continue;
            }
            0x4FAD55 => {
                fl_a = edx; fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FAD62; continue; }
                pc = 0x4FAD5D;
                continue;
            }
            0x4FAD5D => {
                edx = 0xFFFF;
                pc = 0x4FAD62;
                continue;
            }
            0x4FAD62 => {
                fl_a = (((eax & 0xFF) & 2) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x4FAD7F; continue; }
                pc = 0x4FAD66;
                continue;
            }
            0x4FAD66 => {
                edx = edx & 0xFFFF;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FAD7F; continue; }
                pc = 0x4FAD76;
                continue;
            }
            0x4FAD76 => {
                eax = 0x1FFFE;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = eax;
                pc = 0x4FAD7F;
                continue;
            }
            0x4FAD7F => {
                fl_a = self.m.r32(esi.wrapping_add(0x24)); fl_b = 0;
                if fl_a == fl_b { pc = 0x4FAD9E; continue; }
                pc = 0x4FAD85;
                continue;
            }
            0x4FAD85 => {
                ecx = self.m.r32(esi.wrapping_add(0x1C));
                eax = self.m.r32(esi.wrapping_add(0x20));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                self.m.w32(edi, (eax));
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4FADCD;
                continue;
            }
            0x4FAD9E => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x18)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x4FADBD; continue; }
                pc = 0x4FADA4;
                continue;
            }
            0x4FADA4 => {
                ecx = (self.m.r16(esi.wrapping_add(0x16)) as u32);
                eax = ecx;
                eax = eax.wrapping_mul(edx);
                let addo = 0x8000;
                eax = eax.wrapping_add(0x8000);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = ecx;
                if fl_a != fl_b { pc = 0x4FADC7; continue; }
                pc = 0x4FADB9;
                continue;
            }
            0x4FADB9 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4FADC7;
                continue;
            }
            0x4FADBD => {
                eax = (self.m.r16(esi.wrapping_add(0x16)) as u32);
                eax = eax.wrapping_mul(edx);
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                pc = 0x4FADC7;
                continue;
            }
            0x4FADC7 => {
                self.m.w32(edi, (0));
                pc = 0x4FADCD;
                continue;
            }
            0x4FADCD => {
                ecx = self.m.r32(esi.wrapping_add(0x28));
                edi = eax.wrapping_add(eax.wrapping_mul(2));
                let addo = edi;
                edi = edi.wrapping_add(edi);
                fl_a = edi; fl_b = addo;
                let addo = edi;
                edi = edi.wrapping_add(edi);
                fl_a = edi; fl_b = addo;
                edx = (((self.m.r16(ecx.wrapping_add(edi.wrapping_mul(1)).wrapping_add(4)) as u32) as u16 as i16 as i32) as u32);
                ecx = self.m.r32(esp.wrapping_add(0x18));
                self.m.w32(ecx, (edx));
                eax = self.m.r32(esi.wrapping_add(0x28));
                edx = (((self.m.r16(eax.wrapping_add(edi.wrapping_mul(1)).wrapping_add(6)) as u32) as u16 as i16 as i32) as u32);
                self.m.w32(ebp, (edx));
                eax = self.m.r32(esi.wrapping_add(0x28));
                edx = (((self.m.r16(eax.wrapping_add(edi.wrapping_mul(1)).wrapping_add(8)) as u32) as u16 as i16 as i32) as u32);
                self.m.w32(ebx, (edx));
                eax = self.m.r32(esi.wrapping_add(0x28));
                eax = (((self.m.r16(eax.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0xA)) as u32) as u16 as i16 as i32) as u32);
                edx = self.m.r32(esp.wrapping_add(0x24));
                self.m.w32(edx, (eax));
                fl_a = eax; fl_b = self.m.r32(ebp);
                eax = eax.wrapping_sub(self.m.r32(ebp));
                ebx = self.m.r32(ebx);
                fl_a = ebx; fl_b = self.m.r32(ecx);
                ebx = ebx.wrapping_sub(self.m.r32(ecx));
                edx = self.m.r32(esp.wrapping_add(0x10));
                ecx = eax;
                eax = (self.m.r16(esi.wrapping_add(0xC)) as u32);
                self.m.w32(edx, (eax));
                eax = (self.m.r16(esi.wrapping_add(0xE)) as u32);
                edx = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(edx, (eax));
                fl_a = (((self.m.r16(esi.wrapping_add(0x14)) as u32) & 0x4000) & 0xFFFF); fl_b = 0;
                self.m.w32(esp.wrapping_add(0x20), (ecx));
                if fl_a == 0 { pc = 0x4FAE8F; continue; }
                pc = 0x4FAE2E;
                continue;
            }
            0x4FAE2E => {
                eax = self.m.r32(esi.wrapping_add(0x28));
                edx = (((self.m.r8(eax.wrapping_add(edi.wrapping_mul(1)).wrapping_add(3)) as u32) as u8 as i8 as i32) as u32);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ebp = edx.wrapping_add(edx.wrapping_mul(2));
                let addo = ebp;
                ebp = ebp.wrapping_add(ebp);
                fl_a = ebp; fl_b = addo;
                let addo = ebp;
                ebp = ebp.wrapping_add(ebp);
                fl_a = ebp; fl_b = addo;
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4FAE7A; continue; }
                pc = 0x4FAE48;
                continue;
            }
            0x4FAE48 => {
                ecx = self.m.r32(esi.wrapping_add(4));
                eax = self.m.r32(eax.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FAE56);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fa950(&mut r) { self.gen_bt.push(0x4FAE56); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FAD30, 0x4FAE56);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(edx.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(4), (eax));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(esi.wrapping_add(0x64));
                ecx = self.m.r32(esi.wrapping_add(0x68));
                let addo = self.m.r32(eax.wrapping_add(ebp.wrapping_mul(1)));
                edx = edx.wrapping_add(self.m.r32(eax.wrapping_add(ebp.wrapping_mul(1))));
                fl_a = edx; fl_b = addo;
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
                eax = self.m.r32(eax.wrapping_add(4));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FAE76);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b29e0(&mut r) { self.gen_bt.push(0x4FAE76); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FAD30, 0x4FAE76);
                ecx = self.m.r32(esp.wrapping_add(0x20));
                pc = 0x4FAE7A;
                continue;
            }
            0x4FAE7A => {
                edx = self.m.r32(esi.wrapping_add(0x28));
                edi = self.m.r32(edi.wrapping_add(edx.wrapping_mul(1)));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edi = edi & 0xFFFFFF;
                fl_a = edi; fl_b = 0;
                let addo = self.m.r32(eax.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(4));
                edi = edi.wrapping_add(self.m.r32(eax.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(4)));
                fl_a = edi; fl_b = addo;
                pc = 0x4FAE98;
                continue;
            }
            0x4FAE8F => {
                edx = self.m.r32(esi.wrapping_add(0x28));
                edi = self.m.r32(edx.wrapping_add(edi.wrapping_mul(1)));
                let addo = self.m.r32(esi.wrapping_add(0x64));
                edi = edi.wrapping_add(self.m.r32(esi.wrapping_add(0x64)));
                fl_a = edi; fl_b = addo;
                pc = 0x4FAE98;
                continue;
            }
            0x4FAE98 => {
                eax = esi.wrapping_add(0x34);
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = edx;
                if fl_a == fl_b { pc = 0x4FAEBA; continue; }
                pc = 0x4FAEA2;
                continue;
            }
            0x4FAEA2 => {
                self.m.w32(eax.wrapping_add(0x28), (ecx));
                self.m.w32(eax.wrapping_add(0x24), (ebx));
                self.m.w32(eax.wrapping_add(0x20), (edx));
                self.m.w32(eax.wrapping_add(0x1C), (edx));
                self.m.w32(eax.wrapping_add(0x10), (ebx));
                self.m.w32(eax.wrapping_add(8), (edi));
                self.m.w32(eax.wrapping_add(0x18), (ecx));
                self.m.w32(eax.wrapping_add(0x14), (ebx));
                pc = 0x4FAEBA;
                continue;
            }
            0x4FAEBA => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x1C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4faec0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4faec0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FAEC0, 0);
        let mut pc = 0x4FAEC0u32;
        loop {
            match pc {
            0x4FAEC0 => {
                fl_a = self.m.r32(eax.wrapping_add(0x28)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4FAECB; continue; }
                pc = 0x4FAEC6;
                continue;
            }
            0x4FAEC6 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FAECB => {
                edx = self.m.r32(eax.wrapping_add(8));
                self.m.w32(esi, (edx));
                fl_a = (((self.m.r8(eax.wrapping_add(0x10)) as u32) & 2) & 0xFF); fl_b = 0;
                edx = (self.m.r16(eax.wrapping_add(0x16)) as u32);
                if fl_a == 0 { pc = 0x4FAEDE; continue; }
                pc = 0x4FAEDA;
                continue;
            }
            0x4FAEDA => {
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                pc = 0x4FAEDE;
                continue;
            }
            0x4FAEDE => {
                self.m.w32(ecx, (edx));
                eax = (self.m.r8(eax.wrapping_add(0x10)) as u32);
                ecx = self.m.r32(esp.wrapping_add(4));
                eax = eax & 1;
                fl_a = eax; fl_b = 0;
                self.m.w32(ecx, (eax));
                eax = 0x664170;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4faf00 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4faf00(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FAF00, 0);
        let mut pc = 0x4FAF00u32;
        loop {
            match pc {
            0x4FAF00 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B6A8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x1C));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x1C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                self.m.w32(ebp.wrapping_add(8), (eax));
                edi = ebp.wrapping_add(4);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x30);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_add(0x14), (esi));
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(0x20));
                eax = eax.wrapping_add(eax.wrapping_mul(4));
                ecx = self.m.r32(eax.wrapping_mul(8).wrapping_add(0x6A9038));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FAF4B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FAF4B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FAF00, 0x4FAF4B);
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x4FAF55; continue; }
                pc = 0x4FAF4F;
                continue;
            }
            0x4FAF4F => {
                fl_a = 0; fl_b = ebx;
                ebx = 0u32.wrapping_sub(ebx);
                eax = ebx;
                pc = 0x4FAF5F;
                continue;
            }
            0x4FAF55 => {
                eax = self.m.r32(esp.wrapping_add(0x2C));
                eax = eax.wrapping_mul(ebx);
                let addo = 7;
                eax = eax.wrapping_add(7);
                fl_a = eax; fl_b = addo;
                pc = 0x4FAF5F;
                continue;
            }
            0x4FAF5F => {
                self.m.w32(ebp, (eax));
                eax = self.m.r32(esi);
                eax = self.m.r32(eax.wrapping_add(4));
                ecx = esp.wrapping_add(0x24);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x2C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FAF75);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FAF75); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FAF00, 0x4FAF75);
                eax = self.m.r32(ebp);
                ecx = self.m.r32(esp.wrapping_add(0x28));
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4FAF91; continue; }
                pc = 0x4FAF80;
                continue;
            }
            0x4FAF80 => {
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x4FAF84)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                self.m.w32(ebp, (ecx));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                eax = eax.wrapping_mul(self.m.r32(edi));
                self.m.w32(edi, (eax));
                pc = 0x4FAF91;
                continue;
            }
            0x4FAF91 => {
                let addo = 1;
                { let v = (self.m.r32(edi).wrapping_add(1)); self.m.w32(edi, v); }
                fl_a = self.m.r32(edi); fl_b = addo;
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FAF9B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x4FAF9B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FAF00, 0x4FAF9B);
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                esi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FAFA8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x4FAFA8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FAF00, 0x4FAFA8);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x10), (esi));
                fl_a = esi; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x1C), (ebx));
                if fl_a == fl_b { pc = 0x4FAFCD; continue; }
                pc = 0x4FAFB7;
                continue;
            }
            0x4FAFB7 => {
                ecx = self.m.r32(ebp);
                edi = self.m.r32(edi);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx.wrapping_add(8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FAFC5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x4FAFC5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FAF00, 0x4FAFC5);
                self.m.w32(esi, (0x664144));
                pc = 0x4FAFCF;
                continue;
            }
            0x4FAFCD => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4FAFCF;
                continue;
            }
            0x4FAFCF => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp.wrapping_add(0xC), (esi));
                self.m.w32(ebp.wrapping_add(0x10), (ebx));
                self.m.w32(ebp.wrapping_add(0x124), (ebx));
                self.m.w32(ebp.wrapping_add(0x120), (ebx));
                self.m.w32(ebp.wrapping_add(0x12C), (ebx));
                self.m.w32(ebp.wrapping_add(0x128), (ebx));
                self.m.w32(ebp.wrapping_add(0x18), (ebx));
                self.m.w32(ebp.wrapping_add(0x134), (ebx));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(ebp.wrapping_add(0x1C), (0) as u8);
                self.m.w32(ebp.wrapping_add(0x11C), (0xA));
                self.m.w32(ebp.wrapping_add(0x130), (0xFFFFFFFF));
                eax = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4fb030 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fb030(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FB030, 0);
        let mut pc = 0x4FB030u32;
        loop {
            match pc {
            0x4FB030 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax.wrapping_add(0x124), (ecx));
                self.m.w32(eax.wrapping_add(0x120), (ecx));
                self.m.w8(eax.wrapping_add(0x1C), ((ecx & 0xFF)) as u8);
                self.m.w32(eax.wrapping_add(0x11C), (0xA));
                self.m.w32(eax.wrapping_add(0x12C), (ecx));
                self.m.w32(eax.wrapping_add(0x128), (ecx));
                self.m.w32(eax.wrapping_add(0x130), (0xFFFFFFFF));
                self.m.w32(eax.wrapping_add(0x18), (ecx));
                self.m.w32(eax.wrapping_add(0x134), (ecx));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4fb070 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fb070(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FB070, 0);
        let mut pc = 0x4FB070u32;
        loop {
            match pc {
            0x4FB070 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B748; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x18));
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x24));
                fl_a = eax; fl_b = self.m.r32(ebx.wrapping_add(0x11C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x3C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x3C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x3C));
                if fl_a != fl_b { pc = 0x4FB0F8; continue; }
                pc = 0x4FB0A8;
                continue;
            }
            0x4FB0A8 => {
                fl_a = edi; fl_b = self.m.r32(ebx.wrapping_add(0x128));
                if fl_a != fl_b { pc = 0x4FB0F8; continue; }
                pc = 0x4FB0B0;
                continue;
            }
            0x4FB0B0 => {
                fl_a = esi; fl_b = self.m.r32(ebx.wrapping_add(0x12C));
                if fl_a != fl_b { pc = 0x4FB0F8; continue; }
                pc = 0x4FB0B8;
                continue;
            }
            0x4FB0B8 => {
                ecx = self.m.r32(esp.wrapping_add(0x4C));
                fl_a = ecx; fl_b = self.m.r32(ebx.wrapping_add(0x130));
                if fl_a != fl_b { pc = 0x4FB0F8; continue; }
                pc = 0x4FB0C4;
                continue;
            }
            0x4FB0C4 => {
                edx = self.m.r32(esp.wrapping_add(0x34));
                { let v = 0x100; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx.wrapping_add(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FB0D7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d654d(&mut r) { self.gen_bt.push(0x4FB0D7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FB070, 0x4FB0D7);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x4FB0F8; continue; }
                pc = 0x4FB0DE;
                continue;
            }
            0x4FB0DE => {
                ecx = self.m.r32(ebx.wrapping_add(0x120));
                eax = self.m.r32(esp.wrapping_add(0x48));
                self.m.w32(ebp, (ecx));
                edx = self.m.r32(ebx.wrapping_add(0x124));
                self.m.w32(eax, (edx));
                pc = 0x4FB46E;
                continue;
            }
            0x4FB0F8 => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x4FB111; continue; }
                pc = 0x4FB0FC;
                continue;
            }
            0x4FB0FC => {
                ecx = self.m.r32(ebx.wrapping_add(4));
                eax = self.m.r32(ebx);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebx.wrapping_add(0xC));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FB10F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f66e0(&mut r) { self.gen_bt.push(0x4FB10F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FB070, 0x4FB10F);
                pc = 0x4FB119;
                continue;
            }
            0x4FB111 => {
                edi = self.m.r32(ebx.wrapping_add(0xC));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FB119);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f65c0(&mut r) { self.gen_bt.push(0x4FB119); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FB070, 0x4FB119);
                pc = 0x4FB119;
                continue;
            }
            0x4FB119 => {
                fl_a = esi & esi; fl_b = 0;
                eax = self.m.r32(ebx.wrapping_add(8));
                edi = self.m.r32(esp.wrapping_add(0x48));
                edx = eax.wrapping_add(eax.wrapping_mul(4));
                eax = self.m.r32(esp.wrapping_add(0x38));
                ecx = eax.wrapping_add(edx.wrapping_mul(2));
                eax = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A9020));
                ecx = self.m.r32(ebx.wrapping_add(0x14));
                edx = self.m.r32(ecx);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x14), (eax));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x4FB30C; continue; }
                pc = 0x4FB144;
                continue;
            }
            0x4FB144 => {
                eax = self.m.r32(esp.wrapping_add(0x3C));
                edx = self.m.r32(edx.wrapping_add(0x1C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebx.wrapping_add(0xC));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x28));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FB15B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FB15B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FB070, 0x4FB15B);
                ecx = eax;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = self.m.r32(esp.wrapping_add(0x34));
                eax = (eax & !0xFF) | (((self.m.r8(ecx.wrapping_add(eax.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x4FB221; continue; }
                pc = 0x4FB170;
                continue;
            }
            0x4FB170 => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x20) & 0xFF);
                edx = self.m.r32(ebp);
                self.m.w32(esp.wrapping_add(0x30), (edx));
                if fl_a == fl_b { pc = 0x4FB1C6; continue; }
                pc = 0x4FB17B;
                continue;
            }
            0x4FB17B => {
                pc = 0x4FB180;
                continue;
            }
            0x4FB180 => {
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                self.m.w32(esp.wrapping_add(0x44), (ecx));
                if (fl_a.wrapping_sub(fl_b) as i32) < 0 { pc = 0x4FB1D4; continue; }
                pc = 0x4FB189;
                continue;
            }
            0x4FB189 => {
                eax = self.m.r32(ebx.wrapping_add(0x14));
                eax = self.m.r32(eax);
                eax = self.m.r32(eax.wrapping_add(0x24));
                edx = esp.wrapping_add(0x1C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x1C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x3C));
                ecx = (self.m.r8(ecx.wrapping_add(edx.wrapping_mul(1))) as u32);
                edx = self.m.r32(esp.wrapping_add(0x18));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebx.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FB1AE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FB1AE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FB070, 0x4FB1AE);
                ecx = self.m.r32(esp.wrapping_add(0x18));
                edx = self.m.r32(esp.wrapping_add(0x44));
                fl_a = self.m.r32(esp.wrapping_add(0x30)); fl_b = ecx;
                { let v = (self.m.r32(esp.wrapping_add(0x30)).wrapping_sub(ecx)); self.m.w32(esp.wrapping_add(0x30), v); }
                eax = self.m.r32(esp.wrapping_add(0x34));
                fl_a = (((self.m.r8(edx.wrapping_add(eax.wrapping_mul(1))) as u32)) & 0xFF); fl_b = ((0x20) & 0xFF);
                ecx = edx;
                if fl_a != fl_b { pc = 0x4FB180; continue; }
                pc = 0x4FB1C6;
                continue;
            }
            0x4FB1C6 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x30));
                self.m.w32(ebp, (ecx));
                pc = 0x4FB1D4;
                continue;
            }
            0x4FB1D4 => {
                eax = self.m.r32(edi);
                edx = self.m.r32(ebp);
                ecx = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(esp.wrapping_add(0x44), (eax));
                eax = self.m.r32(ebx.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x34), (edx));
                edx = self.m.r32(eax);
                eax = self.m.r32(esp.wrapping_add(0x38));
                edx = self.m.r32(edx.wrapping_add(0x1C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                eax = self.m.r32(esp.wrapping_add(0x4C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebx.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x20));
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebx.wrapping_add(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FB20B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FB20B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FB070, 0x4FB20B);
                eax = self.m.r32(ebp);
                ecx = self.m.r32(esp.wrapping_add(0x30));
                fl_a = ecx; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4FB218; continue; }
                pc = 0x4FB216;
                continue;
            }
            0x4FB216 => {
                eax = ecx;
                pc = 0x4FB218;
                continue;
            }
            0x4FB218 => {
                self.m.w32(ebp, (eax));
                eax = self.m.r32(esp.wrapping_add(0x44));
                let addo = eax;
                { let v = (self.m.r32(edi).wrapping_add(eax)); self.m.w32(edi, v); }
                fl_a = self.m.r32(edi); fl_b = addo;
                pc = 0x4FB221;
                continue;
            }
            0x4FB221 => {
                let addo = 6;
                { let v = (self.m.r32(ebp).wrapping_add(6)); self.m.w32(ebp, v); }
                fl_a = self.m.r32(ebp); fl_b = addo;
                ecx = self.m.r32(ebx.wrapping_add(0xC));
                eax = self.m.r32(ebp);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FB239);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f67f0(&mut r) { self.gen_bt.push(0x4FB239); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FB070, 0x4FB239);
                edx = self.m.r32(edi);
                eax = self.m.r32(ebx.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp);
                edx = 1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FB24E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f67f0(&mut r) { self.gen_bt.push(0x4FB24E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FB070, 0x4FB24E);
                ecx = self.m.r32(ebx.wrapping_add(0xC));
                eax = self.m.r32(edi);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FB261);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f68a0(&mut r) { self.gen_bt.push(0x4FB261); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FB070, 0x4FB261);
                edx = self.m.r32(ebp);
                eax = self.m.r32(ebx.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi);
                edx = 1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FB276);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f68a0(&mut r) { self.gen_bt.push(0x4FB276); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FB070, 0x4FB276);
                ecx = self.m.r32(ebx.wrapping_add(0xC));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FB285);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FB285); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FB070, 0x4FB285);
                ecx = self.m.r32(ebx.wrapping_add(0xC));
                eax = self.m.r32(ebp);
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x14));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FB299);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FB299); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FB070, 0x4FB299);
                edx = self.m.r32(edi);
                ecx = self.m.r32(ebx.wrapping_add(0xC));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x14));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FB2AC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FB2AC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FB070, 0x4FB2AC);
                eax = self.m.r32(edi);
                ecx = self.m.r32(ebx.wrapping_add(0xC));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x14));
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp);
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FB2C4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FB2C4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FB070, 0x4FB2C4);
                ecx = self.m.r32(ebx.wrapping_add(0xC));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FB2D4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FB2D4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FB070, 0x4FB2D4);
                ecx = self.m.r32(ebx.wrapping_add(0xC));
                eax = self.m.r32(ecx);
                edx = self.m.r32(ebp);
                eax = self.m.r32(eax.wrapping_add(0x14));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FB2E6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FB2E6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FB070, 0x4FB2E6);
                ecx = self.m.r32(ebx.wrapping_add(0xC));
                eax = self.m.r32(edi);
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x14));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FB2F7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FB2F7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FB070, 0x4FB2F7);
                edx = self.m.r32(edi);
                ecx = self.m.r32(ebx.wrapping_add(0xC));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x14));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebp);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FB30A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FB30A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FB070, 0x4FB30A);
                pc = 0x4FB323;
                continue;
            }
            0x4FB30C => {
                edi = self.m.r32(esp.wrapping_add(0x3C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebx.wrapping_add(0xC));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x1C));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FB31F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FB31F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FB070, 0x4FB31F);
                edi = self.m.r32(esp.wrapping_add(0x48));
                pc = 0x4FB323;
                continue;
            }
            0x4FB323 => {
                let addo = 1;
                { let v = (self.m.r32(ebp).wrapping_add(1)); self.m.w32(ebp, v); }
                fl_a = self.m.r32(ebp); fl_b = addo;
                let addo = 1;
                { let v = (self.m.r32(edi).wrapping_add(1)); self.m.w32(edi, v); }
                fl_a = self.m.r32(edi); fl_b = addo;
                eax = self.m.r32(ebx);
                fl_a = self.m.r32(ebp); fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4FB334; continue; }
                pc = 0x4FB331;
                continue;
            }
            0x4FB331 => {
                self.m.w32(ebp, (eax));
                pc = 0x4FB334;
                continue;
            }
            0x4FB334 => {
                eax = self.m.r32(ebx.wrapping_add(4));
                fl_a = self.m.r32(edi); fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4FB33D; continue; }
                pc = 0x4FB33B;
                continue;
            }
            0x4FB33B => {
                self.m.w32(edi, (eax));
                pc = 0x4FB33D;
                continue;
            }
            0x4FB33D => {
                eax = self.m.r32(esp.wrapping_add(0x4C));
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FB41E; continue; }
                pc = 0x4FB34C;
                continue;
            }
            0x4FB34C => {
                fl_a = eax; fl_b = self.m.r32(ebx.wrapping_add(0x130));
                if fl_a == fl_b { pc = 0x4FB41E; continue; }
                pc = 0x4FB358;
                continue;
            }
            0x4FB358 => {
                fl_a = eax; fl_b = 0x3333;
                self.m.w32(esp.wrapping_add(0x44), (0x3333));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FB36B; continue; }
                pc = 0x4FB367;
                continue;
            }
            0x4FB367 => {
                self.m.w32(esp.wrapping_add(0x44), (eax));
                pc = 0x4FB36B;
                continue;
            }
            0x4FB36B => {
                fl_a = self.m.r32(ebx.wrapping_add(0x10)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4FB3C3; continue; }
                pc = 0x4FB371;
                continue;
            }
            0x4FB371 => {
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FB378);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x4FB378); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FB070, 0x4FB378);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FB387);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x4FB387); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FB070, 0x4FB387);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x30), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x28), (0));
                if fl_a == 0 { pc = 0x4FB3B6; continue; }
                pc = 0x4FB39A;
                continue;
            }
            0x4FB39A => {
                eax = self.m.r32(ebx);
                edi = self.m.r32(ebx.wrapping_add(4));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 8;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FB3AA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x4FB3AA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FB070, 0x4FB3AA);
                edi = self.m.r32(esp.wrapping_add(0x48));
                self.m.w32(esi, (0x664144));
                pc = 0x4FB3B8;
                continue;
            }
            0x4FB3B6 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4FB3B8;
                continue;
            }
            0x4FB3B8 => {
                self.m.w32(esp.wrapping_add(0x28), (0xFFFFFFFF));
                self.m.w32(ebx.wrapping_add(0x10), (esi));
                pc = 0x4FB3C3;
                continue;
            }
            0x4FB3C3 => {
                ecx = self.m.r32(ebx.wrapping_add(0xC));
                edx = self.m.r32(edi);
                eax = self.m.r32(ebp);
                esi = self.m.r32(ebx.wrapping_add(0x10));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FB3E2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6910(&mut r) { self.gen_bt.push(0x4FB3E2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FB070, 0x4FB3E2);
                ecx = self.m.r32(esp.wrapping_add(0x44));
                edx = self.m.r32(ebx.wrapping_add(0x18));
                eax = self.m.r32(edi);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebx.wrapping_add(0x10));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FB3F9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f64c0(&mut r) { self.gen_bt.push(0x4FB3F9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FB070, 0x4FB3F9);
                ecx = self.m.r32(ebx.wrapping_add(0x18));
                edx = self.m.r32(ebx.wrapping_add(0x10));
                ecx = ecx.wrapping_mul(0x19660D);
                esi = self.m.r32(esp.wrapping_add(0x40));
                eax = self.m.r32(esp.wrapping_add(0x4C));
                let addo = 0x3C6EF35F;
                ecx = ecx.wrapping_add(0x3C6EF35F);
                fl_a = ecx; fl_b = addo;
                self.m.w32(ebx.wrapping_add(0x18), (ecx));
                self.m.w32(ebx.wrapping_add(0x134), (edx));
                pc = 0x4FB427;
                continue;
            }
            0x4FB41E => {
                ecx = self.m.r32(ebx.wrapping_add(0xC));
                self.m.w32(ebx.wrapping_add(0x134), (ecx));
                pc = 0x4FB427;
                continue;
            }
            0x4FB427 => {
                edx = self.m.r32(ebp);
                self.m.w32(ebx.wrapping_add(0x120), (edx));
                ecx = self.m.r32(edi);
                edx = self.m.r32(esp.wrapping_add(0x38));
                self.m.w32(ebx.wrapping_add(0x11C), (edx));
                edx = self.m.r32(esp.wrapping_add(0x34));
                { let v = 0x100; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebx.wrapping_add(0x130), (eax));
                self.m.w32(ebx.wrapping_add(0x124), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x40));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx.wrapping_add(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebx.wrapping_add(0x128), (ecx));
                self.m.w32(ebx.wrapping_add(0x12C), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FB46B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d34f0(&mut r) { self.gen_bt.push(0x4FB46B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FB070, 0x4FB46B);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x4FB46E;
                continue;
            }
            0x4FB46E => {
                eax = self.m.r32(ebx.wrapping_add(0x134));
                ecx = self.m.r32(esp.wrapping_add(0x20));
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
                esp = esp.wrapping_add(0x24);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4fb490 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fb490(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FB490, 0);
        let mut pc = 0x4FB490u32;
        loop {
            match pc {
            0x4FB490 => {
                eax = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x609D8B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x420; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x18), (0));
                self.m.w32(esi.wrapping_add(0x1C), (0));
                self.m.w32(esi.wrapping_add(0x14), (0x100));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FB4CA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x4FB4CA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FB490, 0x4FB4CA);
                { let v = 0x400; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FB4D9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x4FB4D9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FB490, 0x4FB4D9);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x20), (edi));
                { let v = 0x4FDC60; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x4FDC20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(0x24);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x24), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FB4FE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1fb6(&mut r) { self.gen_bt.push(0x4FB4FE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FB490, 0x4FB4FE);
                ecx = self.m.r32(esp.wrapping_add(8));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
                esi = self.m.r32(esp);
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

    /// WA 0x4fb520 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fb520(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FB520, 0);
        let mut pc = 0x4FB520u32;
        loop {
            match pc {
            0x4FB520 => {
                eax = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x609D8B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x14));
                { let v = 0x4FDC60; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(0x24);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x1C), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FB554);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1f53(&mut r) { self.gen_bt.push(0x4FB554); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FB520, 0x4FB554);
                ecx = self.m.r32(esi.wrapping_add(0x20));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FB55D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x4FB55D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FB520, 0x4FB55D);
                ecx = self.m.r32(esp.wrapping_add(8));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                esi = self.m.r32(esp);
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

    /// WA 0x4fb580 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fb580(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FB580, 0);
        let mut pc = 0x4FB580u32;
        loop {
            match pc {
            0x4FB580 => {
                fl_a = self.m.r32(eax.wrapping_add(0x90)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4FB5B0; continue; }
                pc = 0x4FB589;
                continue;
            }
            0x4FB589 => {
                fl_a = self.m.r32(eax.wrapping_add(0x94)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4FB5B0; continue; }
                pc = 0x4FB592;
                continue;
            }
            0x4FB592 => {
                fl_a = self.m.r32(eax.wrapping_add(0xB0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4FB5B0; continue; }
                pc = 0x4FB59B;
                continue;
            }
            0x4FB59B => {
                fl_a = self.m.r32(eax.wrapping_add(0xB4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4FB5B0; continue; }
                pc = 0x4FB5A4;
                continue;
            }
            0x4FB5A4 => {
                fl_a = self.m.r32(eax.wrapping_add(0xB8)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4FB5B0; continue; }
                pc = 0x4FB5AD;
                continue;
            }
            0x4FB5AD => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FB5B0 => {
                eax = 1;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4fb5c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fb5c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FB5C0, 0);
        let mut pc = 0x4FB5C0u32;
        loop {
            match pc {
            0x4FB5C0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = esi.wrapping_add(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi, (0x664194));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FB5D2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb520(&mut r) { self.gen_bt.push(0x4FB5D2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FB5C0, 0x4FB5D2);
                fl_a = (((self.m.r8(esp.wrapping_add(8)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x4FB5E2; continue; }
                pc = 0x4FB5D9;
                continue;
            }
            0x4FB5D9 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FB5DF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x4FB5DF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FB5C0, 0x4FB5DF);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x4FB5E2;
                continue;
            }
            0x4FB5E2 => {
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

    /// WA 0x4fb5f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fb5f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FB5F0, 0);
        let mut pc = 0x4FB5F0u32;
        loop {
            match pc {
            0x4FB5F0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = edi.wrapping_add(4);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi, (0x664194));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FB600);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb490(&mut r) { self.gen_bt.push(0x4FB600); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FB5F0, 0x4FB600);
                eax = self.m.r32(esi.wrapping_add(0x10));
                self.m.w32(edi.wrapping_add(0x240), (eax));
                eax = self.m.r32(esi.wrapping_add(0xC));
                ecx = self.m.r32(esi);
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0xC), (eax));
                edx = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)));
                self.m.w32(edi.wrapping_add(0x228), (edx));
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                eax = self.m.r32(ecx.wrapping_add(4));
                self.m.w32(edi.wrapping_add(0x22C), (eax));
                ecx = self.m.r32(ecx.wrapping_add(8));
                self.m.w32(edi.wrapping_add(0x230), (ecx));
                edx = 0xC;
                let addo = edx;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(edx)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x20));
                ecx = self.m.r32(esi.wrapping_add(0x14));
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x20), (eax));
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                eax = self.m.r32(ecx);
                self.m.w32(edi.wrapping_add(0x234), (eax));
                eax = self.m.r32(ecx.wrapping_add(4));
                self.m.w32(edi.wrapping_add(0x238), (eax));
                ecx = self.m.r32(ecx.wrapping_add(8));
                self.m.w32(edi.wrapping_add(0x23C), (ecx));
                let addo = edx;
                { let v = (self.m.r32(esi.wrapping_add(0x20)).wrapping_add(edx)); self.m.w32(esi.wrapping_add(0x20), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x20)); fl_b = addo;
                self.m.w32(ebx, (0));
                eax = edi;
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

    /// WA 0x4fb680 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fb680(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FB680, 0);
        let mut pc = 0x4FB680u32;
        loop {
            match pc {
            0x4FB680 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ecx.wrapping_add(0x240));
                eax = self.m.r32(edi.wrapping_add(0x24));
                edx = self.m.r32(eax.wrapping_add(0xD778));
                fl_a = edx; fl_b = 0x1E6;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FB6B1; continue; }
                pc = 0x4FB698;
                continue;
            }
            0x4FB698 => {
                eax = 0x6666;
                self.m.w32(ecx.wrapping_add(0x234), (eax));
                self.m.w32(ecx.wrapping_add(0x238), (eax));
                self.m.w32(ecx.wrapping_add(0x23C), (eax));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FB6B1 => {
                fl_a = edx; fl_b = 0x1F0;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FB6C5; continue; }
                pc = 0x4FB6B9;
                continue;
            }
            0x4FB6B9 => {
                self.m.w32(ecx.wrapping_add(0x234), (0x6666));
                pc = 0x4FB6EF;
                continue;
            }
            0x4FB6C5 => {
                eax = (((self.m.r16(eax.wrapping_add(0xD77C)) as u32) as u16 as i16 as i32) as u32);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                esi = esi ^ edx;
                fl_a = esi; fl_b = 0;
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                fl_c = ((esi as u64) >> (32 - 16)) as u32 & 1;
                esi = esi.wrapping_shl(0x10 & 31);
                fl_a = esi; fl_b = 0;
                eax = 0x10624DD3;
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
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
                self.m.w32(ecx.wrapping_add(0x234), (eax));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x4FB6EF;
                continue;
            }
            0x4FB6EF => {
                edx = self.m.r32(edi.wrapping_add(0x528));
                eax = self.m.r32(edx.wrapping_add(0x22C));
                edx = eax.wrapping_add(eax.wrapping_mul(4)).wrapping_add(2);
                eax = 0x55555556;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = self.m.r32(ecx.wrapping_add(0x234));
                fl_a = edx; fl_b = eax;
                self.m.w32(ecx.wrapping_add(0x238), (eax));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x4FB71F; continue; }
                pc = 0x4FB71D;
                continue;
            }
            0x4FB71D => {
                eax = edx;
                pc = 0x4FB71F;
                continue;
            }
            0x4FB71F => {
                self.m.w32(ecx.wrapping_add(0x23C), (eax));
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

    /// WA 0x4fb730 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fb730(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FB730, 0);
        let mut pc = 0x4FB730u32;
        loop {
            match pc {
            0x4FB730 => {
                fl_a = eax & eax; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x10));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(4), (0));
                esi = edi.wrapping_add(0x18);
                if (fl_a as i32) >= 0 { pc = 0x4FB751; continue; }
                pc = 0x4FB749;
                continue;
            }
            0x4FB749 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FB74F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdc70(&mut r) { self.gen_bt.push(0x4FB74F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FB730, 0x4FB74F);
                pc = 0x4FB75C;
                continue;
            }
            0x4FB751 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x14);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FB75C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdd80(&mut r) { self.gen_bt.push(0x4FB75C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FB730, 0x4FB75C);
                pc = 0x4FB75C;
                continue;
            }
            0x4FB75C => {
                fl_a = ebp & ebp; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x4FB772; continue; }
                pc = 0x4FB760;
                continue;
            }
            0x4FB760 => {
                ecx = self.m.r32(ebx.wrapping_add(0x30));
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x28);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FB770);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdc70(&mut r) { self.gen_bt.push(0x4FB770); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FB730, 0x4FB770);
                pc = 0x4FB787;
                continue;
            }
            0x4FB772 => {
                eax = self.m.r32(ebx.wrapping_add(0x30));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x14);
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x28);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FB787);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdd80(&mut r) { self.gen_bt.push(0x4FB787); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FB730, 0x4FB787);
                pc = 0x4FB787;
                continue;
            }
            0x4FB787 => {
                ecx = self.m.r32(ebx.wrapping_add(0x38));
                edx = self.m.r32(edi.wrapping_add(0x240));
                eax = self.m.r32(edx.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x464));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebx.wrapping_add(0xDC), (eax));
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

    /// WA 0x4fb7b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fb7b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FB7B0, 0);
        let mut pc = 0x4FB7B0u32;
        loop {
            match pc {
            0x4FB7B0 => {
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x1C));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                let addo = 0x28;
                ebp = ebp.wrapping_add(0x28);
                fl_a = ebp; fl_b = addo;
                pc = 0x4FB7C4;
                continue;
            }
            0x4FB7C4 => {
                edx = self.m.r32(esp.wrapping_add(0x30));
                eax = 1;
                eax = eax.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = eax; fl_b = 0;
                fl_a = edx & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4FB86B; continue; }
                pc = 0x4FB7D7;
                continue;
            }
            0x4FB7D7 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                edi = 0;
                fl_a = 0; fl_b = 0;
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4FB7E0;
                continue;
            }
            0x4FB7E0 => {
                fl_a = edi; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FB7F3; continue; }
                pc = 0x4FB7E4;
                continue;
            }
            0x4FB7E4 => {
                edx = self.m.r32(ebp.wrapping_add(0xC));
                esi = self.m.r32(edx.wrapping_add(edi.wrapping_mul(4)));
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x4FB7E0; continue; }
                pc = 0x4FB7F1;
                continue;
            }
            0x4FB7F1 => {
                pc = 0x4FB7F7;
                continue;
            }
            0x4FB7F3 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x4FB86B; continue; }
                pc = 0x4FB7F7;
                continue;
            }
            0x4FB7F7 => {
                fl_a = self.m.r32(esi.wrapping_add(0x3C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x4FB849; continue; }
                pc = 0x4FB7FD;
                continue;
            }
            0x4FB7FD => {
                fl_a = esi; fl_b = self.m.r32(esp.wrapping_add(0x2C));
                if fl_a == fl_b { pc = 0x4FB849; continue; }
                pc = 0x4FB803;
                continue;
            }
            0x4FB803 => {
                ebx = self.m.r32(esi.wrapping_add(0xDC));
                eax = self.m.r32(ebx);
                eax = self.m.r32(eax.wrapping_add(4));
                ecx = esp.wrapping_add(0x24);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x20);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x28);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FB826);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FB826); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FB7B0, 0x4FB826);
                eax = self.m.r32(esp.wrapping_add(0x34));
                ecx = (((self.m.r16(esi.wrapping_add(0x8A)) as u32) as u16 as i16 as i32) as u32);
                edx = self.m.r32(ebx);
                edx = self.m.r32(edx.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (((self.m.r16(esi.wrapping_add(0x86)) as u32) as u16 as i16 as i32) as u32);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x30));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FB849);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FB849); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FB7B0, 0x4FB849);
                pc = 0x4FB849;
                continue;
            }
            0x4FB849 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4FB850;
                continue;
            }
            0x4FB850 => {
                fl_a = edi; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FB863; continue; }
                pc = 0x4FB854;
                continue;
            }
            0x4FB854 => {
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                esi = self.m.r32(ecx.wrapping_add(edi.wrapping_mul(4)));
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x4FB850; continue; }
                pc = 0x4FB861;
                continue;
            }
            0x4FB861 => {
                pc = 0x4FB7F7;
                continue;
            }
            0x4FB863 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x4FB7F7; continue; }
                pc = 0x4FB867;
                continue;
            }
            0x4FB867 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x4FB86B;
                continue;
            }
            0x4FB86B => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 0x10;
                ebp = ebp.wrapping_add(0x10);
                fl_a = ebp; fl_b = addo;
                fl_a = ecx; fl_b = 0x20;
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FB7C4; continue; }
                pc = 0x4FB87E;
                continue;
            }
            0x4FB87E => {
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
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4fb890 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fb890(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FB890, 0);
        let mut pc = 0x4FB890u32;
        loop {
            match pc {
            0x4FB890 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x10));
                eax = self.m.r32(ebx.wrapping_add(0x240));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x464));
                self.m.w32(esp.wrapping_add(8), (ebp));
                if fl_a != fl_b { pc = 0x4FB8BB; continue; }
                pc = 0x4FB8B1;
                continue;
            }
            0x4FB8B1 => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FB8BB => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                let addo = 0x28;
                ebx = ebx.wrapping_add(0x28);
                fl_a = ebx; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x4FB8D0;
                continue;
            }
            0x4FB8D0 => {
                eax = self.m.r32(esp.wrapping_add(0x28));
                edx = 1;
                edx = edx.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = edx; fl_b = 0;
                fl_a = eax & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x4FB96C; continue; }
                pc = 0x4FB8E3;
                continue;
            }
            0x4FB8E3 => {
                eax = self.m.r32(ebx.wrapping_add(8));
                edi = 0;
                fl_a = 0; fl_b = 0;
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4FB8F0;
                continue;
            }
            0x4FB8F0 => {
                fl_a = edi; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FB903; continue; }
                pc = 0x4FB8F4;
                continue;
            }
            0x4FB8F4 => {
                edx = self.m.r32(ebx.wrapping_add(0xC));
                esi = self.m.r32(edx.wrapping_add(edi.wrapping_mul(4)));
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x4FB8F0; continue; }
                pc = 0x4FB901;
                continue;
            }
            0x4FB901 => {
                pc = 0x4FB907;
                continue;
            }
            0x4FB903 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x4FB96C; continue; }
                pc = 0x4FB907;
                continue;
            }
            0x4FB907 => {
                fl_a = self.m.r32(esi.wrapping_add(0x3C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x4FB94C; continue; }
                pc = 0x4FB90D;
                continue;
            }
            0x4FB90D => {
                ecx = self.m.r32(esi.wrapping_add(0x88));
                eax = self.m.r32(esi.wrapping_add(0x84));
                edx = self.m.r32(esi.wrapping_add(0xDC));
                ebp = self.m.r32(ebp);
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x24));
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x2C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                eax = ebp;
                ebp = self.m.r32(esp.wrapping_add(0x20));
                edx = self.m.r32(eax.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FB948);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FB948); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FB890, 0x4FB948);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x4FB98B; continue; }
                pc = 0x4FB94C;
                continue;
            }
            0x4FB94C => {
                eax = self.m.r32(ebx.wrapping_add(8));
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4FB951;
                continue;
            }
            0x4FB951 => {
                fl_a = edi; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FB964; continue; }
                pc = 0x4FB955;
                continue;
            }
            0x4FB955 => {
                ecx = self.m.r32(ebx.wrapping_add(0xC));
                esi = self.m.r32(ecx.wrapping_add(edi.wrapping_mul(4)));
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x4FB951; continue; }
                pc = 0x4FB962;
                continue;
            }
            0x4FB962 => {
                pc = 0x4FB907;
                continue;
            }
            0x4FB964 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x4FB907; continue; }
                pc = 0x4FB968;
                continue;
            }
            0x4FB968 => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x4FB96C;
                continue;
            }
            0x4FB96C => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 0x10;
                ebx = ebx.wrapping_add(0x10);
                fl_a = ebx; fl_b = addo;
                fl_a = ecx; fl_b = 0x20;
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FB8D0; continue; }
                pc = 0x4FB97F;
                continue;
            }
            0x4FB97F => {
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
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FB98B => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4fb9a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fb9a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FB9A0, 0);
        let mut pc = 0x4FB9A0u32;
        loop {
            match pc {
            0x4FB9A0 => {
                ecx = self.m.r32(eax.wrapping_add(0x34));
                edx = self.m.r32(eax.wrapping_add(0xDC));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x10));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FB9C0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb9d0(&mut r) { self.gen_bt.push(0x4FB9C0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FB9A0, 0x4FB9C0);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4fb9d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fb9d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FB9D0, 0);
        let mut pc = 0x4FB9D0u32;
        loop {
            match pc {
            0x4FB9D0 => {
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x18));
                eax = self.m.r32(ebx.wrapping_add(0x240));
                eax = self.m.r32(eax.wrapping_add(0x24));
                let addo = 0xD924;
                eax = eax.wrapping_add(0xD924);
                fl_a = eax; fl_b = addo;
                fl_a = (((self.m.r8(eax.wrapping_add(0x38)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x14), (eax));
                self.m.w32(esp.wrapping_add(0xC), (0xFFFFFFFF));
                if fl_a != fl_b { pc = 0x4FB9FF; continue; }
                pc = 0x4FB9F9;
                continue;
            }
            0x4FB9F9 => {
                fl_a = (((self.m.r8(eax.wrapping_add(0x39)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x4FBA3C; continue; }
                pc = 0x4FB9FF;
                continue;
            }
            0x4FB9FF => {
                esi = self.m.r32(esp.wrapping_add(0x20));
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x48));
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FBA0C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FBA0C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FB9D0, 0x4FBA0C);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4FBA25; continue; }
                pc = 0x4FBA10;
                continue;
            }
            0x4FBA10 => {
                ecx = self.m.r32(ebx.wrapping_add(0x240));
                eax = eax.wrapping_mul(0x51C);
                eax = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x462C));
                pc = 0x4FBA28;
                continue;
            }
            0x4FBA25 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x4FBA28;
                continue;
            }
            0x4FBA28 => {
                edx = self.m.r32(esi.wrapping_add(0x30));
                fl_a = edx; fl_b = 2;
                edx = edx.wrapping_sub(2);
                fl_a = edx; fl_b = 5;
                self.m.w32(esp.wrapping_add(0xC), (eax));
                self.m.w8(esp.wrapping_add(0xB), ((fl_a <= fl_b) as u32) as u8);
                pc = 0x4FBA40;
                continue;
            }
            0x4FBA3C => {
                esi = self.m.r32(esp.wrapping_add(0x20));
                pc = 0x4FBA40;
                continue;
            }
            0x4FBA40 => {
                fl_a = self.m.r32(esp.wrapping_add(0x30)); fl_b = 0;
                if fl_a != fl_b { pc = 0x4FBA51; continue; }
                pc = 0x4FBA47;
                continue;
            }
            0x4FBA47 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x1C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FBA51 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FBA59);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fbc30(&mut r) { self.gen_bt.push(0x4FBA59); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FB9D0, 0x4FBA59);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x4FBA60;
                continue;
            }
            0x4FBA60 => {
                edx = self.m.r32(esp.wrapping_add(0x38));
                eax = 1;
                eax = eax.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = eax; fl_b = 0;
                fl_a = edx & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4FBBF9; continue; }
                pc = 0x4FBA73;
                continue;
            }
            0x4FBA73 => {
                eax = ecx;
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                edi = eax.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x28);
                eax = self.m.r32(edi.wrapping_add(8));
                esi = 0;
                fl_a = 0; fl_b = 0;
                ebp = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4FBA83;
                continue;
            }
            0x4FBA83 => {
                fl_a = esi; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FBA96; continue; }
                pc = 0x4FBA87;
                continue;
            }
            0x4FBA87 => {
                edx = self.m.r32(edi.wrapping_add(0xC));
                ebp = self.m.r32(edx.wrapping_add(esi.wrapping_mul(4)));
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x4FBA83; continue; }
                pc = 0x4FBA94;
                continue;
            }
            0x4FBA94 => {
                pc = 0x4FBAA0;
                continue;
            }
            0x4FBA96 => {
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x4FBBF9; continue; }
                pc = 0x4FBA9E;
                continue;
            }
            0x4FBA9E => {
                pc = 0x4FBAA0;
                continue;
            }
            0x4FBAA0 => {
                fl_a = ebp; fl_b = self.m.r32(esp.wrapping_add(0x28));
                if fl_a == fl_b { pc = 0x4FBBD2; continue; }
                pc = 0x4FBAAA;
                continue;
            }
            0x4FBAAA => {
                fl_a = self.m.r32(ebp.wrapping_add(0x3C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x4FBBD2; continue; }
                pc = 0x4FBAB4;
                continue;
            }
            0x4FBAB4 => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0xD8)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x4FBBD2; continue; }
                pc = 0x4FBAC1;
                continue;
            }
            0x4FBAC1 => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 0;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FBB26; continue; }
                pc = 0x4FBAC8;
                continue;
            }
            0x4FBAC8 => {
                eax = self.m.r32(ebp);
                edx = self.m.r32(eax.wrapping_add(0x48));
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FBAD2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FBAD2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FB9D0, 0x4FBAD2);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4FBB26; continue; }
                pc = 0x4FBAD6;
                continue;
            }
            0x4FBAD6 => {
                ecx = self.m.r32(ebx.wrapping_add(0x240));
                eax = eax.wrapping_mul(0x51C);
                edx = self.m.r32(esp.wrapping_add(0x14));
                fl_a = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x462C)); fl_b = edx;
                if fl_a != fl_b { pc = 0x4FBAF8; continue; }
                pc = 0x4FBAEF;
                continue;
            }
            0x4FBAEF => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                ecx = (ecx & !0xFF) | (((self.m.r8(eax.wrapping_add(0x38)) as u32)) & 0xFF);
                pc = 0x4FBAFF;
                continue;
            }
            0x4FBAF8 => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                ecx = (ecx & !0xFF) | (((self.m.r8(ecx.wrapping_add(0x39)) as u32)) & 0xFF);
                pc = 0x4FBAFF;
                continue;
            }
            0x4FBAFF => {
                fl_a = (((self.m.r8(esp.wrapping_add(0x13)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x4FBB16; continue; }
                pc = 0x4FBB06;
                continue;
            }
            0x4FBB06 => {
                edx = self.m.r32(ebp.wrapping_add(0x30));
                fl_a = edx; fl_b = 2;
                edx = edx.wrapping_sub(2);
                fl_a = edx; fl_b = 5;
                eax = 1;
                if fl_a <= fl_b { pc = 0x4FBB1B; continue; }
                pc = 0x4FBB16;
                continue;
            }
            0x4FBB16 => {
                eax = 2;
                pc = 0x4FBB1B;
                continue;
            }
            0x4FBB1B => {
                ecx = (ecx & 0xFF);
                fl_a = ecx; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FBBD2; continue; }
                pc = 0x4FBB26;
                continue;
            }
            0x4FBB26 => {
                ecx = self.m.r32(ebx.wrapping_add(0x240));
                eax = self.m.r32(ecx.wrapping_add(0x24));
                edx = (edx & !0xFF) | (((self.m.r8(eax.wrapping_add(0xD972)) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x4FBB90; continue; }
                pc = 0x4FBB39;
                continue;
            }
            0x4FBB39 => {
                fl_a = (((self.m.r8(eax.wrapping_add(0xD94B)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x4FBB4B; continue; }
                pc = 0x4FBB42;
                continue;
            }
            0x4FBB42 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x777C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x4FBB90; continue; }
                pc = 0x4FBB4B;
                continue;
            }
            0x4FBB4B => {
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = 1;
                if fl_a != fl_b { pc = 0x4FBB90; continue; }
                pc = 0x4FBB52;
                continue;
            }
            0x4FBB52 => {
                eax = self.m.r32(esp.wrapping_add(0x28));
                fl_a = self.m.r32(eax.wrapping_add(0x20)); fl_b = 0x12;
                if fl_a != fl_b { pc = 0x4FBB90; continue; }
                pc = 0x4FBB5C;
                continue;
            }
            0x4FBB5C => {
                eax = self.m.r32(esp.wrapping_add(0x30));
                eax = eax & 0xFFFF0000;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x110000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FBB90; continue; }
                pc = 0x4FBB6C;
                continue;
            }
            0x4FBB6C => {
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = ((1) & 0xFF);
                if fl_a > fl_b { pc = 0x4FBC15; continue; }
                pc = 0x4FBB75;
                continue;
            }
            0x4FBB75 => {
                edx = self.m.r32(esp.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x77C0));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                let addo = 8;
                eax = eax.wrapping_add(8);
                fl_a = eax; fl_b = addo;
                fl_a = edx; fl_b = eax;
                if fl_a < fl_b { pc = 0x4FBC15; continue; }
                pc = 0x4FBB90;
                continue;
            }
            0x4FBB90 => {
                ecx = self.m.r32(ebp.wrapping_add(0x88));
                eax = self.m.r32(ebp.wrapping_add(0x84));
                edx = self.m.r32(ebp.wrapping_add(0xDC));
                ebx = self.m.r32(esp.wrapping_add(0x34));
                ebx = self.m.r32(ebx);
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x34));
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebx.wrapping_add(0x10));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x38));
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x44));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FBBCA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FBBCA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FB9D0, 0x4FBBCA);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x4FBC15; continue; }
                pc = 0x4FBBCE;
                continue;
            }
            0x4FBBCE => {
                ebx = self.m.r32(esp.wrapping_add(0x24));
                pc = 0x4FBBD2;
                continue;
            }
            0x4FBBD2 => {
                eax = self.m.r32(edi.wrapping_add(8));
                ebp = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4FBBD7;
                continue;
            }
            0x4FBBD7 => {
                fl_a = esi; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FBBED; continue; }
                pc = 0x4FBBDB;
                continue;
            }
            0x4FBBDB => {
                ecx = self.m.r32(edi.wrapping_add(0xC));
                ebp = self.m.r32(ecx.wrapping_add(esi.wrapping_mul(4)));
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x4FBBD7; continue; }
                pc = 0x4FBBE8;
                continue;
            }
            0x4FBBE8 => {
                pc = 0x4FBAA0;
                continue;
            }
            0x4FBBED => {
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a != 0 { pc = 0x4FBAA0; continue; }
                pc = 0x4FBBF5;
                continue;
            }
            0x4FBBF5 => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x4FBBF9;
                continue;
            }
            0x4FBBF9 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 0x20;
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FBA60; continue; }
                pc = 0x4FBC09;
                continue;
            }
            0x4FBC09 => {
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
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x1C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FBC15 => {
                eax = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x1C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4fbc30 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fbc30(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FBC30, 0);
        let mut pc = 0x4FBC30u32;
        loop {
            match pc {
            0x4FBC30 => {
                fl_a = esi; fl_b = self.m.r32(edi.wrapping_add(4));
                if fl_a != fl_b { pc = 0x4FBC5B; continue; }
                pc = 0x4FBC35;
                continue;
            }
            0x4FBC35 => {
                eax = self.m.r32(esi.wrapping_add(0x84));
                fl_a = eax; fl_b = self.m.r32(edi.wrapping_add(0x10));
                if fl_a != fl_b { pc = 0x4FBC5B; continue; }
                pc = 0x4FBC40;
                continue;
            }
            0x4FBC40 => {
                ecx = self.m.r32(esi.wrapping_add(0x88));
                fl_a = ecx; fl_b = self.m.r32(edi.wrapping_add(0x14));
                if fl_a != fl_b { pc = 0x4FBC5B; continue; }
                pc = 0x4FBC4B;
                continue;
            }
            0x4FBC4B => {
                edx = self.m.r32(esi.wrapping_add(0x38));
                fl_a = edx; fl_b = self.m.r32(edi.wrapping_add(8));
                if fl_a != fl_b { pc = 0x4FBC5B; continue; }
                pc = 0x4FBC53;
                continue;
            }
            0x4FBC53 => {
                eax = self.m.r32(esi.wrapping_add(0x34));
                fl_a = eax; fl_b = self.m.r32(edi.wrapping_add(0xC));
                if fl_a == fl_b { pc = 0x4FBC9C; continue; }
                pc = 0x4FBC5B;
                continue;
            }
            0x4FBC5B => {
                ecx = self.m.r32(esi.wrapping_add(0x34));
                edx = self.m.r32(esi.wrapping_add(0xDC));
                eax = self.m.r32(esi.wrapping_add(0x88));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x84));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FBC7B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fbca0(&mut r) { self.gen_bt.push(0x4FBC7B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FBC30, 0x4FBC7B);
                self.m.w32(edi.wrapping_add(4), (esi));
                edx = self.m.r32(esi.wrapping_add(0x84));
                self.m.w32(edi.wrapping_add(0x10), (edx));
                eax = self.m.r32(esi.wrapping_add(0x88));
                self.m.w32(edi.wrapping_add(0x14), (eax));
                ecx = self.m.r32(esi.wrapping_add(0x38));
                self.m.w32(edi.wrapping_add(8), (ecx));
                edx = self.m.r32(esi.wrapping_add(0x34));
                self.m.w32(edi.wrapping_add(0xC), (edx));
                pc = 0x4FBC9C;
                continue;
            }
            0x4FBC9C => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4fbca0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fbca0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FBCA0, 0);
        let mut pc = 0x4FBCA0u32;
        loop {
            match pc {
            0x4FBCA0 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                fl_a = self.m.r32(esp.wrapping_add(0x20)); fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x20));
                if fl_a == fl_b { pc = 0x4FBDB8; continue; }
                pc = 0x4FBCB3;
                continue;
            }
            0x4FBCB3 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x14));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                let addo = 0x28;
                ebp = ebp.wrapping_add(0x28);
                fl_a = ebp; fl_b = addo;
                pc = 0x4FBCC3;
                continue;
            }
            0x4FBCC3 => {
                edx = self.m.r32(esp.wrapping_add(0x30));
                eax = 1;
                eax = eax.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = eax; fl_b = 0;
                fl_a = edx & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4FBDA2; continue; }
                pc = 0x4FBCD6;
                continue;
            }
            0x4FBCD6 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                edi = 0;
                fl_a = 0; fl_b = 0;
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4FBCE0;
                continue;
            }
            0x4FBCE0 => {
                fl_a = edi; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FBCF3; continue; }
                pc = 0x4FBCE4;
                continue;
            }
            0x4FBCE4 => {
                edx = self.m.r32(ebp.wrapping_add(0xC));
                esi = self.m.r32(edx.wrapping_add(edi.wrapping_mul(4)));
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x4FBCE0; continue; }
                pc = 0x4FBCF1;
                continue;
            }
            0x4FBCF1 => {
                pc = 0x4FBD00;
                continue;
            }
            0x4FBCF3 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x4FBDA2; continue; }
                pc = 0x4FBCFB;
                continue;
            }
            0x4FBCFB => {
                pc = 0x4FBD00;
                continue;
            }
            0x4FBD00 => {
                fl_a = esi; fl_b = self.m.r32(esp.wrapping_add(0x20));
                self.m.w8(esi.wrapping_add(0xD8), (0) as u8);
                if fl_a == fl_b { pc = 0x4FBD77; continue; }
                pc = 0x4FBD0D;
                continue;
            }
            0x4FBD0D => {
                fl_a = self.m.r32(esi.wrapping_add(0x3C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x4FBD77; continue; }
                pc = 0x4FBD13;
                continue;
            }
            0x4FBD13 => {
                ecx = self.m.r32(esi.wrapping_add(0x88));
                eax = self.m.r32(esi.wrapping_add(0x84));
                edx = self.m.r32(esi.wrapping_add(0xDC));
                ebx = self.m.r32(ebx);
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x28));
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x30));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                eax = ebx;
                ebx = self.m.r32(esp.wrapping_add(0x3C));
                edx = self.m.r32(eax.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FBD4D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4FBD4D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FBCA0, 0x4FBD4D);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x4FBD77; continue; }
                pc = 0x4FBD51;
                continue;
            }
            0x4FBD51 => {
                eax = 1;
                fl_a = self.m.r32(esi.wrapping_add(0x30)); fl_b = eax;
                if fl_a != fl_b { pc = 0x4FBD71; continue; }
                pc = 0x4FBD5B;
                continue;
            }
            0x4FBD5B => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                edx = self.m.r32(ecx.wrapping_add(0x240));
                ecx = self.m.r32(edx.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD974)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x4FBD77; continue; }
                pc = 0x4FBD71;
                continue;
            }
            0x4FBD71 => {
                self.m.w8(esi.wrapping_add(0xD8), ((eax & 0xFF)) as u8);
                pc = 0x4FBD77;
                continue;
            }
            0x4FBD77 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x4FBD80;
                continue;
            }
            0x4FBD80 => {
                fl_a = edi; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FBD96; continue; }
                pc = 0x4FBD84;
                continue;
            }
            0x4FBD84 => {
                edx = self.m.r32(ebp.wrapping_add(0xC));
                esi = self.m.r32(edx.wrapping_add(edi.wrapping_mul(4)));
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x4FBD80; continue; }
                pc = 0x4FBD91;
                continue;
            }
            0x4FBD91 => {
                pc = 0x4FBD00;
                continue;
            }
            0x4FBD96 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x4FBD00; continue; }
                pc = 0x4FBD9E;
                continue;
            }
            0x4FBD9E => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x4FBDA2;
                continue;
            }
            0x4FBDA2 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 0x10;
                ebp = ebp.wrapping_add(0x10);
                fl_a = ebp; fl_b = addo;
                fl_a = ecx; fl_b = 0x20;
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FBCC3; continue; }
                pc = 0x4FBDB5;
                continue;
            }
            0x4FBDB5 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x4FBDB8;
                continue;
            }
            0x4FBDB8 => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x1C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x4fbdc0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_4fbdc0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x4FBDC0, 0);
        let mut pc = 0x4FBDC0u32;
        loop {
            match pc {
            0x4FBDC0 => {
                fl_a = esp; fl_b = 0x2C;
                esp = esp.wrapping_sub(0x2C);
                eax = self.m.r32(esp.wrapping_add(0x38));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(eax);
                eax = self.m.r32(esi.wrapping_add(0x90));
                { let p = (eax as i32 as i64) * (ebp as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ebx = eax;
                eax = self.m.r32(esi.wrapping_add(0x94));
                ebx = (ebx >> 16) | (edx.wrapping_shl(16));
                fl_a = ebx; fl_b = 0;
                ecx = self.m.r32(esi.wrapping_add(0x84));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ebp as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(esp.wrapping_add(0x38));
                edx = self.m.r32(edx.wrapping_add(0x240));
                edx = self.m.r32(edx.wrapping_add(0x24));
                ebp = self.m.r32(edx.wrapping_add(0xD778));
                fl_a = ebp; fl_b = 0x3C;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esi.wrapping_add(0x88));
                self.m.w32(esp.wrapping_add(0x2C), (ecx));
                self.m.w32(esp.wrapping_add(0x28), (edi));
                self.m.w32(esp.wrapping_add(0x20), (ecx));
                self.m.w32(esp.wrapping_add(0x24), (edi));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FBE86; continue; }
                pc = 0x4FBE20;
                continue;
            }
            0x4FBE20 => {
                fl_a = ecx & ecx; fl_b = 0;
                edx = ebx.wrapping_add(ecx.wrapping_mul(1));
                if (fl_a as i32) >= 0 { pc = 0x4FBE3B; continue; }
                pc = 0x4FBE27;
                continue;
            }
            0x4FBE27 => {
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x4FBE39; continue; }
                pc = 0x4FBE2B;
                continue;
            }
            0x4FBE2B => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x4FBE39; continue; }
                pc = 0x4FBE2F;
                continue;
            }
            0x4FBE2F => {
                self.m.w32(esp.wrapping_add(0xC), (0x80000000));
                pc = 0x4FBE51;
                continue;
            }
            0x4FBE39 => {
                fl_a = ecx & ecx; fl_b = 0;
                pc = 0x4FBE3B;
                continue;
            }
            0x4FBE3B => {
                if (fl_a as i32) <= 0 { pc = 0x4FBE4D; continue; }
                pc = 0x4FBE3D;
                continue;
            }
            0x4FBE3D => {
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x4FBE4D; continue; }
                pc = 0x4FBE41;
                continue;
            }
            0x4FBE41 => {
                fl_a = edx & edx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0xC), (0x7FFFFFFF));
                if (fl_a as i32) < 0 { pc = 0x4FBE51; continue; }
                pc = 0x4FBE4D;
                continue;
            }
            0x4FBE4D => {
                self.m.w32(esp.wrapping_add(0xC), (edx));
                pc = 0x4FBE51;
                continue;
            }
            0x4FBE51 => {
                fl_a = edi & edi; fl_b = 0;
                edx = eax.wrapping_add(edi.wrapping_mul(1));
                if (fl_a as i32) >= 0 { pc = 0x4FBE6C; continue; }
                pc = 0x4FBE58;
                continue;
            }
            0x4FBE58 => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x4FBE6A; continue; }
                pc = 0x4FBE5C;
                continue;
            }
            0x4FBE5C => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x4FBE6A; continue; }
                pc = 0x4FBE60;
                continue;
            }
            0x4FBE60 => {
                self.m.w32(esp.wrapping_add(0x10), (0x80000000));
                pc = 0x4FBE92;
                continue;
            }
            0x4FBE6A => {
                fl_a = edi & edi; fl_b = 0;
                pc = 0x4FBE6C;
                continue;
            }
            0x4FBE6C => {
                if (fl_a as i32) <= 0 { pc = 0x4FBE80; continue; }
                pc = 0x4FBE6E;
                continue;
            }
            0x4FBE6E => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x4FBE80; continue; }
                pc = 0x4FBE72;
                continue;
            }
            0x4FBE72 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x4FBE80; continue; }
                pc = 0x4FBE76;
                continue;
            }
            0x4FBE76 => {
                self.m.w32(esp.wrapping_add(0x10), (0x7FFFFFFF));
                pc = 0x4FBE92;
                continue;
            }
            0x4FBE80 => {
                self.m.w32(esp.wrapping_add(0x10), (edx));
                pc = 0x4FBE92;
                continue;
            }
            0x4FBE86 => {
                let addo = ecx;
                ebx = ebx.wrapping_add(ecx);
                fl_a = ebx; fl_b = addo;
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                pc = 0x4FBE92;
                continue;
            }
            0x4FBE92 => {
                fl_a = ebp; fl_b = 8;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FBEC4; continue; }
                pc = 0x4FBE97;
                continue;
            }
            0x4FBE97 => {
                fl_a = self.m.r32(esi.wrapping_add(0xB0)); fl_b = 0;
                if fl_a == fl_b { pc = 0x4FBEC4; continue; }
                pc = 0x4FBEA0;
                continue;
            }
            0x4FBEA0 => {
                fl_a = ebp; fl_b = 0x23;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FBEAF; continue; }
                pc = 0x4FBEA5;
                continue;
            }
            0x4FBEA5 => {
                fl_a = self.m.r32(esi.wrapping_add(0x30)); fl_b = 0xC;
                if fl_a == fl_b { pc = 0x4FC259; continue; }
                pc = 0x4FBEAF;
                continue;
            }
            0x4FBEAF => {
                eax = self.m.r32(esi.wrapping_add(0x38));
                fl_a = eax; fl_b = 5;
                if fl_a == fl_b { pc = 0x4FC259; continue; }
                pc = 0x4FBEBB;
                continue;
            }
            0x4FBEBB => {
                fl_a = eax; fl_b = 9;
                if fl_a == fl_b { pc = 0x4FC259; continue; }
                pc = 0x4FBEC4;
                continue;
            }
            0x4FBEC4 => {
                eax = self.m.r32(esp.wrapping_add(0xC));
                eax = eax ^ ecx;
                fl_a = eax; fl_b = 0;
                fl_a = eax & 0xFFFF0000; fl_b = 0;
                if fl_a != 0 { pc = 0x4FBEE3; continue; }
                pc = 0x4FBED1;
                continue;
            }
            0x4FBED1 => {
                edx = self.m.r32(esp.wrapping_add(0x10));
                edx = edx ^ edi;
                fl_a = edx; fl_b = 0;
                fl_a = edx & 0xFFFF0000; fl_b = 0;
                if fl_a == 0 { pc = 0x4FC259; continue; }
                pc = 0x4FBEE3;
                continue;
            }
            0x4FBEE3 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                self.m.w32(esp.wrapping_add(0x30), (eax));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebx = eax;
                eax = self.m.r32(esp.wrapping_add(0xC));
                ebx = ebx ^ edx;
                fl_a = ebx; fl_b = 0;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_a = ebx; fl_b = edx;
                ebx = ebx.wrapping_sub(edx);
                self.m.w32(esp.wrapping_add(0x34), (eax));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebp = eax;
                ebp = ebp ^ edx;
                fl_a = ebp; fl_b = 0;
                fl_a = ebp; fl_b = edx;
                ebp = ebp.wrapping_sub(edx);
                fl_a = ebp; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x1C), (0));
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                self.m.w32(esp.wrapping_add(0x14), (edi));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FC0CB; continue; }
                pc = 0x4FBF1D;
                continue;
            }
            0x4FBF1D => {
                ebx = self.m.r32(esp.wrapping_add(0xC));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0xC));
                eax = (eax & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                eax = eax & 0x20000;
                fl_a = eax; fl_b = 0;
                let addo = 0xFFFF0000;
                eax = eax.wrapping_add(0xFFFF0000);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x24), (eax));
                if fl_a == fl_b { pc = 0x4FC1B5; continue; }
                pc = 0x4FBF43;
                continue;
            }
            0x4FBF43 => {
                ecx = self.m.r32(esp.wrapping_add(0x20));
                eax = ebx;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FBF6A; continue; }
                pc = 0x4FBF57;
                continue;
            }
            0x4FBF57 => {
                edx = self.m.r32(esp.wrapping_add(0x24));
                ebx = ecx.wrapping_add(edx.wrapping_mul(1));
                ebx = ebx & 0xFFFF0000;
                fl_a = ebx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x20), (ebx));
                pc = 0x4FBF6E;
                continue;
            }
            0x4FBF6A => {
                self.m.w32(esp.wrapping_add(0x20), (ebx));
                pc = 0x4FBF6E;
                continue;
            }
            0x4FBF6E => {
                eax = self.m.r32(esi.wrapping_add(0x34));
                ecx = self.m.r32(esi.wrapping_add(0xDC));
                edx = self.m.r32(esp.wrapping_add(0x3C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FBF86);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb9d0(&mut r) { self.gen_bt.push(0x4FBF86); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FBDC0, 0x4FBF86);
                edi = eax;
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x4FC008; continue; }
                pc = 0x4FBF8C;
                continue;
            }
            0x4FBF8C => {
                eax = self.m.r32(esp.wrapping_add(0xC));
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                ecx = ebp;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x20), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FBFA6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x4FBFA6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FBDC0, 0x4FBFA6);
                ecx = eax;
                eax = self.m.r32(esp.wrapping_add(0x30));
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                edi = eax;
                let addo = self.m.r32(esp.wrapping_add(0x28));
                edi = edi.wrapping_add(self.m.r32(esp.wrapping_add(0x28)));
                fl_a = edi; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = edi;
                edx = edx ^ self.m.r32(esp.wrapping_add(0x14));
                fl_a = edx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                fl_a = edx & 0xFFFF0000; fl_b = 0;
                if fl_a == 0 { pc = 0x4FBFEB; continue; }
                pc = 0x4FBFCD;
                continue;
            }
            0x4FBFCD => {
                eax = self.m.r32(esi.wrapping_add(0x34));
                ecx = self.m.r32(esi.wrapping_add(0xDC));
                edx = self.m.r32(esp.wrapping_add(0x3C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FBFE5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb9d0(&mut r) { self.gen_bt.push(0x4FBFE5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FBDC0, 0x4FBFE5);
                ecx = eax;
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x4FC069; continue; }
                pc = 0x4FBFEB;
                continue;
            }
            0x4FBFEB => {
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0xC));
                ebx = self.m.r32(esp.wrapping_add(0xC));
                self.m.w32(esp.wrapping_add(0x14), (edi));
                if fl_a != fl_b { pc = 0x4FBF43; continue; }
                pc = 0x4FBFFD;
                continue;
            }
            0x4FBFFD => {
                self.m.w32(esi.wrapping_add(0x84), (ebx));
                pc = 0x4FC263;
                continue;
            }
            0x4FC008 => {
                fl_a = self.m.r32(esp.wrapping_add(0x24)); fl_b = 0;
                ebx = self.m.r32(esp.wrapping_add(0x18));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FC025; continue; }
                pc = 0x4FC013;
                continue;
            }
            0x4FC013 => {
                eax = self.m.r32(esp.wrapping_add(0x40));
                self.m.w32(eax, (4));
                ebx = ebx & 0xFFFF0000;
                fl_a = ebx; fl_b = 0;
                pc = 0x4FC035;
                continue;
            }
            0x4FC025 => {
                ecx = self.m.r32(esp.wrapping_add(0x40));
                self.m.w32(ecx, (2));
                ebx = ebx | 0xFFFF;
                fl_a = ebx; fl_b = 0;
                pc = 0x4FC035;
                continue;
            }
            0x4FC035 => {
                ebp = self.m.r32(esp.wrapping_add(0x44));
                ecx = self.m.r32(ebp);
                eax = ecx;
                { let p = (eax as i32 as i64) * (self.m.r32(esp.wrapping_add(0x1C)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(esp.wrapping_add(0x14));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                self.m.w32(ebp, (ecx));
                self.m.w32(esi.wrapping_add(0x84), (ebx));
                self.m.w32(esi.wrapping_add(0x88), (edx));
                eax = edi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x2C;
                esp = esp.wrapping_add(0x2C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FC069 => {
                eax = self.m.r32(esp.wrapping_add(0x28));
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = eax;
                ebp = self.m.r32(esp.wrapping_add(0x14));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FC089; continue; }
                pc = 0x4FC077;
                continue;
            }
            0x4FC077 => {
                edx = self.m.r32(esp.wrapping_add(0x40));
                self.m.w32(edx, (1));
                ebp = ebp & 0xFFFF0000;
                fl_a = ebp; fl_b = 0;
                pc = 0x4FC099;
                continue;
            }
            0x4FC089 => {
                eax = self.m.r32(esp.wrapping_add(0x40));
                self.m.w32(eax, (3));
                ebp = ebp | 0xFFFF;
                fl_a = ebp; fl_b = 0;
                pc = 0x4FC099;
                continue;
            }
            0x4FC099 => {
                edx = self.m.r32(esp.wrapping_add(0x44));
                edi = self.m.r32(edx);
                eax = edi;
                { let p = (eax as i32 as i64) * (self.m.r32(esp.wrapping_add(0x1C)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = edi; fl_b = eax;
                edi = edi.wrapping_sub(eax);
                eax = self.m.r32(esp.wrapping_add(0x44));
                self.m.w32(eax, (edi));
                self.m.w32(esi.wrapping_add(0x84), (ebx));
                self.m.w32(esi.wrapping_add(0x88), (ebp));
                eax = ecx;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x2C;
                esp = esp.wrapping_add(0x2C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FC0CB => {
                eax = self.m.r32(esp.wrapping_add(0x28));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x10));
                edi = ecx;
                edx = (edx & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                edx = edx & 0x20000;
                fl_a = edx; fl_b = 0;
                let addo = 0xFFFF0000;
                edx = edx.wrapping_add(0xFFFF0000);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(esp.wrapping_add(0x20), (edx));
                if fl_a == fl_b { pc = 0x4FC1B1; continue; }
                pc = 0x4FC0F7;
                continue;
            }
            0x4FC0F7 => {
                ebp = self.m.r32(esp.wrapping_add(0x10));
                ecx = self.m.r32(esp.wrapping_add(0x24));
                eax = ebp;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x4FC122; continue; }
                pc = 0x4FC10F;
                continue;
            }
            0x4FC10F => {
                edx = self.m.r32(esp.wrapping_add(0x20));
                ebp = ecx.wrapping_add(edx.wrapping_mul(1));
                ebp = ebp & 0xFFFF0000;
                fl_a = ebp; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x24), (ebp));
                pc = 0x4FC126;
                continue;
            }
            0x4FC122 => {
                self.m.w32(esp.wrapping_add(0x24), (ebp));
                pc = 0x4FC126;
                continue;
            }
            0x4FC126 => {
                eax = self.m.r32(esi.wrapping_add(0x34));
                ecx = self.m.r32(esi.wrapping_add(0xDC));
                edx = self.m.r32(esp.wrapping_add(0x3C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FC13E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb9d0(&mut r) { self.gen_bt.push(0x4FC13E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FBDC0, 0x4FC13E);
                edi = eax;
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x4FC1C0; continue; }
                pc = 0x4FC144;
                continue;
            }
            0x4FC144 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                ecx = ebx;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x1C), (ebp));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FC15E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x4FC15E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FBDC0, 0x4FC15E);
                ecx = eax;
                eax = self.m.r32(esp.wrapping_add(0x34));
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                edi = eax;
                let addo = self.m.r32(esp.wrapping_add(0x2C));
                edi = edi.wrapping_add(self.m.r32(esp.wrapping_add(0x2C)));
                fl_a = edi; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = edi;
                edx = edx ^ self.m.r32(esp.wrapping_add(0x18));
                fl_a = edx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                fl_a = edx & 0xFFFF0000; fl_b = 0;
                if fl_a == 0 { pc = 0x4FC1A3; continue; }
                pc = 0x4FC185;
                continue;
            }
            0x4FC185 => {
                eax = self.m.r32(esi.wrapping_add(0x34));
                ecx = self.m.r32(esi.wrapping_add(0xDC));
                edx = self.m.r32(esp.wrapping_add(0x3C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4FC19D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb9d0(&mut r) { self.gen_bt.push(0x4FC19D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x4FBDC0, 0x4FC19D);
                ecx = eax;
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x4FC221; continue; }
                pc = 0x4FC1A3;
                continue;
            }
            0x4FC1A3 => {
                fl_a = ebp; fl_b = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(esp.wrapping_add(0x18), (edi));
                if fl_a != fl_b { pc = 0x4FC0F7; continue; }
                pc = 0x4FC1B1;
                continue;
            }
            0x4FC1B1 => {
                ebx = self.m.r32(esp.wrapping_add(0xC));
                pc = 0x4FC1B5;
                continue;
            }
            0x4FC1B5 => {
                self.m.w32(esi.wrapping_add(0x84), (ebx));
                pc = 0x4FC263;
                continue;
            }
            0x4FC1C0 => {
                fl_a = self.m.r32(esp.wrapping_add(0x20)); fl_b = 0;
                ebx = self.m.r32(esp.wrapping_add(0x14));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FC1DD; continue; }
                pc = 0x4FC1CB;
                continue;
            }
            0x4FC1CB => {
                eax = self.m.r32(esp.wrapping_add(0x40));
                self.m.w32(eax, (1));
                ebx = ebx & 0xFFFF0000;
                fl_a = ebx; fl_b = 0;
                pc = 0x4FC1ED;
                continue;
            }
            0x4FC1DD => {
                ecx = self.m.r32(esp.wrapping_add(0x40));
                self.m.w32(ecx, (3));
                ebx = ebx | 0xFFFF;
                fl_a = ebx; fl_b = 0;
                pc = 0x4FC1ED;
                continue;
            }
            0x4FC1ED => {
                ebp = self.m.r32(esp.wrapping_add(0x44));
                ecx = self.m.r32(ebp);
                eax = ecx;
                { let p = (eax as i32 as i64) * (self.m.r32(esp.wrapping_add(0x1C)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(esp.wrapping_add(0x18));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                self.m.w32(ebp, (ecx));
                self.m.w32(esi.wrapping_add(0x84), (edx));
                self.m.w32(esi.wrapping_add(0x88), (ebx));
                eax = edi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x2C;
                esp = esp.wrapping_add(0x2C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4FC221 => {
                eax = self.m.r32(esp.wrapping_add(0x2C));
                fl_a = self.m.r32(esp.wrapping_add(0xC)); fl_b = eax;
                ebx = self.m.r32(esp.wrapping_add(0x18));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x4FC244; continue; }
                pc = 0x4FC22F;
                continue;
            }
            0x4FC22F => {
                edx = self.m.r32(esp.wrapping_add(0x40));
                self.m.w32(edx, (4));
                ebx = ebx & 0xFFFF0000;
                fl_a = ebx; fl_b = 0;
                pc = 0x4FC099;
                continue;
            }
            0x4FC244 => {
                eax = self.m.r32(esp.wrapping_add(0x40));
                self.m.w32(eax, (2));
                ebx = ebx | 0xFFFF;
                fl_a = ebx; fl_b = 0;
                pc = 0x4FC099;
                continue;
            }
            0x4FC259 => {
                eax = self.m.r32(esp.wrapping_add(0xC));
                self.m.w32(esi.wrapping_add(0x84), (eax));
                pc = 0x4FC263;
                continue;
            }
            0x4FC263 => {
                edx = self.m.r32(esp.wrapping_add(0x44));
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(edx, (eax));
                self.m.w32(esi.wrapping_add(0x88), (ecx));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x2C;
                esp = esp.wrapping_add(0x2C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

}
