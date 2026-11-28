//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x5ec070 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ec070(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5EC070, 0);
        let mut pc = 0x5EC070u32;
        loop {
            match pc {
            0x5EC070 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                eax = self.m.r32(0x696330);
                eax = eax ^ ebp;
                fl_a = eax; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(4), (eax));
                { let v = 6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0xC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1004; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(ebp.wrapping_sub(6), (0) as u8);
                let tgt = self.m.r32(0x61A13C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EC098);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5EC098); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EC070, 0x5EC098);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5EC0A1; continue; }
                pc = 0x5EC09C;
                continue;
            }
            0x5EC09C => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5EC0AB;
                continue;
            }
            0x5EC0A1 => {
                eax = ebp.wrapping_sub(0xC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EC0AA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d5182(&mut r) { self.gen_bt.push(0x5EC0AA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EC070, 0x5EC0AA);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5EC0AB;
                continue;
            }
            0x5EC0AB => {
                ecx = self.m.r32(ebp.wrapping_sub(4));
                ecx = ecx ^ ebp;
                fl_a = ecx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EC0B5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d956b(&mut r) { self.gen_bt.push(0x5EC0B5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EC070, 0x5EC0B5);
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5ec0b7 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ec0b7(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5EC0B7, 0);
        let mut pc = 0x5EC0B7u32;
        loop {
            match pc {
            0x5EC0B7 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x34;
                esp = esp.wrapping_sub(0x34);
                eax = self.m.r32(0x696330);
                eax = eax ^ ebp;
                fl_a = eax; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(4), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x10));
                ecx = self.m.r32(ebp.wrapping_add(0x18));
                self.m.w32(ebp.wrapping_sub(0x28), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x14));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(0x30), (eax));
                eax = self.m.r32(eax);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(0x24), (eax));
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = self.m.r32(ebp.wrapping_add(0xC));
                self.m.w32(ebp.wrapping_sub(0x34), (ecx));
                self.m.w32(ebp.wrapping_sub(0x20), (edi));
                self.m.w32(ebp.wrapping_sub(0x2C), (edi));
                if fl_a == fl_b { pc = 0x5EC254; continue; }
                pc = 0x5EC0F5;
                continue;
            }
            0x5EC0F5 => {
                esi = self.m.r32(0x61A200);
                ecx = ebp.wrapping_sub(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EC102);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5EC102); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EC0B7, 0x5EC102);
                fl_a = eax & eax; fl_b = 0;
                ebx = self.m.r32(0x61A3CC);
                if fl_a == 0 { pc = 0x5EC16A; continue; }
                pc = 0x5EC10C;
                continue;
            }
            0x5EC10C => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 1;
                if fl_a != fl_b { pc = 0x5EC16A; continue; }
                pc = 0x5EC112;
                continue;
            }
            0x5EC112 => {
                eax = ebp.wrapping_sub(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EC11B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5EC11B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EC0B7, 0x5EC11B);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5EC16A; continue; }
                pc = 0x5EC11F;
                continue;
            }
            0x5EC11F => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 1;
                if fl_a != fl_b { pc = 0x5EC16A; continue; }
                pc = 0x5EC125;
                continue;
            }
            0x5EC125 => {
                esi = self.m.r32(ebp.wrapping_sub(0x24));
                fl_a = esi; fl_b = 0xFFFFFFFF;
                self.m.w32(ebp.wrapping_sub(0x2C), (1));
                if fl_a != fl_b { pc = 0x5EC140; continue; }
                pc = 0x5EC134;
                continue;
            }
            0x5EC134 => {
                { let v = self.m.r32(ebp.wrapping_sub(0x28)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EC13C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9670(&mut r) { self.gen_bt.push(0x5EC13C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EC0B7, 0x5EC13C);
                esi = eax;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                pc = 0x5EC140;
                continue;
            }
            0x5EC140 => {
                fl_a = esi; fl_b = edi;
                pc = 0x5EC142;
                continue;
            }
            0x5EC142 => {
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5EC19F; continue; }
                pc = 0x5EC144;
                continue;
            }
            0x5EC144 => {
                fl_a = esi; fl_b = 0x7FFFFFF0;
                if fl_a > fl_b { pc = 0x5EC19F; continue; }
                pc = 0x5EC14C;
                continue;
            }
            0x5EC14C => {
                eax = esi.wrapping_add(esi.wrapping_mul(1)).wrapping_add(8);
                fl_a = eax; fl_b = 0x400;
                if fl_a > fl_b { pc = 0x5EC186; continue; }
                pc = 0x5EC157;
                continue;
            }
            0x5EC157 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EC15C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9900(&mut r) { self.gen_bt.push(0x5EC15C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EC0B7, 0x5EC15C);
                eax = esp;
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x5EC19A; continue; }
                pc = 0x5EC162;
                continue;
            }
            0x5EC162 => {
                self.m.w32(eax, (0xCCCC));
                pc = 0x5EC197;
                continue;
            }
            0x5EC16A => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x24)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x28)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EC179);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5EC179); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EC0B7, 0x5EC179);
                esi = eax;
                fl_a = esi; fl_b = edi;
                if fl_a != fl_b { pc = 0x5EC142; continue; }
                pc = 0x5EC17F;
                continue;
            }
            0x5EC17F => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5EC257;
                continue;
            }
            0x5EC186 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EC18C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0f65(&mut r) { self.gen_bt.push(0x5EC18C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EC0B7, 0x5EC18C);
                fl_a = eax; fl_b = edi;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == fl_b { pc = 0x5EC19A; continue; }
                pc = 0x5EC191;
                continue;
            }
            0x5EC191 => {
                self.m.w32(eax, (0xDDDD));
                pc = 0x5EC197;
                continue;
            }
            0x5EC197 => {
                let addo = 8;
                eax = eax.wrapping_add(8);
                fl_a = eax; fl_b = addo;
                pc = 0x5EC19A;
                continue;
            }
            0x5EC19A => {
                self.m.w32(ebp.wrapping_sub(0x1C), (eax));
                pc = 0x5EC1A2;
                continue;
            }
            0x5EC19F => {
                self.m.w32(ebp.wrapping_sub(0x1C), (edi));
                pc = 0x5EC1A2;
                continue;
            }
            0x5EC1A2 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x1C)); fl_b = edi;
                if fl_a == fl_b { pc = 0x5EC17F; continue; }
                pc = 0x5EC1A7;
                continue;
            }
            0x5EC1A7 => {
                eax = esi.wrapping_add(esi.wrapping_mul(1));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EC1B4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5EC1B4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EC0B7, 0x5EC1B4);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x24)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x28)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EC1C8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5EC1C8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EC0B7, 0x5EC1C8);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5EC24B; continue; }
                pc = 0x5EC1CC;
                continue;
            }
            0x5EC1CC => {
                ebx = self.m.r32(ebp.wrapping_sub(0x34));
                fl_a = ebx; fl_b = edi;
                if fl_a == fl_b { pc = 0x5EC1F0; continue; }
                pc = 0x5EC1D3;
                continue;
            }
            0x5EC1D3 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A3D8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EC1E7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5EC1E7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EC0B7, 0x5EC1E7);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5EC24B; continue; }
                pc = 0x5EC1EB;
                continue;
            }
            0x5EC1EB => {
                self.m.w32(ebp.wrapping_sub(0x20), (ebx));
                pc = 0x5EC24B;
                continue;
            }
            0x5EC1F0 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x2C)); fl_b = edi;
                ebx = self.m.r32(0x61A3D8);
                if fl_a != fl_b { pc = 0x5EC20F; continue; }
                pc = 0x5EC1FB;
                continue;
            }
            0x5EC1FB => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EC209);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5EC209); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EC0B7, 0x5EC209);
                esi = eax;
                fl_a = esi; fl_b = edi;
                if fl_a == fl_b { pc = 0x5EC24B; continue; }
                pc = 0x5EC20F;
                continue;
            }
            0x5EC20F => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EC217);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e036d(&mut r) { self.gen_bt.push(0x5EC217); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EC0B7, 0x5EC217);
                fl_a = eax; fl_b = edi;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp.wrapping_sub(0x20), (eax));
                if fl_a == fl_b { pc = 0x5EC24B; continue; }
                pc = 0x5EC220;
                continue;
            }
            0x5EC220 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EC22E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5EC22E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EC0B7, 0x5EC22E);
                fl_a = eax; fl_b = edi;
                if fl_a != fl_b { pc = 0x5EC240; continue; }
                pc = 0x5EC232;
                continue;
            }
            0x5EC232 => {
                { let v = self.m.r32(ebp.wrapping_sub(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EC23A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EC23A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EC0B7, 0x5EC23A);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp.wrapping_sub(0x20), (edi));
                pc = 0x5EC24B;
                continue;
            }
            0x5EC240 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x24)); fl_b = 0xFFFFFFFF;
                if fl_a == fl_b { pc = 0x5EC24B; continue; }
                pc = 0x5EC246;
                continue;
            }
            0x5EC246 => {
                ecx = self.m.r32(ebp.wrapping_sub(0x30));
                self.m.w32(ecx, (eax));
                pc = 0x5EC24B;
                continue;
            }
            0x5EC24B => {
                { let v = self.m.r32(ebp.wrapping_sub(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EC253);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d5a8a(&mut r) { self.gen_bt.push(0x5EC253); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EC0B7, 0x5EC253);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5EC254;
                continue;
            }
            0x5EC254 => {
                eax = self.m.r32(ebp.wrapping_sub(0x20));
                pc = 0x5EC257;
                continue;
            }
            0x5EC257 => {
                esp = ebp.wrapping_sub(0x40);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(ebp.wrapping_sub(4));
                ecx = ecx ^ ebp;
                fl_a = ecx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EC267);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d956b(&mut r) { self.gen_bt.push(0x5EC267); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EC0B7, 0x5EC267);
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5ec560 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ec560(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5EC560, 0);
        let mut pc = 0x5EC560u32;
        loop {
            match pc {
            0x5EC560 => {
                fl_a = self.m.r32(0x8C4144); fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(0x6B1FF8);
                if fl_a != fl_b { pc = 0x5EC574; continue; }
                pc = 0x5EC570;
                continue;
            }
            0x5EC570 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5EC574 => {
                fl_a = esi & esi; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != 0 { pc = 0x5EC595; continue; }
                pc = 0x5EC57A;
                continue;
            }
            0x5EC57A => {
                fl_a = self.m.r32(0x6B2000); fl_b = esi;
                if fl_a == fl_b { pc = 0x5EC5D3; continue; }
                pc = 0x5EC582;
                continue;
            }
            0x5EC582 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EC587);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ee59b(&mut r) { self.gen_bt.push(0x5EC587); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EC560, 0x5EC587);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5EC5D3; continue; }
                pc = 0x5EC58B;
                continue;
            }
            0x5EC58B => {
                esi = self.m.r32(0x6B1FF8);
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5EC5D3; continue; }
                pc = 0x5EC595;
                continue;
            }
            0x5EC595 => {
                ebx = self.m.r32(esp.wrapping_add(0x10));
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x5EC5D3; continue; }
                pc = 0x5EC59D;
                continue;
            }
            0x5EC59D => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EC5A3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9670(&mut r) { self.gen_bt.push(0x5EC5A3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EC560, 0x5EC5A3);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = eax;
                pc = 0x5EC5CD;
                continue;
            }
            0x5EC5A8 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EC5AE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9670(&mut r) { self.gen_bt.push(0x5EC5AE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EC560, 0x5EC5AE);
                fl_a = eax; fl_b = edi;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a <= fl_b { pc = 0x5EC5CA; continue; }
                pc = 0x5EC5B3;
                continue;
            }
            0x5EC5B3 => {
                eax = self.m.r32(esi);
                fl_a = (((self.m.r8(eax.wrapping_add(edi.wrapping_mul(1))) as u32)) & 0xFF); fl_b = ((0x3D) & 0xFF);
                if fl_a != fl_b { pc = 0x5EC5CA; continue; }
                pc = 0x5EC5BB;
                continue;
            }
            0x5EC5BB => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EC5C3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ee584(&mut r) { self.gen_bt.push(0x5EC5C3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EC560, 0x5EC5C3);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5EC5D9; continue; }
                pc = 0x5EC5CA;
                continue;
            }
            0x5EC5CA => {
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                pc = 0x5EC5CD;
                continue;
            }
            0x5EC5CD => {
                eax = self.m.r32(esi);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5EC5A8; continue; }
                pc = 0x5EC5D3;
                continue;
            }
            0x5EC5D3 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5EC5D5;
                continue;
            }
            0x5EC5D5 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5EC5D9 => {
                eax = self.m.r32(esi);
                eax = eax.wrapping_add(edi.wrapping_mul(1)).wrapping_add(1);
                pc = 0x5EC5D5;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5ec5e1 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ec5e1(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5EC5E1, 0);
        let mut pc = 0x5EC5E1u32;
        loop {
            match pc {
            0x5EC5E1 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(0xC));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5EC605; continue; }
                pc = 0x5EC5F2;
                continue;
            }
            0x5EC5F2 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x5EC605; continue; }
                pc = 0x5EC5F7;
                continue;
            }
            0x5EC5F7 => {
                fl_a = (((self.m.r8(esi) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x5EC60B; continue; }
                pc = 0x5EC5FB;
                continue;
            }
            0x5EC5FB => {
                eax = self.m.r32(ebp.wrapping_add(8));
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5EC605; continue; }
                pc = 0x5EC602;
                continue;
            }
            0x5EC602 => {
                self.m.w16(eax, ((ebx & 0xFFFF)) as u16);
                pc = 0x5EC605;
                continue;
            }
            0x5EC605 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5EC607;
                continue;
            }
            0x5EC607 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5EC60B => {
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(0x10);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EC616);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1803(&mut r) { self.gen_bt.push(0x5EC616); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EC5E1, 0x5EC616);
                eax = self.m.r32(ebp.wrapping_sub(0x10));
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5EC63D; continue; }
                pc = 0x5EC61E;
                continue;
            }
            0x5EC61E => {
                eax = self.m.r32(ebp.wrapping_add(8));
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5EC62C; continue; }
                pc = 0x5EC625;
                continue;
            }
            0x5EC625 => {
                ecx = (ecx & !0xFFFF) | (((self.m.r8(esi) as u32)) & 0xFFFF);
                self.m.w16(eax, ((ecx & 0xFFFF)) as u16);
                pc = 0x5EC62C;
                continue;
            }
            0x5EC62C => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(4)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5EC638; continue; }
                pc = 0x5EC631;
                continue;
            }
            0x5EC631 => {
                eax = self.m.r32(ebp.wrapping_sub(8));
                { let v = (self.m.r32(eax.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(eax.wrapping_add(0x70), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5EC638;
                continue;
            }
            0x5EC638 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x5EC607;
                continue;
            }
            0x5EC63D => {
                eax = ebp.wrapping_sub(0x10);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (self.m.r8(esi) as u32);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EC64A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e556a(&mut r) { self.gen_bt.push(0x5EC64A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EC5E1, 0x5EC64A);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x5EC6CD; continue; }
                pc = 0x5EC650;
                continue;
            }
            0x5EC650 => {
                eax = self.m.r32(ebp.wrapping_sub(0x10));
                ecx = self.m.r32(eax.wrapping_add(0xAC));
                fl_a = ecx; fl_b = 1;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5EC683; continue; }
                pc = 0x5EC65E;
                continue;
            }
            0x5EC65E => {
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5EC683; continue; }
                pc = 0x5EC663;
                continue;
            }
            0x5EC663 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = ebx;
                edx = (edx & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 9; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(eax.wrapping_add(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A3CC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EC67C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5EC67C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EC5E1, 0x5EC67C);
                fl_a = eax & eax; fl_b = 0;
                eax = self.m.r32(ebp.wrapping_sub(0x10));
                if fl_a != 0 { pc = 0x5EC693; continue; }
                pc = 0x5EC683;
                continue;
            }
            0x5EC683 => {
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0xAC));
                if fl_a < fl_b { pc = 0x5EC6AE; continue; }
                pc = 0x5EC68E;
                continue;
            }
            0x5EC68E => {
                fl_a = (((self.m.r8(esi.wrapping_add(1)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5EC6AE; continue; }
                pc = 0x5EC693;
                continue;
            }
            0x5EC693 => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(4)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                eax = self.m.r32(eax.wrapping_add(0xAC));
                if fl_a == fl_b { pc = 0x5EC607; continue; }
                pc = 0x5EC6A2;
                continue;
            }
            0x5EC6A2 => {
                ecx = self.m.r32(ebp.wrapping_sub(8));
                { let v = (self.m.r32(ecx.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(ecx.wrapping_add(0x70), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5EC607;
                continue;
            }
            0x5EC6AE => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EC6B3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5EC6B3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EC5E1, 0x5EC6B3);
                self.m.w32(eax, (0x2A));
                fl_a = (((self.m.r8(ebp.wrapping_sub(4)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5EC6C5; continue; }
                pc = 0x5EC6BE;
                continue;
            }
            0x5EC6BE => {
                eax = self.m.r32(ebp.wrapping_sub(8));
                { let v = (self.m.r32(eax.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(eax.wrapping_add(0x70), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5EC6C5;
                continue;
            }
            0x5EC6C5 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5EC607;
                continue;
            }
            0x5EC6CD => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = ebx;
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_sub(0x10));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 9; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(eax.wrapping_add(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A3CC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EC6EA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5EC6EA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EC5E1, 0x5EC6EA);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5EC62C; continue; }
                pc = 0x5EC6F2;
                continue;
            }
            0x5EC6F2 => {
                pc = 0x5EC6AE;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5ec6f4 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ec6f4(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5EC6F4, 0);
        let mut pc = 0x5EC6F4u32;
        loop {
            match pc {
            0x5EC6F4 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EC707);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ec5e1(&mut r) { self.gen_bt.push(0x5EC707); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EC6F4, 0x5EC707);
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

    /// WA 0x5ec70b (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ec70b(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5EC70B, 0);
        let mut pc = 0x5EC70Bu32;
        loop {
            match pc {
            0x5EC70B => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                eax = self.m.r32(0x696330);
                eax = eax ^ ebp;
                fl_a = eax; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(4), (eax));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(0x6970E4); fl_b = esi;
                if fl_a == fl_b { pc = 0x5EC774; continue; }
                pc = 0x5EC726;
                continue;
            }
            0x5EC726 => {
                fl_a = self.m.r32(0x697124); fl_b = 0xFFFFFFFE;
                if fl_a != fl_b { pc = 0x5EC734; continue; }
                pc = 0x5EC72F;
                continue;
            }
            0x5EC72F => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EC734);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ee630(&mut r) { self.gen_bt.push(0x5EC734); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EC70B, 0x5EC734);
                pc = 0x5EC734;
                continue;
            }
            0x5EC734 => {
                eax = self.m.r32(0x697124);
                fl_a = eax; fl_b = 0xFFFFFFFF;
                if fl_a != fl_b { pc = 0x5EC744; continue; }
                pc = 0x5EC73E;
                continue;
            }
            0x5EC73E => {
                eax = (eax & !0xFFFF) | (((eax & 0xFFFF) | 0xFFFF) & 0xFFFF);
                fl_a = (((eax & 0xFFFF)) & 0xFFFF); fl_b = 0;
                pc = 0x5EC7B4;
                continue;
            }
            0x5EC744 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_add(8);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A2B0);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EC756);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5EC756); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EC70B, 0x5EC756);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5EC7C1; continue; }
                pc = 0x5EC75A;
                continue;
            }
            0x5EC75A => {
                fl_a = self.m.r32(0x6970E4); fl_b = 2;
                if fl_a != fl_b { pc = 0x5EC73E; continue; }
                pc = 0x5EC763;
                continue;
            }
            0x5EC763 => {
                let tgt = self.m.r32(0x61A3DC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EC769);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5EC769); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EC70B, 0x5EC769);
                fl_a = eax; fl_b = 0x78;
                if fl_a != fl_b { pc = 0x5EC73E; continue; }
                pc = 0x5EC76E;
                continue;
            }
            0x5EC76E => {
                self.m.w32(0x6970E4, (esi));
                pc = 0x5EC774;
                continue;
            }
            0x5EC774 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0xC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_add(8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A2AC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EC789);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5EC789); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EC70B, 0x5EC789);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A3D8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EC790);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5EC790); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EC70B, 0x5EC790);
                ecx = self.m.r32(0x697124);
                fl_a = ecx; fl_b = 0xFFFFFFFF;
                if fl_a == fl_b { pc = 0x5EC73E; continue; }
                pc = 0x5EC79B;
                continue;
            }
            0x5EC79B => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp.wrapping_sub(0x10);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0xC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A2A8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EC7AC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5EC7AC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EC70B, 0x5EC7AC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5EC73E; continue; }
                pc = 0x5EC7B0;
                continue;
            }
            0x5EC7B0 => {
                eax = (eax & !0xFFFF) | (((self.m.r16(ebp.wrapping_add(8)) as u32)) & 0xFFFF);
                pc = 0x5EC7B4;
                continue;
            }
            0x5EC7B4 => {
                ecx = self.m.r32(ebp.wrapping_sub(4));
                ecx = ecx ^ ebp;
                fl_a = ecx; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EC7BF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d956b(&mut r) { self.gen_bt.push(0x5EC7BF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EC70B, 0x5EC7BF);
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5EC7C1 => {
                self.m.w32(0x6970E4, (1));
                pc = 0x5EC7B0;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5eda61 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5eda61(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5EDA61, 0);
        let mut pc = 0x5EDA61u32;
        loop {
            match pc {
            0x5EDA61 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x18;
                esp = esp.wrapping_sub(0x18);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(0x10), (ebx));
                self.m.w32(ebp.wrapping_sub(0xC), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EDA7E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e53b4(&mut r) { self.gen_bt.push(0x5EDA7E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EDA61, 0x5EDA7E);
                self.m.w32(ebp.wrapping_sub(0x18), (eax));
                eax = eax & edx;
                fl_a = eax; fl_b = 0;
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = 0xFFFFFFFF;
                self.m.w32(ebp.wrapping_sub(0x14), (edx));
                if fl_a == fl_b { pc = 0x5EDAE7; continue; }
                pc = 0x5EDA8E;
                continue;
            }
            0x5EDA8E => {
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EDA9A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e53b4(&mut r) { self.gen_bt.push(0x5EDA9A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EDA61, 0x5EDA9A);
                ecx = eax;
                ecx = ecx & edx;
                fl_a = ecx; fl_b = 0;
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = ecx; fl_b = 0xFFFFFFFF;
                if fl_a == fl_b { pc = 0x5EDAE7; continue; }
                pc = 0x5EDAA6;
                continue;
            }
            0x5EDAA6 => {
                esi = self.m.r32(ebp.wrapping_add(0xC));
                edi = self.m.r32(ebp.wrapping_add(0x10));
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                { let c = (fl_a < fl_b) as u32; let a = edi; let b = edx; fl_a = a; fl_b = b; fl_c = c; }
                edi = fl_a.wrapping_sub(fl_b).wrapping_sub(fl_c);
                if (fl_a.wrapping_sub(fl_b).wrapping_sub(fl_c) as i32) < 0 { pc = 0x5EDB7C; continue; }
                pc = 0x5EDAB6;
                continue;
            }
            0x5EDAB6 => {
                if (fl_a as i32 as i64) > ((fl_b as i32 as i64) + fl_c as i64) { pc = 0x5EDAC0; continue; }
                pc = 0x5EDAB8;
                continue;
            }
            0x5EDAB8 => {
                fl_a = esi; fl_b = ebx;
                if fl_a <= fl_b { pc = 0x5EDB7C; continue; }
                pc = 0x5EDAC0;
                continue;
            }
            0x5EDAC0 => {
                ebx = 0x1000;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A248);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EDACE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5EDACE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EDA61, 0x5EDACE);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A218);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EDAD5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5EDAD5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EDA61, 0x5EDAD5);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(4), (eax));
                if fl_a != 0 { pc = 0x5EDAF3; continue; }
                pc = 0x5EDADC;
                continue;
            }
            0x5EDADC => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EDAE1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5EDAE1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EDA61, 0x5EDAE1);
                self.m.w32(eax, (0xC));
                pc = 0x5EDAE7;
                continue;
            }
            0x5EDAE7 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EDAEC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5EDAEC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EDA61, 0x5EDAEC);
                eax = self.m.r32(eax);
                pc = 0x5EDAEE;
                continue;
            }
            0x5EDAEE => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5EDAF3 => {
                { let v = 0x8000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EDB00);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5edc15(&mut r) { self.gen_bt.push(0x5EDB00); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EDA61, 0x5EDB00);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp.wrapping_sub(8), (eax));
                pc = 0x5EDB05;
                continue;
            }
            0x5EDB05 => {
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x5EDB13; continue; }
                pc = 0x5EDB09;
                continue;
            }
            0x5EDB09 => {
                if (fl_a as i32) > 0 { pc = 0x5EDB0F; continue; }
                pc = 0x5EDB0B;
                continue;
            }
            0x5EDB0B => {
                fl_a = esi; fl_b = ebx;
                if fl_a < fl_b { pc = 0x5EDB13; continue; }
                pc = 0x5EDB0F;
                continue;
            }
            0x5EDB0F => {
                eax = ebx;
                pc = 0x5EDB15;
                continue;
            }
            0x5EDB13 => {
                eax = esi;
                pc = 0x5EDB15;
                continue;
            }
            0x5EDB15 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EDB21);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e37df(&mut r) { self.gen_bt.push(0x5EDB21); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EDA61, 0x5EDB21);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = 0xFFFFFFFF;
                if fl_a == fl_b { pc = 0x5EDB5F; continue; }
                pc = 0x5EDB29;
                continue;
            }
            0x5EDB29 => {
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                { let c = (fl_a < fl_b) as u32; let a = edi; let b = edx; fl_a = a; fl_b = b; fl_c = c; }
                edi = fl_a.wrapping_sub(fl_b).wrapping_sub(fl_c);
                if (fl_a.wrapping_sub(fl_b).wrapping_sub(fl_c) as i32) < 0 { pc = 0x5EDB36; continue; }
                pc = 0x5EDB30;
                continue;
            }
            0x5EDB30 => {
                if (fl_a as i32 as i64) > ((fl_b as i32 as i64) + fl_c as i64) { pc = 0x5EDB05; continue; }
                pc = 0x5EDB32;
                continue;
            }
            0x5EDB32 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5EDB05; continue; }
                pc = 0x5EDB36;
                continue;
            }
            0x5EDB36 => {
                esi = self.m.r32(ebp.wrapping_sub(0x10));
                pc = 0x5EDB39;
                continue;
            }
            0x5EDB39 => {
                { let v = self.m.r32(ebp.wrapping_sub(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EDB44);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5edc15(&mut r) { self.gen_bt.push(0x5EDB44); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EDA61, 0x5EDB44);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let v = self.m.r32(ebp.wrapping_sub(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A248);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EDB51);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5EDB51); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EDA61, 0x5EDB51);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A21C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EDB58);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5EDB58); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EDA61, 0x5EDB58);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5EDBE5;
                continue;
            }
            0x5EDB5F => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EDB64);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b32(&mut r) { self.gen_bt.push(0x5EDB64); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EDA61, 0x5EDB64);
                fl_a = self.m.r32(eax); fl_b = 5;
                if fl_a != fl_b { pc = 0x5EDB74; continue; }
                pc = 0x5EDB69;
                continue;
            }
            0x5EDB69 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EDB6E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5EDB6E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EDA61, 0x5EDB6E);
                self.m.w32(eax, (0xD));
                pc = 0x5EDB74;
                continue;
            }
            0x5EDB74 => {
                esi = esi | 0xFFFFFFFF;
                fl_a = esi; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0xC), (esi));
                pc = 0x5EDB39;
                continue;
            }
            0x5EDB7C => {
                fl_a = edi; fl_b = ebx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5EDBF1; continue; }
                pc = 0x5EDB80;
                continue;
            }
            0x5EDB80 => {
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5EDB86; continue; }
                pc = 0x5EDB82;
                continue;
            }
            0x5EDB82 => {
                fl_a = esi; fl_b = ebx;
                if fl_a >= fl_b { pc = 0x5EDBF1; continue; }
                pc = 0x5EDB86;
                continue;
            }
            0x5EDB86 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EDB95);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e53b4(&mut r) { self.gen_bt.push(0x5EDB95); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EDA61, 0x5EDB95);
                eax = eax & edx;
                fl_a = eax; fl_b = 0;
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = 0xFFFFFFFF;
                if fl_a == fl_b { pc = 0x5EDAE7; continue; }
                pc = 0x5EDBA3;
                continue;
            }
            0x5EDBA3 => {
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EDBAB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d7273(&mut r) { self.gen_bt.push(0x5EDBAB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EDA61, 0x5EDBAB);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A120);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EDBB3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5EDBB3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EDA61, 0x5EDBB3);
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                self.m.w32(ebp.wrapping_sub(0x10), (eax));
                eax = eax & edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0xFFFFFFFF;
                self.m.w32(ebp.wrapping_sub(0xC), (edx));
                if fl_a != fl_b { pc = 0x5EDBF1; continue; }
                pc = 0x5EDBC8;
                continue;
            }
            0x5EDBC8 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EDBCD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5EDBCD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EDA61, 0x5EDBCD);
                self.m.w32(eax, (0xD));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EDBD8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b32(&mut r) { self.gen_bt.push(0x5EDBD8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EDA61, 0x5EDBD8);
                esi = eax;
                let tgt = self.m.r32(0x61A3DC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EDBE0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5EDBE0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EDA61, 0x5EDBE0);
                self.m.w32(esi, (eax));
                esi = self.m.r32(ebp.wrapping_sub(0x10));
                pc = 0x5EDBE5;
                continue;
            }
            0x5EDBE5 => {
                esi = esi & self.m.r32(ebp.wrapping_sub(0xC));
                fl_a = esi; fl_b = 0;
                fl_a = esi; fl_b = 0xFFFFFFFF;
                if fl_a == fl_b { pc = 0x5EDAE7; continue; }
                pc = 0x5EDBF1;
                continue;
            }
            0x5EDBF1 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EDC00);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e53b4(&mut r) { self.gen_bt.push(0x5EDC00); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EDA61, 0x5EDC00);
                eax = eax & edx;
                fl_a = eax; fl_b = 0;
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = 0xFFFFFFFF;
                if fl_a == fl_b { pc = 0x5EDAE7; continue; }
                pc = 0x5EDC0E;
                continue;
            }
            0x5EDC0E => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5EDAEE;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5edc15 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5edc15(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5EDC15, 0);
        let mut pc = 0x5EDC15u32;
        loop {
            match pc {
            0x5EDC15 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                edx = self.m.r32(ebp.wrapping_add(8));
                eax = edx;
                fl_c = (((eax as i32) >> (5 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (5 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                edx = edx & 0x1F;
                fl_a = edx; fl_b = 0;
                edx = edx.wrapping_mul(0x38);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ebp.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax.wrapping_mul(4).wrapping_add(0x8C3000);
                eax = self.m.r32(esi);
                ecx = eax.wrapping_add(edx.wrapping_mul(1));
                eax = (self.m.r8(ecx.wrapping_add(4)) as u32);
                eax = eax & 0x80;
                fl_a = eax; fl_b = 0;
                self.m.w32(ebp.wrapping_add(8), (eax));
                eax = (eax & !0xFF) | (((self.m.r8(ecx.wrapping_add(0x24)) as u32)) & 0xFF);
                let addo = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF).wrapping_add((eax & 0xFF))) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = addo;
                eax = (((eax & 0xFF) as u8 as i8 as i32) as u32);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x4000;
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = ebx; fl_b = edi;
                if fl_a == fl_b { pc = 0x5EDCA7; continue; }
                pc = 0x5EDC57;
                continue;
            }
            0x5EDC57 => {
                fl_a = ebx; fl_b = 0x8000;
                if fl_a == fl_b { pc = 0x5EDCA1; continue; }
                pc = 0x5EDC5F;
                continue;
            }
            0x5EDC5F => {
                fl_a = ebx; fl_b = 0x10000;
                if fl_a == fl_b { pc = 0x5EDC8D; continue; }
                pc = 0x5EDC67;
                continue;
            }
            0x5EDC67 => {
                fl_a = ebx; fl_b = 0x20000;
                if fl_a == fl_b { pc = 0x5EDC8D; continue; }
                pc = 0x5EDC6F;
                continue;
            }
            0x5EDC6F => {
                fl_a = ebx; fl_b = 0x40000;
                if fl_a != fl_b { pc = 0x5EDCB4; continue; }
                pc = 0x5EDC77;
                continue;
            }
            0x5EDC77 => {
                { let v = ((self.m.r8(ecx.wrapping_add(4)) as u32) | 0x80) as u8; self.m.w8(ecx.wrapping_add(4), v); }
                fl_a = (((self.m.r8(ecx.wrapping_add(4)) as u32)) & 0xFF); fl_b = 0;
                ecx = self.m.r32(esi);
                ecx = ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x24);
                edx = (edx & !0xFF) | (((self.m.r8(ecx) as u32)) & 0xFF);
                edx = (edx & !0xFF) | (((edx & 0xFF) & 0x81) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = 0;
                edx = (edx & !0xFF) | (((edx & 0xFF) | 1) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = 0;
                pc = 0x5EDC89;
                continue;
            }
            0x5EDC89 => {
                self.m.w8(ecx, ((edx & 0xFF)) as u8);
                pc = 0x5EDCB4;
                continue;
            }
            0x5EDC8D => {
                { let v = ((self.m.r8(ecx.wrapping_add(4)) as u32) | 0x80) as u8; self.m.w8(ecx.wrapping_add(4), v); }
                fl_a = (((self.m.r8(ecx.wrapping_add(4)) as u32)) & 0xFF); fl_b = 0;
                ecx = self.m.r32(esi);
                ecx = ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x24);
                edx = (edx & !0xFF) | (((self.m.r8(ecx) as u32)) & 0xFF);
                edx = (edx & !0xFF) | (((edx & 0xFF) & 0x82) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = 0;
                edx = (edx & !0xFF) | (((edx & 0xFF) | 2) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = 0;
                pc = 0x5EDC89;
                continue;
            }
            0x5EDCA1 => {
                { let v = ((self.m.r8(ecx.wrapping_add(4)) as u32) & 0x7F) as u8; self.m.w8(ecx.wrapping_add(4), v); }
                fl_a = (((self.m.r8(ecx.wrapping_add(4)) as u32)) & 0xFF); fl_b = 0;
                pc = 0x5EDCB4;
                continue;
            }
            0x5EDCA7 => {
                { let v = ((self.m.r8(ecx.wrapping_add(4)) as u32) | 0x80) as u8; self.m.w8(ecx.wrapping_add(4), v); }
                fl_a = (((self.m.r8(ecx.wrapping_add(4)) as u32)) & 0xFF); fl_b = 0;
                ecx = self.m.r32(esi);
                ecx = ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x24);
                { let v = ((self.m.r8(ecx) as u32) & 0x80) as u8; self.m.w8(ecx, v); }
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = 0;
                pc = 0x5EDCB4;
                continue;
            }
            0x5EDCB4 => {
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5EDCC1; continue; }
                pc = 0x5EDCBA;
                continue;
            }
            0x5EDCBA => {
                eax = 0x8000;
                pc = 0x5EDCCC;
                continue;
            }
            0x5EDCC1 => {
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                eax = eax & 0xC000;
                fl_a = eax; fl_b = 0;
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                pc = 0x5EDCCC;
                continue;
            }
            0x5EDCCC => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x5edcd1 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5edcd1(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5EDCD1, 0);
        let mut pc = 0x5EDCD1u32;
        loop {
            match pc {
            0x5EDCD1 => {
                eax = self.m.r32(esp.wrapping_add(4));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = esi;
                if fl_a != fl_b { pc = 0x5EDCF9; continue; }
                pc = 0x5EDCDC;
                continue;
            }
            0x5EDCDC => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EDCE1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5EDCE1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EDCD1, 0x5EDCE1);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x16));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EDCF1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5EDCF1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EDCD1, 0x5EDCF1);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                { let v = 0x16; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5EDCF9 => {
                ecx = self.m.r32(0x6B2AAC);
                self.m.w32(eax, (ecx));
                eax = 0;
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

    /// WA 0x5eddcb (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5eddcb(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5EDDCB, 0);
        let mut pc = 0x5EDDCBu32;
        loop {
            match pc {
            0x5EDDCB => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5EDDD7; continue; }
                pc = 0x5EDDD5;
                continue;
            }
            0x5EDDD5 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5EDDD7;
                continue;
            }
            0x5EDDD7 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5ee498 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ee498(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5EE498, 0);
        let mut pc = 0x5EE498u32;
        loop {
            match pc {
            0x5EE498 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(0x10);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EE4AA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1803(&mut r) { self.gen_bt.push(0x5EE4AA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EE498, 0x5EE4AA);
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = ebx;
                if fl_a != fl_b { pc = 0x5EE4C6; continue; }
                pc = 0x5EE4B3;
                continue;
            }
            0x5EE4B3 => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(4)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5EE4BF; continue; }
                pc = 0x5EE4B8;
                continue;
            }
            0x5EE4B8 => {
                eax = self.m.r32(ebp.wrapping_sub(8));
                { let v = (self.m.r32(eax.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(eax.wrapping_add(0x70), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5EE4BF;
                continue;
            }
            0x5EE4BF => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5EE581;
                continue;
            }
            0x5EE4C6 => {
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5EE4F9; continue; }
                pc = 0x5EE4CB;
                continue;
            }
            0x5EE4CB => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EE4D0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5EE4D0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EE498, 0x5EE4D0);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x16));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EE4E0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5EE4E0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EE498, 0x5EE4E0);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                fl_a = (((self.m.r8(ebp.wrapping_sub(4)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5EE4EF; continue; }
                pc = 0x5EE4E8;
                continue;
            }
            0x5EE4E8 => {
                eax = self.m.r32(ebp.wrapping_sub(8));
                { let v = (self.m.r32(eax.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(eax.wrapping_add(0x70), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5EE4EF;
                continue;
            }
            0x5EE4EF => {
                eax = 0x7FFFFFFF;
                pc = 0x5EE581;
                continue;
            }
            0x5EE4F9 => {
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x5EE4CB; continue; }
                pc = 0x5EE4FE;
                continue;
            }
            0x5EE4FE => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0x7FFFFFFF;
                fl_a = ecx; fl_b = esi;
                if fl_a <= fl_b { pc = 0x5EE522; continue; }
                pc = 0x5EE508;
                continue;
            }
            0x5EE508 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EE50D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5EE50D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EE498, 0x5EE50D);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x16));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EE51D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5EE51D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EE498, 0x5EE51D);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                pc = 0x5EE561;
                continue;
            }
            0x5EE522 => {
                eax = self.m.r32(ebp.wrapping_sub(0xC));
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5EE53E; continue; }
                pc = 0x5EE52A;
                continue;
            }
            0x5EE52A => {
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EE539);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5efb6a(&mut r) { self.gen_bt.push(0x5EE539); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EE498, 0x5EE539);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x5EE574;
                continue;
            }
            0x5EE53E => {
                { let v = self.m.r32(eax.wrapping_add(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1001; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(eax.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x10);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EE55A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5efb2a(&mut r) { self.gen_bt.push(0x5EE55A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EE498, 0x5EE55A);
                let addo = 0x20;
                esp = esp.wrapping_add(0x20);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = ebx;
                if fl_a != fl_b { pc = 0x5EE571; continue; }
                pc = 0x5EE561;
                continue;
            }
            0x5EE561 => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(4)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5EE56D; continue; }
                pc = 0x5EE566;
                continue;
            }
            0x5EE566 => {
                eax = self.m.r32(ebp.wrapping_sub(8));
                { let v = (self.m.r32(eax.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(eax.wrapping_add(0x70), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5EE56D;
                continue;
            }
            0x5EE56D => {
                eax = esi;
                pc = 0x5EE580;
                continue;
            }
            0x5EE571 => {
                let addo = 0xFFFFFFFE;
                eax = eax.wrapping_add(0xFFFFFFFE);
                fl_a = eax; fl_b = addo;
                pc = 0x5EE574;
                continue;
            }
            0x5EE574 => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(4)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5EE580; continue; }
                pc = 0x5EE579;
                continue;
            }
            0x5EE579 => {
                ecx = self.m.r32(ebp.wrapping_sub(8));
                { let v = (self.m.r32(ecx.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(ecx.wrapping_add(0x70), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5EE580;
                continue;
            }
            0x5EE580 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5EE581;
                continue;
            }
            0x5EE581 => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5ee584 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ee584(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5EE584, 0);
        let mut pc = 0x5EE584u32;
        loop {
            match pc {
            0x5EE584 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EE597);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ee498(&mut r) { self.gen_bt.push(0x5EE597); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EE584, 0x5EE597);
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

    /// WA 0x5ee59b (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ee59b(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5EE59B, 0);
        let mut pc = 0x5EE59Bu32;
        loop {
            match pc {
            0x5EE59B => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0;
                fl_a = 0; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(0x6B2000);
                self.m.w32(ebp.wrapping_sub(4), (esi));
                eax = self.m.r32(edi);
                fl_a = eax; fl_b = esi;
                if fl_a == fl_b { pc = 0x5EE619; continue; }
                pc = 0x5EE5B4;
                continue;
            }
            0x5EE5B4 => {
                ebx = self.m.r32(0x61A3D8);
                pc = 0x5EE5BA;
                continue;
            }
            0x5EE5BA => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EE5C5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5EE5C5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EE59B, 0x5EE5C5);
                fl_a = eax; fl_b = esi;
                self.m.w32(ebp.wrapping_sub(8), (eax));
                if fl_a == fl_b { pc = 0x5EE620; continue; }
                pc = 0x5EE5CC;
                continue;
            }
            0x5EE5CC => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EE5D4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e036d(&mut r) { self.gen_bt.push(0x5EE5D4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EE59B, 0x5EE5D4);
                fl_a = eax; fl_b = esi;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp.wrapping_sub(4), (eax));
                if fl_a == fl_b { pc = 0x5EE620; continue; }
                pc = 0x5EE5DD;
                continue;
            }
            0x5EE5DD => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(edi); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EE5EB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5EE5EB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EE59B, 0x5EE5EB);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5EE625; continue; }
                pc = 0x5EE5EF;
                continue;
            }
            0x5EE5EF => {
                eax = ebp.wrapping_sub(4);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EE5F9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5efd0c(&mut r) { self.gen_bt.push(0x5EE5F9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EE59B, 0x5EE5F9);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if (fl_a as i32) >= 0 { pc = 0x5EE610; continue; }
                pc = 0x5EE5FF;
                continue;
            }
            0x5EE5FF => {
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = esi;
                if fl_a == fl_b { pc = 0x5EE610; continue; }
                pc = 0x5EE604;
                continue;
            }
            0x5EE604 => {
                { let v = self.m.r32(ebp.wrapping_sub(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EE60C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EE60C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EE59B, 0x5EE60C);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp.wrapping_sub(4), (esi));
                pc = 0x5EE610;
                continue;
            }
            0x5EE610 => {
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                eax = self.m.r32(edi);
                fl_a = eax; fl_b = esi;
                if fl_a != fl_b { pc = 0x5EE5BA; continue; }
                pc = 0x5EE619;
                continue;
            }
            0x5EE619 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5EE61B;
                continue;
            }
            0x5EE61B => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5EE620 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5EE61B;
                continue;
            }
            0x5EE625 => {
                { let v = self.m.r32(ebp.wrapping_sub(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EE62D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EE62D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EE59B, 0x5EE62D);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5EE620;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5ee630 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ee630(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5EE630, 0);
        let mut pc = 0x5EE630u32;
        loop {
            match pc {
            0x5EE630 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x40000000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x622AA0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A388);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EE649);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5EE649); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EE630, 0x5EE649);
                self.m.w32(0x697124, (eax));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5ef7a1 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ef7a1(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5EF7A1, 0);
        let mut pc = 0x5EF7A1u32;
        loop {
            match pc {
            0x5EF7A1 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x2C;
                esp = esp.wrapping_sub(0x2C);
                eax = self.m.r32(0x696330);
                eax = eax ^ ebp;
                fl_a = eax; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(4), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x14));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(0x6B2AB0); fl_b = edi;
                ebx = edx;
                esi = ecx;
                self.m.w32(ebp.wrapping_sub(0x24), (ebx));
                self.m.w32(ebp.wrapping_sub(0x1C), (eax));
                if fl_a != fl_b { pc = 0x5EF803; continue; }
                pc = 0x5EF7CB;
                continue;
            }
            0x5EF7CB => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x61F55C;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A3D0);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EF7DE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5EF7DE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EF7A1, 0x5EF7DE);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5EF7EE; continue; }
                pc = 0x5EF7E2;
                continue;
            }
            0x5EF7E2 => {
                self.m.w32(0x6B2AB0, (1));
                pc = 0x5EF803;
                continue;
            }
            0x5EF7EE => {
                let tgt = self.m.r32(0x61A3DC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EF7F4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5EF7F4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EF7A1, 0x5EF7F4);
                fl_a = eax; fl_b = 0x78;
                if fl_a != fl_b { pc = 0x5EF803; continue; }
                pc = 0x5EF7F9;
                continue;
            }
            0x5EF7F9 => {
                self.m.w32(0x6B2AB0, (2));
                pc = 0x5EF803;
                continue;
            }
            0x5EF803 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5EF849; continue; }
                pc = 0x5EF808;
                continue;
            }
            0x5EF808 => {
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                eax = ebx;
                pc = 0x5EF80D;
                continue;
            }
            0x5EF80D => {
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5EF81B; continue; }
                pc = 0x5EF813;
                continue;
            }
            0x5EF813 => {
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                fl_a = ecx; fl_b = edi;
                if fl_a != fl_b { pc = 0x5EF80D; continue; }
                pc = 0x5EF818;
                continue;
            }
            0x5EF818 => {
                ecx = ecx | 0xFFFFFFFF;
                fl_a = ecx; fl_b = 0;
                pc = 0x5EF81B;
                continue;
            }
            0x5EF81B => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                let addo = eax;
                { let v = (self.m.r32(ebp.wrapping_add(0x10)).wrapping_add(eax)); self.m.w32(ebp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = addo;
                pc = 0x5EF823;
                continue;
            }
            0x5EF823 => {
                edx = self.m.r32(ebp.wrapping_add(0x18));
                fl_a = edx; fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5EF856; continue; }
                pc = 0x5EF82A;
                continue;
            }
            0x5EF82A => {
                eax = self.m.r32(ebp.wrapping_sub(0x1C));
                ecx = edx;
                pc = 0x5EF82F;
                continue;
            }
            0x5EF82F => {
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5EF83D; continue; }
                pc = 0x5EF835;
                continue;
            }
            0x5EF835 => {
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                fl_a = ecx; fl_b = edi;
                if fl_a != fl_b { pc = 0x5EF82F; continue; }
                pc = 0x5EF83A;
                continue;
            }
            0x5EF83A => {
                ecx = ecx | 0xFFFFFFFF;
                fl_a = ecx; fl_b = 0;
                pc = 0x5EF83D;
                continue;
            }
            0x5EF83D => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                self.m.w32(ebp.wrapping_add(0x18), (edx));
                pc = 0x5EF85B;
                continue;
            }
            0x5EF849 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = 0xFFFFFFFF;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5EF823; continue; }
                pc = 0x5EF84F;
                continue;
            }
            0x5EF84F => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5EFB18;
                continue;
            }
            0x5EF856 => {
                fl_a = edx; fl_b = 0xFFFFFFFF;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5EF84F; continue; }
                pc = 0x5EF85B;
                continue;
            }
            0x5EF85B => {
                ecx = self.m.r32(0x6B2AB0);
                fl_a = ecx; fl_b = 2;
                if fl_a == fl_b { pc = 0x5EFA63; continue; }
                pc = 0x5EF86A;
                continue;
            }
            0x5EF86A => {
                fl_a = ecx; fl_b = edi;
                if fl_a == fl_b { pc = 0x5EFA63; continue; }
                pc = 0x5EF872;
                continue;
            }
            0x5EF872 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                fl_a = ecx; fl_b = eax;
                if fl_a != fl_b { pc = 0x5EF84F; continue; }
                pc = 0x5EF879;
                continue;
            }
            0x5EF879 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x1C)); fl_b = edi;
                self.m.w32(ebp.wrapping_sub(0x28), (edi));
                if fl_a != fl_b { pc = 0x5EF889; continue; }
                pc = 0x5EF881;
                continue;
            }
            0x5EF881 => {
                ecx = self.m.r32(esi);
                ecx = self.m.r32(ecx.wrapping_add(4));
                self.m.w32(ebp.wrapping_add(0x1C), (ecx));
                pc = 0x5EF889;
                continue;
            }
            0x5EF889 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = edi;
                if fl_a == fl_b { pc = 0x5EF896; continue; }
                pc = 0x5EF88E;
                continue;
            }
            0x5EF88E => {
                fl_a = edx; fl_b = edi;
                if fl_a != fl_b { pc = 0x5EF930; continue; }
                pc = 0x5EF896;
                continue;
            }
            0x5EF896 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = edx;
                if fl_a != fl_b { pc = 0x5EF8A3; continue; }
                pc = 0x5EF89B;
                continue;
            }
            0x5EF89B => {
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5EF89D;
                continue;
            }
            0x5EF89D => {
                eax = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5EFB18;
                continue;
            }
            0x5EF8A3 => {
                fl_a = edx; fl_b = eax;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5EFB18; continue; }
                pc = 0x5EF8AB;
                continue;
            }
            0x5EF8AB => {
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5EF8B4; continue; }
                pc = 0x5EF8B0;
                continue;
            }
            0x5EF8B0 => {
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5EF89D;
                continue;
            }
            0x5EF8B4 => {
                eax = ebp.wrapping_sub(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A200);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EF8C1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5EF8C1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EF7A1, 0x5EF8C1);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5EF84F; continue; }
                pc = 0x5EF8C5;
                continue;
            }
            0x5EF8C5 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5EF8F3; continue; }
                pc = 0x5EF8CA;
                continue;
            }
            0x5EF8CA => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 2;
                if fl_a < fl_b { pc = 0x5EF8B0; continue; }
                pc = 0x5EF8D0;
                continue;
            }
            0x5EF8D0 => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(0x12)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                eax = ebp.wrapping_sub(0x12);
                if fl_a == fl_b { pc = 0x5EF8B0; continue; }
                pc = 0x5EF8D9;
                continue;
            }
            0x5EF8D9 => {
                edx = (edx & !0xFF) | (((self.m.r8(eax.wrapping_add(1)) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5EF8B0; continue; }
                pc = 0x5EF8E0;
                continue;
            }
            0x5EF8E0 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(ebx) as u32)) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = (((self.m.r8(eax) as u32)) & 0xFF);
                if fl_a < fl_b { pc = 0x5EF8EA; continue; }
                pc = 0x5EF8E6;
                continue;
            }
            0x5EF8E6 => {
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = (((edx & 0xFF)) & 0xFF);
                if fl_a <= fl_b { pc = 0x5EF89B; continue; }
                pc = 0x5EF8EA;
                continue;
            }
            0x5EF8EA => {
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x5EF8D9; continue; }
                pc = 0x5EF8F1;
                continue;
            }
            0x5EF8F1 => {
                pc = 0x5EF8B0;
                continue;
            }
            0x5EF8F3 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x18)); fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5EF930; continue; }
                pc = 0x5EF8F8;
                continue;
            }
            0x5EF8F8 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 2;
                if fl_a >= fl_b { pc = 0x5EF906; continue; }
                pc = 0x5EF8FE;
                continue;
            }
            0x5EF8FE => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x5EFB18;
                continue;
            }
            0x5EF906 => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(0x12)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                eax = ebp.wrapping_sub(0x12);
                if fl_a == fl_b { pc = 0x5EF8FE; continue; }
                pc = 0x5EF90F;
                continue;
            }
            0x5EF90F => {
                edx = (edx & !0xFF) | (((self.m.r8(eax.wrapping_add(1)) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5EF8FE; continue; }
                pc = 0x5EF916;
                continue;
            }
            0x5EF916 => {
                ecx = self.m.r32(ebp.wrapping_sub(0x1C));
                ecx = (ecx & !0xFF) | (((self.m.r8(ecx) as u32)) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = (((self.m.r8(eax) as u32)) & 0xFF);
                if fl_a < fl_b { pc = 0x5EF927; continue; }
                pc = 0x5EF91F;
                continue;
            }
            0x5EF91F => {
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = (((edx & 0xFF)) & 0xFF);
                if fl_a <= fl_b { pc = 0x5EF89B; continue; }
                pc = 0x5EF927;
                continue;
            }
            0x5EF927 => {
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x5EF90F; continue; }
                pc = 0x5EF92E;
                continue;
            }
            0x5EF92E => {
                pc = 0x5EF8FE;
                continue;
            }
            0x5EF930 => {
                esi = self.m.r32(0x61A3CC);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 9; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EF943);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5EF943); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EF7A1, 0x5EF943);
                ebx = eax;
                fl_a = ebx; fl_b = edi;
                self.m.w32(ebp.wrapping_sub(0x2C), (ebx));
                if fl_a == fl_b { pc = 0x5EF84F; continue; }
                pc = 0x5EF950;
                continue;
            }
            0x5EF950 => {
                fl_a = ebx & ebx; fl_b = 0;
                edi = 0x400;
                if (fl_a as i32) <= 0 { pc = 0x5EF999; continue; }
                pc = 0x5EF959;
                continue;
            }
            0x5EF959 => {
                { let v = 0xFFFFFFE0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 0;
                fl_a = 0; fl_b = 0;
                eax = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let n = ((edx as u64) << 32) | eax as u64; let d = ebx as u64; if d == 0 { return Err(Gap::Insn(0x5EF95E)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = eax; fl_b = 2;
                if fl_a < fl_b { pc = 0x5EF999; continue; }
                pc = 0x5EF965;
                continue;
            }
            0x5EF965 => {
                eax = ebx.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(8);
                fl_a = eax; fl_b = edi;
                if fl_a > fl_b { pc = 0x5EF980; continue; }
                pc = 0x5EF96D;
                continue;
            }
            0x5EF96D => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EF972);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9900(&mut r) { self.gen_bt.push(0x5EF972); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EF7A1, 0x5EF972);
                eax = esp;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5EF994; continue; }
                pc = 0x5EF978;
                continue;
            }
            0x5EF978 => {
                self.m.w32(eax, (0xCCCC));
                pc = 0x5EF991;
                continue;
            }
            0x5EF980 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EF986);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0f65(&mut r) { self.gen_bt.push(0x5EF986); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EF7A1, 0x5EF986);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x5EF994; continue; }
                pc = 0x5EF98B;
                continue;
            }
            0x5EF98B => {
                self.m.w32(eax, (0xDDDD));
                pc = 0x5EF991;
                continue;
            }
            0x5EF991 => {
                let addo = 8;
                eax = eax.wrapping_add(8);
                fl_a = eax; fl_b = addo;
                pc = 0x5EF994;
                continue;
            }
            0x5EF994 => {
                self.m.w32(ebp.wrapping_sub(0x20), (eax));
                pc = 0x5EF99D;
                continue;
            }
            0x5EF999 => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x20)) & 0); self.m.w32(ebp.wrapping_sub(0x20), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x20)); fl_b = 0;
                pc = 0x5EF99D;
                continue;
            }
            0x5EF99D => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x20)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5EF84F; continue; }
                pc = 0x5EF9A7;
                continue;
            }
            0x5EF9A7 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x24)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EF9B8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5EF9B8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EF7A1, 0x5EF9B8);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5EFA52; continue; }
                pc = 0x5EF9C0;
                continue;
            }
            0x5EF9C0 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 9; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EF9D1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5EF9D1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EF7A1, 0x5EF9D1);
                ebx = eax;
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x5EFA52; continue; }
                pc = 0x5EF9D7;
                continue;
            }
            0x5EF9D7 => {
                if (fl_a as i32) <= 0 { pc = 0x5EFA1B; continue; }
                pc = 0x5EF9D9;
                continue;
            }
            0x5EF9D9 => {
                { let v = 0xFFFFFFE0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 0;
                fl_a = 0; fl_b = 0;
                eax = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let n = ((edx as u64) << 32) | eax as u64; let d = ebx as u64; if d == 0 { return Err(Gap::Insn(0x5EF9DE)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = eax; fl_b = 2;
                if fl_a < fl_b { pc = 0x5EFA1B; continue; }
                pc = 0x5EF9E5;
                continue;
            }
            0x5EF9E5 => {
                eax = ebx.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(8);
                fl_a = eax; fl_b = edi;
                if fl_a > fl_b { pc = 0x5EFA03; continue; }
                pc = 0x5EF9ED;
                continue;
            }
            0x5EF9ED => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EF9F2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9900(&mut r) { self.gen_bt.push(0x5EF9F2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EF7A1, 0x5EF9F2);
                edi = esp;
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x5EFA52; continue; }
                pc = 0x5EF9F8;
                continue;
            }
            0x5EF9F8 => {
                self.m.w32(edi, (0xCCCC));
                let addo = 8;
                edi = edi.wrapping_add(8);
                fl_a = edi; fl_b = addo;
                pc = 0x5EFA1D;
                continue;
            }
            0x5EFA03 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EFA09);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0f65(&mut r) { self.gen_bt.push(0x5EFA09); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EF7A1, 0x5EFA09);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x5EFA17; continue; }
                pc = 0x5EFA0E;
                continue;
            }
            0x5EFA0E => {
                self.m.w32(eax, (0xDDDD));
                let addo = 8;
                eax = eax.wrapping_add(8);
                fl_a = eax; fl_b = addo;
                pc = 0x5EFA17;
                continue;
            }
            0x5EFA17 => {
                edi = eax;
                pc = 0x5EFA1D;
                continue;
            }
            0x5EFA1B => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5EFA1D;
                continue;
            }
            0x5EFA1D => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x5EFA52; continue; }
                pc = 0x5EFA21;
                continue;
            }
            0x5EFA21 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EFA30);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5EFA30); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EF7A1, 0x5EFA30);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5EFA4B; continue; }
                pc = 0x5EFA34;
                continue;
            }
            0x5EFA34 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x2C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A3D0);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EFA48);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5EFA48); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EF7A1, 0x5EFA48);
                self.m.w32(ebp.wrapping_sub(0x28), (eax));
                pc = 0x5EFA4B;
                continue;
            }
            0x5EFA4B => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EFA51);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d5a8a(&mut r) { self.gen_bt.push(0x5EFA51); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EF7A1, 0x5EFA51);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5EFA52;
                continue;
            }
            0x5EFA52 => {
                { let v = self.m.r32(ebp.wrapping_sub(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EFA5A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d5a8a(&mut r) { self.gen_bt.push(0x5EFA5A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EF7A1, 0x5EFA5A);
                eax = self.m.r32(ebp.wrapping_sub(0x28));
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5EFB18;
                continue;
            }
            0x5EFA63 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = edi;
                if fl_a != fl_b { pc = 0x5EFA74; continue; }
                pc = 0x5EFA6C;
                continue;
            }
            0x5EFA6C => {
                eax = self.m.r32(esi);
                eax = self.m.r32(eax.wrapping_add(0x14));
                self.m.w32(ebp.wrapping_add(8), (eax));
                pc = 0x5EFA74;
                continue;
            }
            0x5EFA74 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x1C)); fl_b = edi;
                if fl_a != fl_b { pc = 0x5EFA81; continue; }
                pc = 0x5EFA79;
                continue;
            }
            0x5EFA79 => {
                eax = self.m.r32(esi);
                eax = self.m.r32(eax.wrapping_add(4));
                self.m.w32(ebp.wrapping_add(0x1C), (eax));
                pc = 0x5EFA81;
                continue;
            }
            0x5EFA81 => {
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EFA89);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ec070(&mut r) { self.gen_bt.push(0x5EFA89); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EF7A1, 0x5EFA89);
                esi = eax;
                fl_a = esi; fl_b = 0xFFFFFFFF;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == fl_b { pc = 0x5EF84F; continue; }
                pc = 0x5EFA95;
                continue;
            }
            0x5EFA95 => {
                fl_a = esi; fl_b = self.m.r32(ebp.wrapping_add(0x1C));
                if fl_a == fl_b { pc = 0x5EFAEA; continue; }
                pc = 0x5EFA9A;
                continue;
            }
            0x5EFA9A => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_add(0x10);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x24)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EFAAE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ec0b7(&mut r) { self.gen_bt.push(0x5EFAAE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EF7A1, 0x5EFAAE);
                ebx = eax;
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x5EF84F; continue; }
                pc = 0x5EFABB;
                continue;
            }
            0x5EFABB => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EFACF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ec0b7(&mut r) { self.gen_bt.push(0x5EFACF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EF7A1, 0x5EFACF);
                edi = eax;
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x5EFAE4; continue; }
                pc = 0x5EFAD8;
                continue;
            }
            0x5EFAD8 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EFADE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EFADE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EF7A1, 0x5EFADE);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5EF84F;
                continue;
            }
            0x5EFAE4 => {
                self.m.w32(ebp.wrapping_sub(0x24), (ebx));
                self.m.w32(ebp.wrapping_sub(0x1C), (edi));
                pc = 0x5EFAEA;
                continue;
            }
            0x5EFAEA => {
                { let v = self.m.r32(ebp.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x24)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A3D4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EFB02);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5EFB02); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EF7A1, 0x5EFB02);
                fl_a = ebx & ebx; fl_b = 0;
                esi = eax;
                if fl_a == 0 { pc = 0x5EFB16; continue; }
                pc = 0x5EFB08;
                continue;
            }
            0x5EFB08 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EFB0E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EFB0E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EF7A1, 0x5EFB0E);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EFB14);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EFB14); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EF7A1, 0x5EFB14);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5EFB16;
                continue;
            }
            0x5EFB16 => {
                eax = esi;
                pc = 0x5EFB18;
                continue;
            }
            0x5EFB18 => {
                esp = ebp.wrapping_sub(0x38);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(ebp.wrapping_sub(4));
                ecx = ecx ^ ebp;
                fl_a = ecx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EFB28);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d956b(&mut r) { self.gen_bt.push(0x5EFB28); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EF7A1, 0x5EFB28);
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5efb2a (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5efb2a(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5EFB2A, 0);
        let mut pc = 0x5EFB2Au32;
        loop {
            match pc {
            0x5EFB2A => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(0x10);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EFB3B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1803(&mut r) { self.gen_bt.push(0x5EFB3B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EFB2A, 0x5EFB3B);
                { let v = self.m.r32(ebp.wrapping_add(0x24)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebp.wrapping_add(0x14));
                { let v = self.m.r32(ebp.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(0x10);
                { let v = self.m.r32(ebp.wrapping_add(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EFB58);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ef7a1(&mut r) { self.gen_bt.push(0x5EFB58); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EFB2A, 0x5EFB58);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                fl_a = (((self.m.r8(ebp.wrapping_sub(4)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5EFB68; continue; }
                pc = 0x5EFB61;
                continue;
            }
            0x5EFB61 => {
                ecx = self.m.r32(ebp.wrapping_sub(8));
                { let v = (self.m.r32(ecx.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(ecx.wrapping_add(0x70), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5EFB68;
                continue;
            }
            0x5EFB68 => {
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5efb6a (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5efb6a(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5EFB6A, 0);
        let mut pc = 0x5EFB6Au32;
        loop {
            match pc {
            0x5EFB6A => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(0x10);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EFB7C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1803(&mut r) { self.gen_bt.push(0x5EFB7C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EFB6A, 0x5EFB7C);
                edx = self.m.r32(ebp.wrapping_add(0x10));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx; fl_b = ebx;
                if fl_a != fl_b { pc = 0x5EFB98; continue; }
                pc = 0x5EFB85;
                continue;
            }
            0x5EFB85 => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(4)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5EFB91; continue; }
                pc = 0x5EFB8A;
                continue;
            }
            0x5EFB8A => {
                eax = self.m.r32(ebp.wrapping_sub(8));
                { let v = (self.m.r32(eax.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(eax.wrapping_add(0x70), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5EFB91;
                continue;
            }
            0x5EFB91 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5EFC5F;
                continue;
            }
            0x5EFB98 => {
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5EFBCB; continue; }
                pc = 0x5EFB9D;
                continue;
            }
            0x5EFB9D => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EFBA2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5EFBA2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EFB6A, 0x5EFBA2);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x16));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EFBB2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5EFBB2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EFB6A, 0x5EFBB2);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                fl_a = (((self.m.r8(ebp.wrapping_sub(4)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5EFBC1; continue; }
                pc = 0x5EFBBA;
                continue;
            }
            0x5EFBBA => {
                eax = self.m.r32(ebp.wrapping_sub(8));
                { let v = (self.m.r32(eax.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(eax.wrapping_add(0x70), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5EFBC1;
                continue;
            }
            0x5EFBC1 => {
                eax = 0x7FFFFFFF;
                pc = 0x5EFC5F;
                continue;
            }
            0x5EFBCB => {
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x5EFB9D; continue; }
                pc = 0x5EFBD0;
                continue;
            }
            0x5EFBD0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0x7FFFFFFF;
                fl_a = edx; fl_b = esi;
                if fl_a <= fl_b { pc = 0x5EFBF4; continue; }
                pc = 0x5EFBDA;
                continue;
            }
            0x5EFBDA => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EFBDF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5EFBDF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EFB6A, 0x5EFBDF);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x16));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EFBEF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5EFBEF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EFB6A, 0x5EFBEF);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                pc = 0x5EFC3F;
                continue;
            }
            0x5EFBF4 => {
                eax = self.m.r32(ebp.wrapping_sub(0x10));
                ecx = self.m.r32(eax.wrapping_add(0x10));
                fl_a = ecx; fl_b = ebx;
                if fl_a != fl_b { pc = 0x5EFC13; continue; }
                pc = 0x5EFBFE;
                continue;
            }
            0x5EFBFE => {
                eax = ebp.wrapping_sub(0x10);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EFC0E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d454c(&mut r) { self.gen_bt.push(0x5EFC0E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EFB6A, 0x5EFC0E);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x5EFC52;
                continue;
            }
            0x5EFC13 => {
                { let v = self.m.r32(eax.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x10);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1001; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EFC2D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5efb2a(&mut r) { self.gen_bt.push(0x5EFC2D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EFB6A, 0x5EFC2D);
                let addo = 0x20;
                esp = esp.wrapping_add(0x20);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = ebx;
                if fl_a != fl_b { pc = 0x5EFC4F; continue; }
                pc = 0x5EFC34;
                continue;
            }
            0x5EFC34 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EFC39);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5EFC39); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EFB6A, 0x5EFC39);
                self.m.w32(eax, (0x16));
                pc = 0x5EFC3F;
                continue;
            }
            0x5EFC3F => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(4)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5EFC4B; continue; }
                pc = 0x5EFC44;
                continue;
            }
            0x5EFC44 => {
                eax = self.m.r32(ebp.wrapping_sub(8));
                { let v = (self.m.r32(eax.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(eax.wrapping_add(0x70), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5EFC4B;
                continue;
            }
            0x5EFC4B => {
                eax = esi;
                pc = 0x5EFC5E;
                continue;
            }
            0x5EFC4F => {
                let addo = 0xFFFFFFFE;
                eax = eax.wrapping_add(0xFFFFFFFE);
                fl_a = eax; fl_b = addo;
                pc = 0x5EFC52;
                continue;
            }
            0x5EFC52 => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(4)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5EFC5E; continue; }
                pc = 0x5EFC57;
                continue;
            }
            0x5EFC57 => {
                ecx = self.m.r32(ebp.wrapping_sub(8));
                { let v = (self.m.r32(ecx.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(ecx.wrapping_add(0x70), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5EFC5E;
                continue;
            }
            0x5EFC5E => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5EFC5F;
                continue;
            }
            0x5EFC5F => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5efc62 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5efc62(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5EFC62, 0);
        let mut pc = 0x5EFC62u32;
        loop {
            match pc {
            0x5EFC62 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(0x6B1FF8);
                pc = 0x5EFC8D;
                continue;
            }
            0x5EFC6B => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EFC76);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ee584(&mut r) { self.gen_bt.push(0x5EFC76); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EFC62, 0x5EFC76);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5EFC8A; continue; }
                pc = 0x5EFC7D;
                continue;
            }
            0x5EFC7D => {
                eax = self.m.r32(esi);
                eax = (eax & !0xFF) | (((self.m.r8(edi.wrapping_add(eax.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x3D) & 0xFF);
                if fl_a == fl_b { pc = 0x5EFCA2; continue; }
                pc = 0x5EFC86;
                continue;
            }
            0x5EFC86 => {
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5EFCA2; continue; }
                pc = 0x5EFC8A;
                continue;
            }
            0x5EFC8A => {
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                pc = 0x5EFC8D;
                continue;
            }
            0x5EFC8D => {
                eax = self.m.r32(esi);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5EFC6B; continue; }
                pc = 0x5EFC93;
                continue;
            }
            0x5EFC93 => {
                eax = esi;
                fl_a = eax; fl_b = self.m.r32(0x6B1FF8);
                eax = eax.wrapping_sub(self.m.r32(0x6B1FF8));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5EFCA2 => {
                eax = esi;
                fl_a = eax; fl_b = self.m.r32(0x6B1FF8);
                eax = eax.wrapping_sub(self.m.r32(0x6B1FF8));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5efcaf (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5efcaf(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5EFCAF, 0);
        let mut pc = 0x5EFCAFu32;
        loop {
            match pc {
            0x5EFCAF => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi & edi; fl_b = 0;
                ecx = edi;
                if fl_a != 0 { pc = 0x5EFCBD; continue; }
                pc = 0x5EFCBB;
                continue;
            }
            0x5EFCBB => {
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5EFCBD => {
                fl_a = self.m.r32(edi); fl_b = eax;
                if fl_a == fl_b { pc = 0x5EFCCA; continue; }
                pc = 0x5EFCC1;
                continue;
            }
            0x5EFCC1 => {
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                fl_a = self.m.r32(ecx); fl_b = 0;
                if fl_a != fl_b { pc = 0x5EFCC1; continue; }
                pc = 0x5EFCCA;
                continue;
            }
            0x5EFCCA => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EFCD5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e036d(&mut r) { self.gen_bt.push(0x5EFCD5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EFCAF, 0x5EFCD5);
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp.wrapping_sub(4), (esi));
                if fl_a != 0 { pc = 0x5EFCE8; continue; }
                pc = 0x5EFCE0;
                continue;
            }
            0x5EFCE0 => {
                { let v = 9; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EFCE7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d22fd(&mut r) { self.gen_bt.push(0x5EFCE7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EFCAF, 0x5EFCE7);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5EFCE8;
                continue;
            }
            0x5EFCE8 => {
                eax = self.m.r32(edi);
                ebx = edi;
                pc = 0x5EFCFF;
                continue;
            }
            0x5EFCEE => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EFCF4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d5646(&mut r) { self.gen_bt.push(0x5EFCF4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EFCAF, 0x5EFCF4);
                self.m.w32(esi, (eax));
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                let addo = 4;
                ebx = ebx.wrapping_add(4);
                fl_a = ebx; fl_b = addo;
                eax = self.m.r32(ebx);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5EFCFF;
                continue;
            }
            0x5EFCFF => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5EFCEE; continue; }
                pc = 0x5EFD03;
                continue;
            }
            0x5EFD03 => {
                { let v = (self.m.r32(esi) & eax); self.m.w32(esi, v); }
                fl_a = self.m.r32(esi); fl_b = 0;
                eax = self.m.r32(ebp.wrapping_sub(4));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5efd0c (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5efd0c(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5EFD0C, 0);
        let mut pc = 0x5EFD0Cu32;
        loop {
            match pc {
            0x5EFD0C => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x14;
                esp = esp.wrapping_sub(0x14);
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = ebx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(0x10), (ebx));
                if fl_a != fl_b { pc = 0x5EFD3D; continue; }
                pc = 0x5EFD20;
                continue;
            }
            0x5EFD20 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EFD25);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5EFD25); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EFD0C, 0x5EFD25);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x16));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EFD35);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5EFD35); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EFD0C, 0x5EFD35);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5EFDA9;
                continue;
            }
            0x5EFD3D => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(eax);
                fl_a = esi; fl_b = ebx;
                self.m.w32(ebp.wrapping_sub(4), (esi));
                if fl_a == fl_b { pc = 0x5EFD9A; continue; }
                pc = 0x5EFD47;
                continue;
            }
            0x5EFD47 => {
                { let v = 0x3D; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EFD4F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1ee2(&mut r) { self.gen_bt.push(0x5EFD4F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EFD0C, 0x5EFD4F);
                fl_a = eax; fl_b = ebx;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp.wrapping_sub(0xC), (eax));
                if fl_a == fl_b { pc = 0x5EFD9A; continue; }
                pc = 0x5EFD58;
                continue;
            }
            0x5EFD58 => {
                fl_a = esi; fl_b = eax;
                if fl_a == fl_b { pc = 0x5EFD9A; continue; }
                pc = 0x5EFD5C;
                continue;
            }
            0x5EFD5C => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(eax.wrapping_add(1)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                eax = self.m.r32(0x6B1FF8);
                ecx = (ecx & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                fl_a = eax; fl_b = self.m.r32(0x6B1FFC);
                self.m.w32(ebp.wrapping_sub(8), (ecx));
                if fl_a != fl_b { pc = 0x5EFD80; continue; }
                pc = 0x5EFD74;
                continue;
            }
            0x5EFD74 => {
                edi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EFD7B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5efcaf(&mut r) { self.gen_bt.push(0x5EFD7B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EFD0C, 0x5EFD7B);
                self.m.w32(0x6B1FF8, (eax));
                pc = 0x5EFD80;
                continue;
            }
            0x5EFD80 => {
                fl_a = eax; fl_b = ebx;
                if fl_a != fl_b { pc = 0x5EFDE4; continue; }
                pc = 0x5EFD84;
                continue;
            }
            0x5EFD84 => {
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x5EFDAD; continue; }
                pc = 0x5EFD89;
                continue;
            }
            0x5EFD89 => {
                fl_a = self.m.r32(0x6B2000); fl_b = ebx;
                if fl_a == fl_b { pc = 0x5EFDAD; continue; }
                pc = 0x5EFD91;
                continue;
            }
            0x5EFD91 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EFD96);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ee59b(&mut r) { self.gen_bt.push(0x5EFD96); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EFD0C, 0x5EFD96);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5EFDE4; continue; }
                pc = 0x5EFD9A;
                continue;
            }
            0x5EFD9A => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EFD9F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5EFD9F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EFD0C, 0x5EFD9F);
                self.m.w32(eax, (0x16));
                pc = 0x5EFDA5;
                continue;
            }
            0x5EFDA5 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5EFDA8;
                continue;
            }
            0x5EFDA8 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5EFDA9;
                continue;
            }
            0x5EFDA9 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5EFDAD => {
                fl_a = self.m.r32(ebp.wrapping_sub(8)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5EFF51; continue; }
                pc = 0x5EFDB6;
                continue;
            }
            0x5EFDB6 => {
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EFDBD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e032d(&mut r) { self.gen_bt.push(0x5EFDBD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EFD0C, 0x5EFDBD);
                fl_a = eax; fl_b = ebx;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(0x6B1FF8, (eax));
                if fl_a == fl_b { pc = 0x5EFDA5; continue; }
                pc = 0x5EFDC7;
                continue;
            }
            0x5EFDC7 => {
                self.m.w32(eax, (ebx));
                fl_a = self.m.r32(0x6B2000); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5EFDE4; continue; }
                pc = 0x5EFDD1;
                continue;
            }
            0x5EFDD1 => {
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EFDD8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e032d(&mut r) { self.gen_bt.push(0x5EFDD8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EFD0C, 0x5EFDD8);
                fl_a = eax; fl_b = ebx;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(0x6B2000, (eax));
                if fl_a == fl_b { pc = 0x5EFDA5; continue; }
                pc = 0x5EFDE2;
                continue;
            }
            0x5EFDE2 => {
                self.m.w32(eax, (ebx));
                pc = 0x5EFDE4;
                continue;
            }
            0x5EFDE4 => {
                esi = self.m.r32(0x6B1FF8);
                fl_a = esi; fl_b = ebx;
                self.m.w32(ebp.wrapping_sub(0x14), (esi));
                if fl_a == fl_b { pc = 0x5EFDA5; continue; }
                pc = 0x5EFDF1;
                continue;
            }
            0x5EFDF1 => {
                edi = self.m.r32(ebp.wrapping_sub(0xC));
                fl_a = edi; fl_b = self.m.r32(ebp.wrapping_sub(4));
                edi = edi.wrapping_sub(self.m.r32(ebp.wrapping_sub(4)));
                { let v = self.m.r32(ebp.wrapping_sub(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EFDFF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5efc62(&mut r) { self.gen_bt.push(0x5EFDFF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EFD0C, 0x5EFDFF);
                edi = eax;
                fl_a = edi; fl_b = ebx;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5EFE58; continue; }
                pc = 0x5EFE06;
                continue;
            }
            0x5EFE06 => {
                fl_a = self.m.r32(esi); fl_b = ebx;
                if fl_a == fl_b { pc = 0x5EFE58; continue; }
                pc = 0x5EFE0A;
                continue;
            }
            0x5EFE0A => {
                esi = esi.wrapping_add(edi.wrapping_mul(4));
                { let v = self.m.r32(esi); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EFE14);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EFE14); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EFD0C, 0x5EFE14);
                fl_a = self.m.r32(ebp.wrapping_sub(8)); fl_b = ebx;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a != fl_b { pc = 0x5EFE35; continue; }
                pc = 0x5EFE1A;
                continue;
            }
            0x5EFE1A => {
                eax = self.m.r32(ebp.wrapping_sub(4));
                self.m.w32(esi, (eax));
                eax = self.m.r32(ebp.wrapping_add(8));
                self.m.w32(eax, (ebx));
                pc = 0x5EFEAB;
                continue;
            }
            0x5EFE29 => {
                eax = self.m.r32(esi.wrapping_add(4));
                self.m.w32(esi, (eax));
                eax = self.m.r32(ebp.wrapping_sub(0x14));
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = 0;
                esi = eax.wrapping_add(edi.wrapping_mul(4));
                pc = 0x5EFE35;
                continue;
            }
            0x5EFE35 => {
                fl_a = self.m.r32(esi); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5EFE29; continue; }
                pc = 0x5EFE39;
                continue;
            }
            0x5EFE39 => {
                fl_a = edi; fl_b = 0x3FFFFFFF;
                if fl_a >= fl_b { pc = 0x5EFEAB; continue; }
                pc = 0x5EFE41;
                continue;
            }
            0x5EFE41 => {
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(0x6B1FF8); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EFE4F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e0400(&mut r) { self.gen_bt.push(0x5EFE4F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EFD0C, 0x5EFE4F);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5EFEAB; continue; }
                pc = 0x5EFE56;
                continue;
            }
            0x5EFE56 => {
                pc = 0x5EFEA6;
                continue;
            }
            0x5EFE58 => {
                fl_a = self.m.r32(ebp.wrapping_sub(8)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5EFF43; continue; }
                pc = 0x5EFE61;
                continue;
            }
            0x5EFE61 => {
                fl_a = edi; fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5EFE67; continue; }
                pc = 0x5EFE65;
                continue;
            }
            0x5EFE65 => {
                fl_a = 0; fl_b = edi;
                edi = 0u32.wrapping_sub(edi);
                pc = 0x5EFE67;
                continue;
            }
            0x5EFE67 => {
                eax = edi.wrapping_add(2);
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5EFDA5; continue; }
                pc = 0x5EFE72;
                continue;
            }
            0x5EFE72 => {
                fl_a = eax; fl_b = 0x3FFFFFFF;
                if fl_a >= fl_b { pc = 0x5EFDA5; continue; }
                pc = 0x5EFE7D;
                continue;
            }
            0x5EFE7D => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(0x6B1FF8); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EFE8B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e0400(&mut r) { self.gen_bt.push(0x5EFE8B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EFD0C, 0x5EFE8B);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5EFDA5; continue; }
                pc = 0x5EFE96;
                continue;
            }
            0x5EFE96 => {
                edx = self.m.r32(ebp.wrapping_sub(4));
                ecx = eax.wrapping_add(edi.wrapping_mul(4));
                self.m.w32(ecx, (edx));
                self.m.w32(ecx.wrapping_add(4), (ebx));
                ecx = self.m.r32(ebp.wrapping_add(8));
                self.m.w32(ecx, (ebx));
                pc = 0x5EFEA6;
                continue;
            }
            0x5EFEA6 => {
                self.m.w32(0x6B1FF8, (eax));
                pc = 0x5EFEAB;
                continue;
            }
            0x5EFEAB => {
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x5EFF28; continue; }
                pc = 0x5EFEB0;
                continue;
            }
            0x5EFEB0 => {
                esi = self.m.r32(ebp.wrapping_sub(4));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EFEBB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9670(&mut r) { self.gen_bt.push(0x5EFEBB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EFD0C, 0x5EFEBB);
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EFEC4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e036d(&mut r) { self.gen_bt.push(0x5EFEC4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EFD0C, 0x5EFEC4);
                edi = eax;
                fl_a = edi; fl_b = ebx;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == fl_b { pc = 0x5EFF28; continue; }
                pc = 0x5EFECC;
                continue;
            }
            0x5EFECC => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EFED3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9670(&mut r) { self.gen_bt.push(0x5EFED3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EFD0C, 0x5EFED3);
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EFEDD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d147c(&mut r) { self.gen_bt.push(0x5EFEDD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EFD0C, 0x5EFEDD);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5EFEF1; continue; }
                pc = 0x5EFEE4;
                continue;
            }
            0x5EFEE4 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EFEEE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1032(&mut r) { self.gen_bt.push(0x5EFEEE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EFD0C, 0x5EFEEE);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                pc = 0x5EFEF1;
                continue;
            }
            0x5EFEF1 => {
                ecx = self.m.r32(ebp.wrapping_sub(8));
                eax = edi;
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                let addo = self.m.r32(ebp.wrapping_sub(0xC));
                eax = eax.wrapping_add(self.m.r32(ebp.wrapping_sub(0xC)));
                fl_a = eax; fl_b = addo;
                self.m.w8(eax, ((ebx & 0xFF)) as u8);
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                ecx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                ecx = !ecx;
                ecx = ecx & eax;
                fl_a = ecx; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A230);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EFF0E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5EFF0E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EFD0C, 0x5EFF0E);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5EFF21; continue; }
                pc = 0x5EFF12;
                continue;
            }
            0x5EFF12 => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x10)) | 0xFFFFFFFF); self.m.w32(ebp.wrapping_sub(0x10), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x10)); fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EFF1B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5EFF1B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EFD0C, 0x5EFF1B);
                self.m.w32(eax, (0x2A));
                pc = 0x5EFF21;
                continue;
            }
            0x5EFF21 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EFF27);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EFF27); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EFD0C, 0x5EFF27);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5EFF28;
                continue;
            }
            0x5EFF28 => {
                fl_a = self.m.r32(ebp.wrapping_sub(8)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x5EFF3B; continue; }
                pc = 0x5EFF2D;
                continue;
            }
            0x5EFF2D => {
                { let v = self.m.r32(ebp.wrapping_sub(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EFF35);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EFF35); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EFD0C, 0x5EFF35);
                eax = self.m.r32(ebp.wrapping_add(8));
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax, (ebx));
                pc = 0x5EFF3B;
                continue;
            }
            0x5EFF3B => {
                eax = self.m.r32(ebp.wrapping_sub(0x10));
                pc = 0x5EFDA8;
                continue;
            }
            0x5EFF43 => {
                { let v = self.m.r32(ebp.wrapping_sub(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EFF4B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EFF4B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EFD0C, 0x5EFF4B);
                eax = self.m.r32(ebp.wrapping_add(8));
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax, (ebx));
                pc = 0x5EFF51;
                continue;
            }
            0x5EFF51 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5EFDA8;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5effaa (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5effaa(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5EFFAA, 0);
        let mut pc = 0x5EFFAAu32;
        loop {
            match pc {
            0x5EFFAA => {
                pc = self.m.r32(0x61A2B4);
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5effb0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5effb0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5EFFB0, 0);
        let mut pc = 0x5EFFB0u32;
        loop {
            match pc {
            0x5EFFB0 => {
                pc = self.m.r32(0x61A19C);
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5effb6 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5effb6(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5EFFB6, 0);
        let mut pc = 0x5EFFB6u32;
        loop {
            match pc {
            0x5EFFB6 => {
                pc = self.m.r32(0x61A118);
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5effbc (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5effbc(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5EFFBC, 0);
        let mut pc = 0x5EFFBCu32;
        loop {
            match pc {
            0x5EFFBC => {
                pc = self.m.r32(0x61A140);
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5effc2 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5effc2(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5EFFC2, 0);
        let mut pc = 0x5EFFC2u32;
        loop {
            match pc {
            0x5EFFC2 => {
                pc = self.m.r32(0x61A144);
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5effc8 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5effc8(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5EFFC8, 0);
        let mut pc = 0x5EFFC8u32;
        loop {
            match pc {
            0x5EFFC8 => {
                pc = self.m.r32(0x61A23C);
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5ee130: the hand-written shim `sh_alldvrm`, below the caller's stack (it may enter
    /// transliterated code again)
    pub(in crate::wa) fn f_5ee130(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let sp_save = self.gen_sp;
        self.gen_sp = r.esp;
        let res = self.sh_alldvrm(r);
        self.gen_sp = sp_save;
        res
    }

}
