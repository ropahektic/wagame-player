//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x5e800c (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e800c(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E800C, 0);
        let mut pc = 0x5E800Cu32;
        loop {
            match pc {
            0x5E800C => {
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x681A88; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8018);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99ac(&mut r) { self.gen_bt.push(0x5E8018); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E800C, 0x5E8018);
                edi = self.m.r32(ebp.wrapping_add(0x10));
                ebx = self.m.r32(ebp.wrapping_add(8));
                fl_a = self.m.r32(edi.wrapping_add(4)); fl_b = 0x80;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5E802D; continue; }
                pc = 0x5E8027;
                continue;
            }
            0x5E8027 => {
                esi = (((self.m.r8(ebx.wrapping_add(8)) as u32) as u8 as i8 as i32) as u32);
                pc = 0x5E8030;
                continue;
            }
            0x5E802D => {
                esi = self.m.r32(ebx.wrapping_add(8));
                pc = 0x5E8030;
                continue;
            }
            0x5E8030 => {
                self.m.w32(ebp.wrapping_sub(0x1C), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8038);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcd75(&mut r) { self.gen_bt.push(0x5E8038); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E800C, 0x5E8038);
                let addo = 0x90;
                eax = eax.wrapping_add(0x90);
                fl_a = eax; fl_b = addo;
                { let v = (self.m.r32(eax).wrapping_add(1)); self.m.w32(eax, v); }
                fl_a = self.m.r32(eax); fl_b = 0;
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                pc = 0x5E8043;
                continue;
            }
            0x5E8043 => {
                fl_a = esi; fl_b = self.m.r32(ebp.wrapping_add(0x14));
                if fl_a == fl_b { pc = 0x5E80AD; continue; }
                pc = 0x5E8048;
                continue;
            }
            0x5E8048 => {
                fl_a = esi; fl_b = 0xFFFFFFFF;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5E8052; continue; }
                pc = 0x5E804D;
                continue;
            }
            0x5E804D => {
                fl_a = esi; fl_b = self.m.r32(edi.wrapping_add(4));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5E8057; continue; }
                pc = 0x5E8052;
                continue;
            }
            0x5E8052 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8057);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e049c(&mut r) { self.gen_bt.push(0x5E8057); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E800C, 0x5E8057);
                pc = 0x5E8057;
                continue;
            }
            0x5E8057 => {
                eax = esi;
                fl_c = ((eax as u64) >> (32 - 3)) as u32 & 1;
                eax = eax.wrapping_shl(3 & 31);
                fl_a = eax; fl_b = 0;
                ecx = self.m.r32(edi.wrapping_add(8));
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                esi = self.m.r32(ecx);
                self.m.w32(ebp.wrapping_sub(0x20), (esi));
                self.m.w32(ebp.wrapping_sub(4), (1));
                fl_a = self.m.r32(ecx.wrapping_add(4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5E8088; continue; }
                pc = 0x5E8073;
                continue;
            }
            0x5E8073 => {
                self.m.w32(ebx.wrapping_add(8), (esi));
                { let v = 0x103; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(edi.wrapping_add(8));
                { let v = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8088);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e8be0(&mut r) { self.gen_bt.push(0x5E8088); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E800C, 0x5E8088);
                pc = 0x5E8088;
                continue;
            }
            0x5E8088 => {
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                pc = 0x5E80A8;
                continue;
            }
            0x5E80A8 => {
                self.m.w32(ebp.wrapping_sub(0x1C), (esi));
                pc = 0x5E8043;
                continue;
            }
            0x5E80AD => {
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFE));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E80B9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e80d2(&mut r) { self.gen_bt.push(0x5E80B9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E800C, 0x5E80B9);
                fl_a = esi; fl_b = self.m.r32(ebp.wrapping_add(0x14));
                if fl_a == fl_b { pc = 0x5E80C3; continue; }
                pc = 0x5E80BE;
                continue;
            }
            0x5E80BE => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E80C3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e049c(&mut r) { self.gen_bt.push(0x5E80C3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E800C, 0x5E80C3);
                pc = 0x5E80C3;
                continue;
            }
            0x5E80C3 => {
                self.m.w32(ebx.wrapping_add(8), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E80CB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99f1(&mut r) { self.gen_bt.push(0x5E80CB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E800C, 0x5E80CB);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5e80d2 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e80d2(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E80D2, 0);
        let mut pc = 0x5E80D2u32;
        loop {
            match pc {
            0x5E80D2 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E80D7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcd75(&mut r) { self.gen_bt.push(0x5E80D7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E80D2, 0x5E80D7);
                fl_a = self.m.r32(eax.wrapping_add(0x90)); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5E80EC; continue; }
                pc = 0x5E80E0;
                continue;
            }
            0x5E80E0 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E80E5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcd75(&mut r) { self.gen_bt.push(0x5E80E5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E80D2, 0x5E80E5);
                let addo = 0x90;
                eax = eax.wrapping_add(0x90);
                fl_a = eax; fl_b = addo;
                { let v = (self.m.r32(eax).wrapping_sub(1)); self.m.w32(eax, v); }
                fl_a = self.m.r32(eax); fl_b = 0;
                pc = 0x5E80EC;
                continue;
            }
            0x5E80EC => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5e8132 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e8132(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E8132, 0);
        let mut pc = 0x5E8132u32;
        loop {
            match pc {
            0x5E8132 => {
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x681AB0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E813E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99ac(&mut r) { self.gen_bt.push(0x5E813E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E8132, 0x5E813E);
                ecx = self.m.r32(ebp.wrapping_add(8));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5E816F; continue; }
                pc = 0x5E8145;
                continue;
            }
            0x5E8145 => {
                fl_a = self.m.r32(ecx); fl_b = 0xE06D7363;
                if fl_a != fl_b { pc = 0x5E816F; continue; }
                pc = 0x5E814D;
                continue;
            }
            0x5E814D => {
                eax = self.m.r32(ecx.wrapping_add(0x1C));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E816F; continue; }
                pc = 0x5E8154;
                continue;
            }
            0x5E8154 => {
                eax = self.m.r32(eax.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E816F; continue; }
                pc = 0x5E815B;
                continue;
            }
            0x5E815B => {
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ecx.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8168);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8d01(&mut r) { self.gen_bt.push(0x5E8168); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E8132, 0x5E8168);
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFE));
                pc = 0x5E816F;
                continue;
            }
            0x5E816F => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8174);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99f1(&mut r) { self.gen_bt.push(0x5E8174); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E8132, 0x5E8174);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5e8186 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e8186(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E8186, 0);
        let mut pc = 0x5E8186u32;
        loop {
            match pc {
            0x5E8186 => {
                ecx = self.m.r32(esp.wrapping_add(8));
                eax = self.m.r32(ecx);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(8));
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(ecx.wrapping_add(4)); fl_b = 0;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5E81A9; continue; }
                pc = 0x5E8199;
                continue;
            }
            0x5E8199 => {
                edx = self.m.r32(ecx.wrapping_add(4));
                ecx = self.m.r32(ecx.wrapping_add(8));
                esi = self.m.r32(edx.wrapping_add(esi.wrapping_mul(1)));
                ecx = self.m.r32(esi.wrapping_add(ecx.wrapping_mul(1)));
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                pc = 0x5E81A9;
                continue;
            }
            0x5E81A9 => {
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

    /// WA 0x5e81be (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e81be(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E81BE, 0);
        let mut pc = 0x5E81BEu32;
        loop {
            match pc {
            0x5E0450 => {
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x681788; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E045C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99ac(&mut r) { self.gen_bt.push(0x5E045C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E81BE, 0x5E045C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0461);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcd75(&mut r) { self.gen_bt.push(0x5E0461); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E81BE, 0x5E0461);
                eax = self.m.r32(eax.wrapping_add(0x78));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E047E; continue; }
                pc = 0x5E0468;
                continue;
            }
            0x5E0468 => {
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E046E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E046E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E81BE, 0x5E046E);
                pc = 0x5E0477;
                continue;
            }
            0x5E0477 => {
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFE));
                pc = 0x5E047E;
                continue;
            }
            0x5E047E => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0483);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8b76(&mut r) { self.gen_bt.push(0x5E0483); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E81BE, 0x5E0483);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0488);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99f1(&mut r) { self.gen_bt.push(0x5E0488); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E81BE, 0x5E0488);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5E81BE => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x5E81D2; continue; }
                pc = 0x5E81C8;
                continue;
            }
            0x5E81C8 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E81CD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e049c(&mut r) { self.gen_bt.push(0x5E81CD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E81BE, 0x5E81CD);
                pc = 0x5E0450;
                continue;
            }
            0x5E81D2 => {
                { let v = (self.m.r32(ebp.wrapping_sub(8)) & 0); self.m.w32(ebp.wrapping_sub(8), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(8)); fl_b = 0;
                fl_a = self.m.r32(edi); fl_b = 0;
                self.m.w8(ebp.wrapping_sub(1), (0) as u8);
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5E8232; continue; }
                pc = 0x5E81DF;
                continue;
            }
            0x5E81DF => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5E81E1;
                continue;
            }
            0x5E81E1 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                eax = self.m.r32(eax.wrapping_add(0x1C));
                eax = self.m.r32(eax.wrapping_add(0xC));
                ebx = self.m.r32(eax);
                fl_a = ebx & ebx; fl_b = 0;
                esi = eax.wrapping_add(4);
                if (fl_a as i32) <= 0 { pc = 0x5E8226; continue; }
                pc = 0x5E81F3;
                continue;
            }
            0x5E81F3 => {
                eax = self.m.r32(ebp.wrapping_sub(8));
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0xC), (eax));
                pc = 0x5E81FC;
                continue;
            }
            0x5E81FC => {
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = self.m.r32(ecx.wrapping_add(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi.wrapping_add(4));
                let addo = self.m.r32(ebp.wrapping_sub(0xC));
                eax = eax.wrapping_add(self.m.r32(ebp.wrapping_sub(0xC)));
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8211);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e7f6c(&mut r) { self.gen_bt.push(0x5E8211); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E81BE, 0x5E8211);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5E8222; continue; }
                pc = 0x5E8218;
                continue;
            }
            0x5E8218 => {
                ebx = ebx.wrapping_sub(1);
                fl_a = ebx; fl_b = 0;
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x5E81FC; continue; }
                pc = 0x5E8220;
                continue;
            }
            0x5E8220 => {
                pc = 0x5E8226;
                continue;
            }
            0x5E8222 => {
                self.m.w8(ebp.wrapping_sub(1), (1) as u8);
                pc = 0x5E8226;
                continue;
            }
            0x5E8226 => {
                { let v = (self.m.r32(ebp.wrapping_sub(8)).wrapping_add(1)); self.m.w32(ebp.wrapping_sub(8), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(8)); fl_b = 0;
                eax = self.m.r32(ebp.wrapping_sub(8));
                fl_a = eax; fl_b = self.m.r32(edi);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5E81E1; continue; }
                pc = 0x5E8230;
                continue;
            }
            0x5E8230 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5E8232;
                continue;
            }
            0x5E8232 => {
                eax = (eax & !0xFF) | (((self.m.r8(ebp.wrapping_sub(1)) as u32)) & 0xFF);
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5e8237 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e8237(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E8237, 0);
        let mut pc = 0x5E8237u32;
        loop {
            match pc {
            0x5E0450 => {
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x681788; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E045C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99ac(&mut r) { self.gen_bt.push(0x5E045C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E8237, 0x5E045C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0461);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcd75(&mut r) { self.gen_bt.push(0x5E0461); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E8237, 0x5E0461);
                eax = self.m.r32(eax.wrapping_add(0x78));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E047E; continue; }
                pc = 0x5E0468;
                continue;
            }
            0x5E0468 => {
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E046E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E046E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E8237, 0x5E046E);
                pc = 0x5E0477;
                continue;
            }
            0x5E0477 => {
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFE));
                pc = 0x5E047E;
                continue;
            }
            0x5E047E => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0483);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8b76(&mut r) { self.gen_bt.push(0x5E0483); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E8237, 0x5E0483);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0488);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99f1(&mut r) { self.gen_bt.push(0x5E0488); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E8237, 0x5E0488);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5E8237 => {
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x609C95;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8243);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d95ad(&mut r) { self.gen_bt.push(0x5E8243); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E8237, 0x5E8243);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8248);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcd75(&mut r) { self.gen_bt.push(0x5E8248); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E8237, 0x5E8248);
                fl_a = self.m.r32(eax.wrapping_add(0x94)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5E8256; continue; }
                pc = 0x5E8251;
                continue;
            }
            0x5E8251 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8256);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e049c(&mut r) { self.gen_bt.push(0x5E8256); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E8237, 0x5E8256);
                pc = 0x5E8256;
                continue;
            }
            0x5E8256 => {
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E825F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e0489(&mut r) { self.gen_bt.push(0x5E825F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E8237, 0x5E825F);
                { let v = (self.m.r32(ebp.wrapping_sub(4)) | 0xFFFFFFFF); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                pc = 0x5E0450;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5e8280 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e8280(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E8280, 0);
        let mut pc = 0x5E8280u32;
        loop {
            match pc {
            0x5E8280 => {
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x681B28; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E828C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99ac(&mut r) { self.gen_bt.push(0x5E828C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E8280, 0x5E828C);
                ebx = ecx;
                edi = self.m.r32(ebp.wrapping_add(0xC));
                esi = self.m.r32(ebp.wrapping_add(8));
                self.m.w32(ebp.wrapping_sub(0x1C), (ebx));
                { let v = (self.m.r32(ebp.wrapping_sub(0x34)) & 0); self.m.w32(ebp.wrapping_sub(0x34), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x34)); fl_b = 0;
                eax = self.m.r32(edi.wrapping_sub(4));
                self.m.w32(ebp.wrapping_sub(0x24), (eax));
                { let v = self.m.r32(esi.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x3C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E82AD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8fbf(&mut r) { self.gen_bt.push(0x5E82AD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E8280, 0x5E82AD);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp.wrapping_sub(0x28), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E82B7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcd75(&mut r) { self.gen_bt.push(0x5E82B7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E8280, 0x5E82B7);
                eax = self.m.r32(eax.wrapping_add(0x88));
                self.m.w32(ebp.wrapping_sub(0x2C), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E82C5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcd75(&mut r) { self.gen_bt.push(0x5E82C5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E8280, 0x5E82C5);
                eax = self.m.r32(eax.wrapping_add(0x8C));
                self.m.w32(ebp.wrapping_sub(0x30), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E82D3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcd75(&mut r) { self.gen_bt.push(0x5E82D3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E8280, 0x5E82D3);
                self.m.w32(eax.wrapping_add(0x88), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E82DE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcd75(&mut r) { self.gen_bt.push(0x5E82DE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E8280, 0x5E82DE);
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                self.m.w32(eax.wrapping_add(0x8C), (ecx));
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                self.m.w32(ebp.wrapping_add(0x10), (eax));
                self.m.w32(ebp.wrapping_sub(4), (eax));
                { let v = self.m.r32(ebp.wrapping_add(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8304);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9054(&mut r) { self.gen_bt.push(0x5E8304); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E8280, 0x5E8304);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                self.m.w32(ebp.wrapping_sub(0x1C), (eax));
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                pc = 0x5E837F;
                continue;
            }
            0x5E837F => {
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFE));
                self.m.w32(ebp.wrapping_add(0x10), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8392);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e83a6(&mut r) { self.gen_bt.push(0x5E8392); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E8280, 0x5E8392);
                eax = self.m.r32(ebp.wrapping_sub(0x1C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E839A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99f1(&mut r) { self.gen_bt.push(0x5E839A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E8280, 0x5E839A);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5e83a6 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e83a6(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E83A6, 0);
        let mut pc = 0x5E83A6u32;
        loop {
            match pc {
            0x5E83A6 => {
                eax = self.m.r32(ebp.wrapping_sub(0x24));
                self.m.w32(edi.wrapping_sub(4), (eax));
                { let v = self.m.r32(ebp.wrapping_sub(0x28)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E83B4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9008(&mut r) { self.gen_bt.push(0x5E83B4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E83A6, 0x5E83B4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E83BA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcd75(&mut r) { self.gen_bt.push(0x5E83BA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E83A6, 0x5E83BA);
                ecx = self.m.r32(ebp.wrapping_sub(0x2C));
                self.m.w32(eax.wrapping_add(0x88), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E83C8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcd75(&mut r) { self.gen_bt.push(0x5E83C8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E83A6, 0x5E83C8);
                ecx = self.m.r32(ebp.wrapping_sub(0x30));
                self.m.w32(eax.wrapping_add(0x8C), (ecx));
                fl_a = self.m.r32(esi); fl_b = 0xE06D7363;
                if fl_a != fl_b { pc = 0x5E841B; continue; }
                pc = 0x5E83D9;
                continue;
            }
            0x5E83D9 => {
                fl_a = self.m.r32(esi.wrapping_add(0x10)); fl_b = 3;
                if fl_a != fl_b { pc = 0x5E841B; continue; }
                pc = 0x5E83DF;
                continue;
            }
            0x5E83DF => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                fl_a = eax; fl_b = 0x19930520;
                if fl_a == fl_b { pc = 0x5E83F7; continue; }
                pc = 0x5E83E9;
                continue;
            }
            0x5E83E9 => {
                fl_a = eax; fl_b = 0x19930521;
                if fl_a == fl_b { pc = 0x5E83F7; continue; }
                pc = 0x5E83F0;
                continue;
            }
            0x5E83F0 => {
                fl_a = eax; fl_b = 0x19930522;
                if fl_a != fl_b { pc = 0x5E841B; continue; }
                pc = 0x5E83F7;
                continue;
            }
            0x5E83F7 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x34)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5E841B; continue; }
                pc = 0x5E83FD;
                continue;
            }
            0x5E83FD => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x1C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5E841B; continue; }
                pc = 0x5E8403;
                continue;
            }
            0x5E8403 => {
                { let v = self.m.r32(esi.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E840B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8fe7(&mut r) { self.gen_bt.push(0x5E840B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E83A6, 0x5E840B);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E841B; continue; }
                pc = 0x5E8410;
                continue;
            }
            0x5E8410 => {
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8419);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e8132(&mut r) { self.gen_bt.push(0x5E8419); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E83A6, 0x5E8419);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5E841B;
                continue;
            }
            0x5E841B => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5e841c (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e841c(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E841C, 0);
        let mut pc = 0x5E841Cu32;
        loop {
            match pc {
            0x5E841C => {
                { let v = 0xC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x681B50; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8428);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99ac(&mut r) { self.gen_bt.push(0x5E8428); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E841C, 0x5E8428);
                edx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x1C), (edx));
                eax = self.m.r32(ebp.wrapping_add(0x10));
                ecx = self.m.r32(eax.wrapping_add(4));
                fl_a = ecx; fl_b = edx;
                if fl_a == fl_b { pc = 0x5E8593; continue; }
                pc = 0x5E843B;
                continue;
            }
            0x5E843B => {
                fl_a = (((self.m.r8(ecx.wrapping_add(8)) as u32)) & 0xFF); fl_b = (((edx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5E8593; continue; }
                pc = 0x5E8444;
                continue;
            }
            0x5E8444 => {
                ecx = self.m.r32(eax.wrapping_add(8));
                fl_a = ecx; fl_b = edx;
                if fl_a != fl_b { pc = 0x5E8457; continue; }
                pc = 0x5E844B;
                continue;
            }
            0x5E844B => {
                fl_a = self.m.r32(eax) & 0x80000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5E8593; continue; }
                pc = 0x5E8457;
                continue;
            }
            0x5E8457 => {
                eax = self.m.r32(eax);
                esi = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x5E8464; continue; }
                pc = 0x5E8460;
                continue;
            }
            0x5E8460 => {
                esi = ecx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0xC);
                pc = 0x5E8464;
                continue;
            }
            0x5E8464 => {
                self.m.w32(ebp.wrapping_sub(4), (edx));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = (((eax & 0xFF) & 8) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E84B0; continue; }
                pc = 0x5E846F;
                continue;
            }
            0x5E846F => {
                edi = self.m.r32(ebp.wrapping_add(8));
                { let v = self.m.r32(edi.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E847A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5eddcb(&mut r) { self.gen_bt.push(0x5E847A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E841C, 0x5E847A);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E8576; continue; }
                pc = 0x5E8484;
                continue;
            }
            0x5E8484 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E848B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5eddcb(&mut r) { self.gen_bt.push(0x5E848B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E841C, 0x5E848B);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E8576; continue; }
                pc = 0x5E8495;
                continue;
            }
            0x5E8495 => {
                eax = self.m.r32(edi.wrapping_add(0x18));
                self.m.w32(esi, (eax));
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                let addo = 8;
                ecx = ecx.wrapping_add(8);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5E84A1;
                continue;
            }
            0x5E84A1 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E84A7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e8186(&mut r) { self.gen_bt.push(0x5E84A7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E841C, 0x5E84A7);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi, (eax));
                pc = 0x5E857B;
                continue;
            }
            0x5E84B0 => {
                edi = self.m.r32(ebp.wrapping_add(0x14));
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = self.m.r32(eax.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = (((self.m.r8(edi) as u32) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E8505; continue; }
                pc = 0x5E84BD;
                continue;
            }
            0x5E84BD => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E84C2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5eddcb(&mut r) { self.gen_bt.push(0x5E84C2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E841C, 0x5E84C2);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E8576; continue; }
                pc = 0x5E84CC;
                continue;
            }
            0x5E84CC => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E84D3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5eddcb(&mut r) { self.gen_bt.push(0x5E84D3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E841C, 0x5E84D3);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E8576; continue; }
                pc = 0x5E84DD;
                continue;
            }
            0x5E84DD => {
                { let v = self.m.r32(edi.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = self.m.r32(eax.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E84EC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3f30(&mut r) { self.gen_bt.push(0x5E84EC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E841C, 0x5E84EC);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = self.m.r32(edi.wrapping_add(0x14)); fl_b = 4;
                if fl_a != fl_b { pc = 0x5E857B; continue; }
                pc = 0x5E84F9;
                continue;
            }
            0x5E84F9 => {
                eax = self.m.r32(esi);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E857B; continue; }
                pc = 0x5E84FF;
                continue;
            }
            0x5E84FF => {
                let addo = 8;
                edi = edi.wrapping_add(8);
                fl_a = edi; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5E84A1;
                continue;
            }
            0x5E8505 => {
                fl_a = self.m.r32(edi.wrapping_add(0x18)); fl_b = edx;
                if fl_a != fl_b { pc = 0x5E8542; continue; }
                pc = 0x5E850A;
                continue;
            }
            0x5E850A => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E850F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5eddcb(&mut r) { self.gen_bt.push(0x5E850F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E841C, 0x5E850F);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E8576; continue; }
                pc = 0x5E8515;
                continue;
            }
            0x5E8515 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E851C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5eddcb(&mut r) { self.gen_bt.push(0x5E851C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E841C, 0x5E851C);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E8576; continue; }
                pc = 0x5E8522;
                continue;
            }
            0x5E8522 => {
                { let v = self.m.r32(edi.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 8;
                edi = edi.wrapping_add(8);
                fl_a = edi; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = self.m.r32(eax.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8534);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e8186(&mut r) { self.gen_bt.push(0x5E8534); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E841C, 0x5E8534);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E853D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3f30(&mut r) { self.gen_bt.push(0x5E853D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E841C, 0x5E853D);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x5E857B;
                continue;
            }
            0x5E8542 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8547);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5eddcb(&mut r) { self.gen_bt.push(0x5E8547); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E841C, 0x5E8547);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E8576; continue; }
                pc = 0x5E854D;
                continue;
            }
            0x5E854D => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8554);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5eddcb(&mut r) { self.gen_bt.push(0x5E8554); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E841C, 0x5E8554);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E8576; continue; }
                pc = 0x5E855A;
                continue;
            }
            0x5E855A => {
                { let v = self.m.r32(edi.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8562);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5eddcb(&mut r) { self.gen_bt.push(0x5E8562); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E841C, 0x5E8562);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E8576; continue; }
                pc = 0x5E8567;
                continue;
            }
            0x5E8567 => {
                fl_a = (((self.m.r8(edi) as u32) & 4) & 0xFF); fl_b = 0;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x1C), (eax));
                pc = 0x5E857B;
                continue;
            }
            0x5E8576 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E857B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e049c(&mut r) { self.gen_bt.push(0x5E857B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E841C, 0x5E857B);
                pc = 0x5E857B;
                continue;
            }
            0x5E857B => {
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFE));
                eax = self.m.r32(ebp.wrapping_sub(0x1C));
                pc = 0x5E8595;
                continue;
            }
            0x5E8593 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5E8595;
                continue;
            }
            0x5E8595 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E859A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99f1(&mut r) { self.gen_bt.push(0x5E859A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E841C, 0x5E859A);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5e859b (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e859b(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E859B, 0);
        let mut pc = 0x5E859Bu32;
        loop {
            match pc {
            0x5E859B => {
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x681B70; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E85A7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99ac(&mut r) { self.gen_bt.push(0x5E85A7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E859B, 0x5E85A7);
                eax = self.m.r32(ebp.wrapping_add(0x10));
                fl_a = self.m.r32(eax) & 0x80000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5E85B7; continue; }
                pc = 0x5E85B2;
                continue;
            }
            0x5E85B2 => {
                ebx = self.m.r32(ebp.wrapping_add(0xC));
                pc = 0x5E85C1;
                continue;
            }
            0x5E85B7 => {
                ecx = self.m.r32(eax.wrapping_add(8));
                edx = self.m.r32(ebp.wrapping_add(0xC));
                ebx = ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0xC);
                pc = 0x5E85C1;
                continue;
            }
            0x5E85C1 => {
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                esi = self.m.r32(ebp.wrapping_add(0x14));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E85D6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e841c(&mut r) { self.gen_bt.push(0x5E85D6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E859B, 0x5E85D6);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E85FB; continue; }
                pc = 0x5E85DC;
                continue;
            }
            0x5E85DC => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5E8613; continue; }
                pc = 0x5E85DF;
                continue;
            }
            0x5E85DF => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(edi.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E85ED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e8186(&mut r) { self.gen_bt.push(0x5E85ED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E859B, 0x5E85ED);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E85F9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8d01(&mut r) { self.gen_bt.push(0x5E85F9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E859B, 0x5E85F9);
                pc = 0x5E8613;
                continue;
            }
            0x5E85FB => {
                eax = esi.wrapping_add(8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(edi.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8607);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e8186(&mut r) { self.gen_bt.push(0x5E8607); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E859B, 0x5E8607);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8613);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8d01(&mut r) { self.gen_bt.push(0x5E8613); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E859B, 0x5E8613);
                pc = 0x5E8613;
                continue;
            }
            0x5E8613 => {
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFE));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E861F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99f1(&mut r) { self.gen_bt.push(0x5E861F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E859B, 0x5E861F);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5e862c (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e862c(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E862C, 0);
        let mut pc = 0x5E862Cu32;
        loop {
            match pc {
            0x5E862C => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = self.m.r32(ebp.wrapping_add(0x18)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5E8645; continue; }
                pc = 0x5E8635;
                continue;
            }
            0x5E8635 => {
                { let v = self.m.r32(ebp.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8642);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e859b(&mut r) { self.gen_bt.push(0x5E8642); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E862C, 0x5E8642);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x5E8645;
                continue;
            }
            0x5E8645 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x20)); fl_b = 0;
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x5E8651; continue; }
                pc = 0x5E864E;
                continue;
            }
            0x5E864E => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5E8654;
                continue;
            }
            0x5E8651 => {
                { let v = self.m.r32(ebp.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5E8654;
                continue;
            }
            0x5E8654 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8659);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8d08(&mut r) { self.gen_bt.push(0x5E8659); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E862C, 0x5E8659);
                { let v = self.m.r32(edi); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8667);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e800c(&mut r) { self.gen_bt.push(0x5E8667); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E862C, 0x5E8667);
                eax = self.m.r32(edi.wrapping_add(4));
                { let v = 0x100; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(8), (eax));
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebx.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8688);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e8280(&mut r) { self.gen_bt.push(0x5E8688); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E862C, 0x5E8688);
                let addo = 0x28;
                esp = esp.wrapping_add(0x28);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E8696; continue; }
                pc = 0x5E868F;
                continue;
            }
            0x5E868F => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8696);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8cd1(&mut r) { self.gen_bt.push(0x5E8696); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E862C, 0x5E8696);
                pc = 0x5E8696;
                continue;
            }
            0x5E8696 => {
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

    /// WA 0x5e8698 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e8698(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E8698, 0);
        let mut pc = 0x5E8698u32;
        loop {
            match pc {
            0x5E8698 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(8));
                fl_a = self.m.r32(esi); fl_b = 0x80000003;
                if fl_a == fl_b { pc = 0x5E8787; continue; }
                pc = 0x5E86AD;
                continue;
            }
            0x5E86AD => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E86B3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcd75(&mut r) { self.gen_bt.push(0x5E86B3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E8698, 0x5E86B3);
                fl_a = self.m.r32(eax.wrapping_add(0x80)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5E86FB; continue; }
                pc = 0x5E86BC;
                continue;
            }
            0x5E86BC => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E86C1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcd75(&mut r) { self.gen_bt.push(0x5E86C1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E8698, 0x5E86C1);
                edi = eax.wrapping_add(0x80);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E86CC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcb50(&mut r) { self.gen_bt.push(0x5E86CC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E8698, 0x5E86CC);
                fl_a = self.m.r32(edi); fl_b = eax;
                if fl_a == fl_b { pc = 0x5E86FB; continue; }
                pc = 0x5E86D0;
                continue;
            }
            0x5E86D0 => {
                fl_a = self.m.r32(esi); fl_b = 0xE0434F4D;
                if fl_a == fl_b { pc = 0x5E86FB; continue; }
                pc = 0x5E86D8;
                continue;
            }
            0x5E86D8 => {
                { let v = self.m.r32(ebp.wrapping_add(0x24)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E86F0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8dda(&mut r) { self.gen_bt.push(0x5E86F0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E8698, 0x5E86F0);
                let addo = 0x1C;
                esp = esp.wrapping_add(0x1C);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5E8786; continue; }
                pc = 0x5E86FB;
                continue;
            }
            0x5E86FB => {
                edi = self.m.r32(ebp.wrapping_add(0x18));
                fl_a = self.m.r32(edi.wrapping_add(0xC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5E8709; continue; }
                pc = 0x5E8704;
                continue;
            }
            0x5E8704 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8709);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e049c(&mut r) { self.gen_bt.push(0x5E8709); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E8698, 0x5E8709);
                pc = 0x5E8709;
                continue;
            }
            0x5E8709 => {
                esi = self.m.r32(ebp.wrapping_add(0x1C));
                eax = ebp.wrapping_sub(8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E871E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8f4c(&mut r) { self.gen_bt.push(0x5E871E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E8698, 0x5E871E);
                edi = eax;
                eax = self.m.r32(ebp.wrapping_sub(4));
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(ebp.wrapping_sub(8));
                if fl_a >= fl_b { pc = 0x5E8786; continue; }
                pc = 0x5E872B;
                continue;
            }
            0x5E872B => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5E872C;
                continue;
            }
            0x5E872C => {
                fl_a = esi; fl_b = self.m.r32(edi);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5E8777; continue; }
                pc = 0x5E8730;
                continue;
            }
            0x5E8730 => {
                fl_a = esi; fl_b = self.m.r32(edi.wrapping_add(4));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5E8777; continue; }
                pc = 0x5E8735;
                continue;
            }
            0x5E8735 => {
                eax = self.m.r32(edi.wrapping_add(0xC));
                ecx = self.m.r32(edi.wrapping_add(0x10));
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                ecx = self.m.r32(eax.wrapping_sub(0xC));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5E874D; continue; }
                pc = 0x5E8747;
                continue;
            }
            0x5E8747 => {
                fl_a = (((self.m.r8(ecx.wrapping_add(8)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x5E8777; continue; }
                pc = 0x5E874D;
                continue;
            }
            0x5E874D => {
                ebx = eax.wrapping_sub(0x10);
                fl_a = (((self.m.r8(ebx) as u32) & 0x40) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5E8777; continue; }
                pc = 0x5E8755;
                continue;
            }
            0x5E8755 => {
                { let v = self.m.r32(ebp.wrapping_add(0x24)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(0xC));
                { let v = self.m.r32(ebp.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8771);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e862c(&mut r) { self.gen_bt.push(0x5E8771); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E8698, 0x5E8771);
                esi = self.m.r32(ebp.wrapping_add(0x1C));
                let addo = 0x1C;
                esp = esp.wrapping_add(0x1C);
                fl_a = esp; fl_b = addo;
                pc = 0x5E8777;
                continue;
            }
            0x5E8777 => {
                { let v = (self.m.r32(ebp.wrapping_sub(4)).wrapping_add(1)); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                eax = self.m.r32(ebp.wrapping_sub(4));
                let addo = 0x14;
                edi = edi.wrapping_add(0x14);
                fl_a = edi; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(ebp.wrapping_sub(8));
                if fl_a < fl_b { pc = 0x5E872C; continue; }
                pc = 0x5E8785;
                continue;
            }
            0x5E8785 => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5E8786;
                continue;
            }
            0x5E8786 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5E8787;
                continue;
            }
            0x5E8787 => {
                esi = self.m.r32(esp);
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

    /// WA 0x5e878a (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e878a(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E878A, 0);
        let mut pc = 0x5E878Au32;
        loop {
            match pc {
            0x5E0450 => {
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x681788; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E045C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99ac(&mut r) { self.gen_bt.push(0x5E045C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E878A, 0x5E045C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0461);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcd75(&mut r) { self.gen_bt.push(0x5E0461); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E878A, 0x5E0461);
                eax = self.m.r32(eax.wrapping_add(0x78));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E047E; continue; }
                pc = 0x5E0468;
                continue;
            }
            0x5E0468 => {
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E046E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E046E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E878A, 0x5E046E);
                pc = 0x5E0477;
                continue;
            }
            0x5E0477 => {
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFE));
                pc = 0x5E047E;
                continue;
            }
            0x5E047E => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0483);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8b76(&mut r) { self.gen_bt.push(0x5E0483); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E878A, 0x5E0483);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0488);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99f1(&mut r) { self.gen_bt.push(0x5E0488); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E878A, 0x5E0488);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5E878A => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x2C;
                esp = esp.wrapping_sub(0x2C);
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ebp.wrapping_add(0x18));
                eax = self.m.r32(ebx.wrapping_add(4));
                fl_a = eax; fl_b = 0x80;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(ebp.wrapping_sub(1), (0) as u8);
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5E87AD; continue; }
                pc = 0x5E87A7;
                continue;
            }
            0x5E87A7 => {
                ecx = (((self.m.r8(ecx.wrapping_add(8)) as u32) as u8 as i8 as i32) as u32);
                pc = 0x5E87B0;
                continue;
            }
            0x5E87AD => {
                ecx = self.m.r32(ecx.wrapping_add(8));
                pc = 0x5E87B0;
                continue;
            }
            0x5E87B0 => {
                fl_a = ecx; fl_b = 0xFFFFFFFF;
                self.m.w32(ebp.wrapping_sub(8), (ecx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5E87BC; continue; }
                pc = 0x5E87B8;
                continue;
            }
            0x5E87B8 => {
                fl_a = ecx; fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5E87C1; continue; }
                pc = 0x5E87BC;
                continue;
            }
            0x5E87BC => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E87C1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e049c(&mut r) { self.gen_bt.push(0x5E87C1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E878A, 0x5E87C1);
                pc = 0x5E87C1;
                continue;
            }
            0x5E87C1 => {
                esi = self.m.r32(ebp.wrapping_add(8));
                edi = 0xE06D7363;
                fl_a = self.m.r32(esi); fl_b = edi;
                if fl_a != fl_b { pc = 0x5E8A9C; continue; }
                pc = 0x5E87D1;
                continue;
            }
            0x5E87D1 => {
                fl_a = self.m.r32(esi.wrapping_add(0x10)); fl_b = 3;
                ebx = 0x19930520;
                if fl_a != fl_b { pc = 0x5E8909; continue; }
                pc = 0x5E87E0;
                continue;
            }
            0x5E87E0 => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5E87F9; continue; }
                pc = 0x5E87E7;
                continue;
            }
            0x5E87E7 => {
                fl_a = eax; fl_b = 0x19930521;
                if fl_a == fl_b { pc = 0x5E87F9; continue; }
                pc = 0x5E87EE;
                continue;
            }
            0x5E87EE => {
                fl_a = eax; fl_b = 0x19930522;
                if fl_a != fl_b { pc = 0x5E8909; continue; }
                pc = 0x5E87F9;
                continue;
            }
            0x5E87F9 => {
                fl_a = self.m.r32(esi.wrapping_add(0x1C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5E8909; continue; }
                pc = 0x5E8803;
                continue;
            }
            0x5E8803 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8808);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcd75(&mut r) { self.gen_bt.push(0x5E8808); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E878A, 0x5E8808);
                fl_a = self.m.r32(eax.wrapping_add(0x88)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5E8ADB; continue; }
                pc = 0x5E8815;
                continue;
            }
            0x5E8815 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E881A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcd75(&mut r) { self.gen_bt.push(0x5E881A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E878A, 0x5E881A);
                esi = self.m.r32(eax.wrapping_add(0x88));
                self.m.w32(ebp.wrapping_add(8), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8828);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcd75(&mut r) { self.gen_bt.push(0x5E8828); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E878A, 0x5E8828);
                eax = self.m.r32(eax.wrapping_add(0x8C));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_add(0x10), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8839);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5eddcb(&mut r) { self.gen_bt.push(0x5E8839); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E878A, 0x5E8839);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a != 0 { pc = 0x5E8844; continue; }
                pc = 0x5E883F;
                continue;
            }
            0x5E883F => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8844);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e049c(&mut r) { self.gen_bt.push(0x5E8844); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E878A, 0x5E8844);
                pc = 0x5E8844;
                continue;
            }
            0x5E8844 => {
                fl_a = self.m.r32(esi); fl_b = edi;
                if fl_a != fl_b { pc = 0x5E886E; continue; }
                pc = 0x5E8848;
                continue;
            }
            0x5E8848 => {
                fl_a = self.m.r32(esi.wrapping_add(0x10)); fl_b = 3;
                if fl_a != fl_b { pc = 0x5E886E; continue; }
                pc = 0x5E884E;
                continue;
            }
            0x5E884E => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5E8863; continue; }
                pc = 0x5E8855;
                continue;
            }
            0x5E8855 => {
                fl_a = eax; fl_b = 0x19930521;
                if fl_a == fl_b { pc = 0x5E8863; continue; }
                pc = 0x5E885C;
                continue;
            }
            0x5E885C => {
                fl_a = eax; fl_b = 0x19930522;
                if fl_a != fl_b { pc = 0x5E886E; continue; }
                pc = 0x5E8863;
                continue;
            }
            0x5E8863 => {
                fl_a = self.m.r32(esi.wrapping_add(0x1C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5E886E; continue; }
                pc = 0x5E8869;
                continue;
            }
            0x5E8869 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E886E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e049c(&mut r) { self.gen_bt.push(0x5E886E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E878A, 0x5E886E);
                pc = 0x5E886E;
                continue;
            }
            0x5E886E => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8873);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcd75(&mut r) { self.gen_bt.push(0x5E8873); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E878A, 0x5E8873);
                fl_a = self.m.r32(eax.wrapping_add(0x94)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5E8909; continue; }
                pc = 0x5E8880;
                continue;
            }
            0x5E8880 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8885);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcd75(&mut r) { self.gen_bt.push(0x5E8885); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E878A, 0x5E8885);
                edi = self.m.r32(eax.wrapping_add(0x94));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8890);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcd75(&mut r) { self.gen_bt.push(0x5E8890); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E878A, 0x5E8890);
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax.wrapping_add(0x94), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E88A0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e81be(&mut r) { self.gen_bt.push(0x5E88A0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E878A, 0x5E88A0);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a != 0 { pc = 0x5E8901; continue; }
                pc = 0x5E88A5;
                continue;
            }
            0x5E88A5 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edi); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5E88C8; continue; }
                pc = 0x5E88AB;
                continue;
            }
            0x5E88AB => {
                eax = self.m.r32(edi.wrapping_add(4));
                ecx = self.m.r32(ebx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4));
                { let v = 0x697068; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E88BC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d150b(&mut r) { self.gen_bt.push(0x5E88BC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E878A, 0x5E88BC);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5E88CD; continue; }
                pc = 0x5E88C0;
                continue;
            }
            0x5E88C0 => {
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                let addo = 0x10;
                ebx = ebx.wrapping_add(0x10);
                fl_a = ebx; fl_b = addo;
                fl_a = esi; fl_b = self.m.r32(edi);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5E88AB; continue; }
                pc = 0x5E88C8;
                continue;
            }
            0x5E88C8 => {
                pc = 0x5E0450;
                continue;
            }
            0x5E88CD => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E88D7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e8132(&mut r) { self.gen_bt.push(0x5E88D7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E878A, 0x5E88D7);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebp.wrapping_add(8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(0x2C);
                self.m.w32(ebp.wrapping_add(8), (0x61FA70));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E88EC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1321(&mut r) { self.gen_bt.push(0x5E88EC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E878A, 0x5E88EC);
                { let v = 0x681B8C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x2C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(0x2C), (0x61FA68));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8901);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8c87(&mut r) { self.gen_bt.push(0x5E8901); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E878A, 0x5E8901);
                pc = 0x5E8901;
                continue;
            }
            0x5E8901 => {
                esi = self.m.r32(ebp.wrapping_add(8));
                edi = 0xE06D7363;
                pc = 0x5E8909;
                continue;
            }
            0x5E8909 => {
                fl_a = self.m.r32(esi); fl_b = edi;
                if fl_a != fl_b { pc = 0x5E8A99; continue; }
                pc = 0x5E8911;
                continue;
            }
            0x5E8911 => {
                fl_a = self.m.r32(esi.wrapping_add(0x10)); fl_b = 3;
                if fl_a != fl_b { pc = 0x5E8A99; continue; }
                pc = 0x5E891B;
                continue;
            }
            0x5E891B => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5E8934; continue; }
                pc = 0x5E8922;
                continue;
            }
            0x5E8922 => {
                fl_a = eax; fl_b = 0x19930521;
                if fl_a == fl_b { pc = 0x5E8934; continue; }
                pc = 0x5E8929;
                continue;
            }
            0x5E8929 => {
                fl_a = eax; fl_b = 0x19930522;
                if fl_a != fl_b { pc = 0x5E8A99; continue; }
                pc = 0x5E8934;
                continue;
            }
            0x5E8934 => {
                edi = self.m.r32(ebp.wrapping_add(0x18));
                fl_a = self.m.r32(edi.wrapping_add(0xC)); fl_b = 0;
                if fl_a <= fl_b { pc = 0x5E8A00; continue; }
                pc = 0x5E8941;
                continue;
            }
            0x5E8941 => {
                eax = ebp.wrapping_sub(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x10);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8955);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8f4c(&mut r) { self.gen_bt.push(0x5E8955); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E878A, 0x5E8955);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                edi = eax;
                pc = 0x5E895A;
                continue;
            }
            0x5E895A => {
                eax = self.m.r32(ebp.wrapping_sub(0x10));
                fl_a = eax; fl_b = self.m.r32(ebp.wrapping_sub(0x1C));
                if fl_a >= fl_b { pc = 0x5E89FD; continue; }
                pc = 0x5E8966;
                continue;
            }
            0x5E8966 => {
                eax = self.m.r32(ebp.wrapping_sub(8));
                fl_a = self.m.r32(edi); fl_b = eax;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5E89F2; continue; }
                pc = 0x5E8971;
                continue;
            }
            0x5E8971 => {
                fl_a = eax; fl_b = self.m.r32(edi.wrapping_add(4));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5E89F2; continue; }
                pc = 0x5E8976;
                continue;
            }
            0x5E8976 => {
                eax = self.m.r32(edi.wrapping_add(0x10));
                self.m.w32(ebp.wrapping_sub(0xC), (eax));
                eax = self.m.r32(edi.wrapping_add(0xC));
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x18), (eax));
                if (fl_a as i32) <= 0 { pc = 0x5E89F2; continue; }
                pc = 0x5E8986;
                continue;
            }
            0x5E8986 => {
                eax = self.m.r32(esi.wrapping_add(0x1C));
                eax = self.m.r32(eax.wrapping_add(0xC));
                ebx = eax.wrapping_add(4);
                eax = self.m.r32(eax);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x14), (eax));
                if (fl_a as i32) <= 0 { pc = 0x5E89BB; continue; }
                pc = 0x5E8998;
                continue;
            }
            0x5E8998 => {
                { let v = self.m.r32(esi.wrapping_add(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(0x20), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E89A9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e7f6c(&mut r) { self.gen_bt.push(0x5E89A9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E878A, 0x5E89A9);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5E89CA; continue; }
                pc = 0x5E89B0;
                continue;
            }
            0x5E89B0 => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x14)).wrapping_sub(1)); self.m.w32(ebp.wrapping_sub(0x14), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x14)); fl_b = 0;
                let addo = 4;
                ebx = ebx.wrapping_add(4);
                fl_a = ebx; fl_b = addo;
                fl_a = self.m.r32(ebp.wrapping_sub(0x14)); fl_b = eax;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5E8998; continue; }
                pc = 0x5E89BB;
                continue;
            }
            0x5E89BB => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x18)).wrapping_sub(1)); self.m.w32(ebp.wrapping_sub(0x18), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 0;
                let addo = 0x10;
                { let v = (self.m.r32(ebp.wrapping_sub(0xC)).wrapping_add(0x10)); self.m.w32(ebp.wrapping_sub(0xC), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0xC)); fl_b = addo;
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 0;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5E8986; continue; }
                pc = 0x5E89C8;
                continue;
            }
            0x5E89C8 => {
                pc = 0x5E89F2;
                continue;
            }
            0x5E89CA => {
                { let v = self.m.r32(ebp.wrapping_add(0x24)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ebp.wrapping_sub(0xC));
                { let v = self.m.r32(ebp.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(ebp.wrapping_sub(1), (1) as u8);
                { let v = self.m.r32(ebp.wrapping_sub(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(0xC));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E89EC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e862c(&mut r) { self.gen_bt.push(0x5E89EC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E878A, 0x5E89EC);
                esi = self.m.r32(ebp.wrapping_add(8));
                let addo = 0x1C;
                esp = esp.wrapping_add(0x1C);
                fl_a = esp; fl_b = addo;
                pc = 0x5E89F2;
                continue;
            }
            0x5E89F2 => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x10)).wrapping_add(1)); self.m.w32(ebp.wrapping_sub(0x10), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x10)); fl_b = 0;
                let addo = 0x14;
                edi = edi.wrapping_add(0x14);
                fl_a = edi; fl_b = addo;
                pc = 0x5E895A;
                continue;
            }
            0x5E89FD => {
                edi = self.m.r32(ebp.wrapping_add(0x18));
                pc = 0x5E8A00;
                continue;
            }
            0x5E8A00 => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x1C)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5E8A10; continue; }
                pc = 0x5E8A06;
                continue;
            }
            0x5E8A06 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8A0E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e8132(&mut r) { self.gen_bt.push(0x5E8A0E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E878A, 0x5E8A0E);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5E8A10;
                continue;
            }
            0x5E8A10 => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(1)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x5E8AC8; continue; }
                pc = 0x5E8A1A;
                continue;
            }
            0x5E8A1A => {
                eax = self.m.r32(edi);
                eax = eax & 0x1FFFFFFF;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x19930521;
                if fl_a < fl_b { pc = 0x5E8AC8; continue; }
                pc = 0x5E8A2C;
                continue;
            }
            0x5E8A2C => {
                edi = self.m.r32(edi.wrapping_add(0x1C));
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x5E8AC8; continue; }
                pc = 0x5E8A37;
                continue;
            }
            0x5E8A37 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8A3D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e81be(&mut r) { self.gen_bt.push(0x5E8A3D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E878A, 0x5E8A3D);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a != 0 { pc = 0x5E8AC8; continue; }
                pc = 0x5E8A46;
                continue;
            }
            0x5E8A46 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8A4B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcd75(&mut r) { self.gen_bt.push(0x5E8A4B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E878A, 0x5E8A4B);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8A50);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcd75(&mut r) { self.gen_bt.push(0x5E8A50); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E878A, 0x5E8A50);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8A55);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcd75(&mut r) { self.gen_bt.push(0x5E8A55); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E878A, 0x5E8A55);
                self.m.w32(eax.wrapping_add(0x88), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8A60);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcd75(&mut r) { self.gen_bt.push(0x5E8A60); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E878A, 0x5E8A60);
                fl_a = self.m.r32(ebp.wrapping_add(0x24)); fl_b = 0;
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                self.m.w32(eax.wrapping_add(0x8C), (ecx));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x5E8A75; continue; }
                pc = 0x5E8A70;
                continue;
            }
            0x5E8A70 => {
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5E8A78;
                continue;
            }
            0x5E8A75 => {
                { let v = self.m.r32(ebp.wrapping_add(0x24)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5E8A78;
                continue;
            }
            0x5E8A78 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8A7D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8d08(&mut r) { self.gen_bt.push(0x5E8A7D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E878A, 0x5E8A7D);
                esi = self.m.r32(ebp.wrapping_add(0x18));
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8A8E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e800c(&mut r) { self.gen_bt.push(0x5E8A8E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E878A, 0x5E8A8E);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                { let v = self.m.r32(esi.wrapping_add(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8A99);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e8237(&mut r) { self.gen_bt.push(0x5E8A99); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E878A, 0x5E8A99);
                pc = 0x5E8A99;
                continue;
            }
            0x5E8A99 => {
                ebx = self.m.r32(ebp.wrapping_add(0x18));
                pc = 0x5E8A9C;
                continue;
            }
            0x5E8A9C => {
                fl_a = self.m.r32(ebx.wrapping_add(0xC)); fl_b = 0;
                if fl_a <= fl_b { pc = 0x5E8AC8; continue; }
                pc = 0x5E8AA2;
                continue;
            }
            0x5E8AA2 => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x1C)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x5E88C8; continue; }
                pc = 0x5E8AAC;
                continue;
            }
            0x5E8AAC => {
                { let v = self.m.r32(ebp.wrapping_add(0x24)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8AC5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e8698(&mut r) { self.gen_bt.push(0x5E8AC5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E878A, 0x5E8AC5);
                let addo = 0x20;
                esp = esp.wrapping_add(0x20);
                fl_a = esp; fl_b = addo;
                pc = 0x5E8AC8;
                continue;
            }
            0x5E8AC8 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8ACD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcd75(&mut r) { self.gen_bt.push(0x5E8ACD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E878A, 0x5E8ACD);
                fl_a = self.m.r32(eax.wrapping_add(0x94)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5E8ADB; continue; }
                pc = 0x5E8AD6;
                continue;
            }
            0x5E8AD6 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8ADB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e049c(&mut r) { self.gen_bt.push(0x5E8ADB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E878A, 0x5E8ADB);
                pc = 0x5E8ADB;
                continue;
            }
            0x5E8ADB => {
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
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5e8af8 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e8af8(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E8AF8, 0);
        let mut pc = 0x5E8AF8u32;
        loop {
            match pc {
            0x5E8AF8 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8B03);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcd75(&mut r) { self.gen_bt.push(0x5E8B03); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E8AF8, 0x5E8B03);
                fl_a = self.m.r32(eax.wrapping_add(0x20C)); fl_b = 0;
                eax = self.m.r32(ebp.wrapping_add(0x18));
                ecx = self.m.r32(ebp.wrapping_add(8));
                edi = 0xE06D7363;
                esi = 0x1FFFFFFF;
                ebx = 0x19930522;
                if fl_a != fl_b { pc = 0x5E8B41; continue; }
                pc = 0x5E8B21;
                continue;
            }
            0x5E8B21 => {
                edx = self.m.r32(ecx);
                fl_a = edx; fl_b = edi;
                if fl_a == fl_b { pc = 0x5E8B41; continue; }
                pc = 0x5E8B27;
                continue;
            }
            0x5E8B27 => {
                fl_a = edx; fl_b = 0x80000026;
                if fl_a == fl_b { pc = 0x5E8B41; continue; }
                pc = 0x5E8B2F;
                continue;
            }
            0x5E8B2F => {
                edx = self.m.r32(eax);
                edx = edx & esi;
                fl_a = edx; fl_b = 0;
                fl_a = edx; fl_b = ebx;
                if fl_a < fl_b { pc = 0x5E8B41; continue; }
                pc = 0x5E8B37;
                continue;
            }
            0x5E8B37 => {
                fl_a = (((self.m.r8(eax.wrapping_add(0x20)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5E8BD4; continue; }
                pc = 0x5E8B41;
                continue;
            }
            0x5E8B41 => {
                fl_a = (((self.m.r8(ecx.wrapping_add(4)) as u32) & 0x66) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E8B6A; continue; }
                pc = 0x5E8B47;
                continue;
            }
            0x5E8B47 => {
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5E8BD4; continue; }
                pc = 0x5E8B51;
                continue;
            }
            0x5E8B51 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x1C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5E8BD4; continue; }
                pc = 0x5E8B57;
                continue;
            }
            0x5E8B57 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8B65);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e800c(&mut r) { self.gen_bt.push(0x5E8B65); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E8AF8, 0x5E8B65);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x5E8BD4;
                continue;
            }
            0x5E8B6A => {
                fl_a = self.m.r32(eax.wrapping_add(0xC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5E8B82; continue; }
                pc = 0x5E8B70;
                continue;
            }
            0x5E8B70 => {
                edx = self.m.r32(eax);
                edx = edx & esi;
                fl_a = edx; fl_b = 0;
                fl_a = edx; fl_b = 0x19930521;
                if fl_a < fl_b { pc = 0x5E8BD4; continue; }
                pc = 0x5E8B7C;
                continue;
            }
            0x5E8B7C => {
                fl_a = self.m.r32(eax.wrapping_add(0x1C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5E8BD4; continue; }
                pc = 0x5E8B82;
                continue;
            }
            0x5E8B82 => {
                fl_a = self.m.r32(ecx); fl_b = edi;
                if fl_a != fl_b { pc = 0x5E8BB8; continue; }
                pc = 0x5E8B86;
                continue;
            }
            0x5E8B86 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x10)); fl_b = 3;
                if fl_a < fl_b { pc = 0x5E8BB8; continue; }
                pc = 0x5E8B8C;
                continue;
            }
            0x5E8B8C => {
                fl_a = self.m.r32(ecx.wrapping_add(0x14)); fl_b = ebx;
                if fl_a <= fl_b { pc = 0x5E8BB8; continue; }
                pc = 0x5E8B91;
                continue;
            }
            0x5E8B91 => {
                edx = self.m.r32(ecx.wrapping_add(0x1C));
                edx = self.m.r32(edx.wrapping_add(8));
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x5E8BB8; continue; }
                pc = 0x5E8B9B;
                continue;
            }
            0x5E8B9B => {
                esi = (self.m.r8(ebp.wrapping_add(0x24)) as u32);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8BB3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E8BB3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E8AF8, 0x5E8BB3);
                let addo = 0x20;
                esp = esp.wrapping_add(0x20);
                fl_a = esp; fl_b = addo;
                pc = 0x5E8BD7;
                continue;
            }
            0x5E8BB8 => {
                { let v = self.m.r32(ebp.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x24)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8BD1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e878a(&mut r) { self.gen_bt.push(0x5E8BD1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E8AF8, 0x5E8BD1);
                let addo = 0x20;
                esp = esp.wrapping_add(0x20);
                fl_a = esp; fl_b = addo;
                pc = 0x5E8BD4;
                continue;
            }
            0x5E8BD4 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x5E8BD7;
                continue;
            }
            0x5E8BD7 => {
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

    /// WA 0x5e8be0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e8be0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E8BE0, 0);
        let mut pc = 0x5E8BE0u32;
        loop {
            match pc {
            0x5E8BE0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 4;
                esp = esp.wrapping_sub(4);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0xC));
                let addo = 0xC;
                eax = eax.wrapping_add(0xC);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebp.wrapping_sub(4), (eax));
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                ebp = self.m.r32(ebp.wrapping_sub(4));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8C03);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d91c0(&mut r) { self.gen_bt.push(0x5E8C03); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E8BE0, 0x5E8C03);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8C07);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E8C07); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E8BE0, 0x5E8C07);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = ebx;
                fl_a = ecx; fl_b = 0x100;
                if fl_a != fl_b { pc = 0x5E8C1F; continue; }
                pc = 0x5E8C1A;
                continue;
            }
            0x5E8C1A => {
                ecx = 2;
                pc = 0x5E8C1F;
                continue;
            }
            0x5E8C1F => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E8C25);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d91c0(&mut r) { self.gen_bt.push(0x5E8C25); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E8BE0, 0x5E8C25);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5ea5a6 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ea5a6(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5EA5A6, 0);
        let mut pc = 0x5EA5A6u32;
        loop {
            match pc {
            0x5EA5A6 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x20;
                esp = esp.wrapping_sub(0x20);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EA5B4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcb50(&mut r) { self.gen_bt.push(0x5EA5B4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EA5A6, 0x5EA5B4);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(0x6B2A44); fl_b = ebx;
                self.m.w32(ebp.wrapping_sub(8), (eax));
                self.m.w32(ebp.wrapping_sub(4), (ebx));
                self.m.w32(ebp.wrapping_sub(0xC), (ebx));
                self.m.w32(ebp.wrapping_sub(0x10), (ebx));
                if fl_a != fl_b { pc = 0x5EA67C; continue; }
                pc = 0x5EA5CE;
                continue;
            }
            0x5EA5CE => {
                { let v = 0x621390; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A2D4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EA5D9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5EA5D9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EA5A6, 0x5EA5D9);
                edi = eax;
                fl_a = edi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5EA75C; continue; }
                pc = 0x5EA5E3;
                continue;
            }
            0x5EA5E3 => {
                esi = self.m.r32(0x61A2E4);
                { let v = 0x621384; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EA5F1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5EA5F1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EA5A6, 0x5EA5F1);
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5EA75C; continue; }
                pc = 0x5EA5F9;
                continue;
            }
            0x5EA5F9 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EA5FF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcae2(&mut r) { self.gen_bt.push(0x5EA5FF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EA5A6, 0x5EA5FF);
                self.m.w32(esp, (0x621374));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(0x6B2A44, (eax));
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EA60E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5EA60E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EA5A6, 0x5EA60E);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EA614);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcae2(&mut r) { self.gen_bt.push(0x5EA614); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EA5A6, 0x5EA614);
                self.m.w32(esp, (0x621360));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(0x6B2A48, (eax));
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EA623);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5EA623); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EA5A6, 0x5EA623);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EA629);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcae2(&mut r) { self.gen_bt.push(0x5EA629); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EA5A6, 0x5EA629);
                self.m.w32(0x6B2A4C, (eax));
                eax = ebp.wrapping_sub(0xC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EA637);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d23a6(&mut r) { self.gen_bt.push(0x5EA637); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EA5A6, 0x5EA637);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x5EA64A; continue; }
                pc = 0x5EA63D;
                continue;
            }
            0x5EA63D => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EA647);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1032(&mut r) { self.gen_bt.push(0x5EA647); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EA5A6, 0x5EA647);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                pc = 0x5EA64A;
                continue;
            }
            0x5EA64A => {
                fl_a = self.m.r32(ebp.wrapping_sub(0xC)); fl_b = 2;
                if fl_a != fl_b { pc = 0x5EA67C; continue; }
                pc = 0x5EA650;
                continue;
            }
            0x5EA650 => {
                { let v = 0x621344; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EA658);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5EA658); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EA5A6, 0x5EA658);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EA65E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcae2(&mut r) { self.gen_bt.push(0x5EA65E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EA5A6, 0x5EA65E);
                fl_a = eax; fl_b = ebx;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(0x6B2A54, (eax));
                if fl_a == fl_b { pc = 0x5EA67C; continue; }
                pc = 0x5EA668;
                continue;
            }
            0x5EA668 => {
                { let v = 0x62132C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EA670);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5EA670); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EA5A6, 0x5EA670);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EA676);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcae2(&mut r) { self.gen_bt.push(0x5EA676); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EA5A6, 0x5EA676);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(0x6B2A50, (eax));
                pc = 0x5EA67C;
                continue;
            }
            0x5EA67C => {
                eax = self.m.r32(0x6B2A50);
                ecx = self.m.r32(ebp.wrapping_sub(8));
                fl_a = eax; fl_b = ecx;
                if fl_a == fl_b { pc = 0x5EA701; continue; }
                pc = 0x5EA688;
                continue;
            }
            0x5EA688 => {
                fl_a = self.m.r32(0x6B2A54); fl_b = ecx;
                if fl_a == fl_b { pc = 0x5EA701; continue; }
                pc = 0x5EA690;
                continue;
            }
            0x5EA690 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EA696);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcb59(&mut r) { self.gen_bt.push(0x5EA696); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EA5A6, 0x5EA696);
                { let v = self.m.r32(0x6B2A54); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EA6A3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcb59(&mut r) { self.gen_bt.push(0x5EA6A3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EA5A6, 0x5EA6A3);
                fl_a = esi; fl_b = ebx;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = eax;
                if fl_a == fl_b { pc = 0x5EA701; continue; }
                pc = 0x5EA6AB;
                continue;
            }
            0x5EA6AB => {
                fl_a = edi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5EA701; continue; }
                pc = 0x5EA6AF;
                continue;
            }
            0x5EA6AF => {
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EA6B1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5EA6B1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EA5A6, 0x5EA6B1);
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5EA6CE; continue; }
                pc = 0x5EA6B5;
                continue;
            }
            0x5EA6B5 => {
                ecx = ebp.wrapping_sub(0x14);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(0x20);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EA6C4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5EA6C4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EA5A6, 0x5EA6C4);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5EA6CE; continue; }
                pc = 0x5EA6C8;
                continue;
            }
            0x5EA6C8 => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(0x18)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5EA701; continue; }
                pc = 0x5EA6CE;
                continue;
            }
            0x5EA6CE => {
                eax = ebp.wrapping_sub(0x10);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EA6D7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d23dd(&mut r) { self.gen_bt.push(0x5EA6D7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EA5A6, 0x5EA6D7);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x5EA6E9; continue; }
                pc = 0x5EA6DC;
                continue;
            }
            0x5EA6DC => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EA6E6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1032(&mut r) { self.gen_bt.push(0x5EA6E6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EA5A6, 0x5EA6E6);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                pc = 0x5EA6E9;
                continue;
            }
            0x5EA6E9 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x10)); fl_b = 4;
                if fl_a < fl_b { pc = 0x5EA6F8; continue; }
                pc = 0x5EA6EF;
                continue;
            }
            0x5EA6EF => {
                { let v = (self.m.r32(ebp.wrapping_add(0x10)) | 0x200000); self.m.w32(ebp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = 0;
                pc = 0x5EA73C;
                continue;
            }
            0x5EA6F8 => {
                { let v = (self.m.r32(ebp.wrapping_add(0x10)) | 0x40000); self.m.w32(ebp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = 0;
                pc = 0x5EA73C;
                continue;
            }
            0x5EA701 => {
                eax = self.m.r32(0x6B2A48);
                fl_a = eax; fl_b = self.m.r32(ebp.wrapping_sub(8));
                if fl_a == fl_b { pc = 0x5EA73C; continue; }
                pc = 0x5EA70B;
                continue;
            }
            0x5EA70B => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EA711);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcb59(&mut r) { self.gen_bt.push(0x5EA711); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EA5A6, 0x5EA711);
                fl_a = eax; fl_b = ebx;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == fl_b { pc = 0x5EA73C; continue; }
                pc = 0x5EA716;
                continue;
            }
            0x5EA716 => {
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EA718);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5EA718); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EA5A6, 0x5EA718);
                fl_a = eax; fl_b = ebx;
                self.m.w32(ebp.wrapping_sub(4), (eax));
                if fl_a == fl_b { pc = 0x5EA73C; continue; }
                pc = 0x5EA71F;
                continue;
            }
            0x5EA71F => {
                eax = self.m.r32(0x6B2A4C);
                fl_a = eax; fl_b = self.m.r32(ebp.wrapping_sub(8));
                if fl_a == fl_b { pc = 0x5EA73C; continue; }
                pc = 0x5EA729;
                continue;
            }
            0x5EA729 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EA72F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcb59(&mut r) { self.gen_bt.push(0x5EA72F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EA5A6, 0x5EA72F);
                fl_a = eax; fl_b = ebx;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == fl_b { pc = 0x5EA73C; continue; }
                pc = 0x5EA734;
                continue;
            }
            0x5EA734 => {
                { let v = self.m.r32(ebp.wrapping_sub(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EA739);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5EA739); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EA5A6, 0x5EA739);
                self.m.w32(ebp.wrapping_sub(4), (eax));
                pc = 0x5EA73C;
                continue;
            }
            0x5EA73C => {
                { let v = self.m.r32(0x6B2A44); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EA747);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcb59(&mut r) { self.gen_bt.push(0x5EA747); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EA5A6, 0x5EA747);
                fl_a = eax; fl_b = ebx;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == fl_b { pc = 0x5EA75C; continue; }
                pc = 0x5EA74C;
                continue;
            }
            0x5EA74C => {
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EA75A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5EA75A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EA5A6, 0x5EA75A);
                pc = 0x5EA75E;
                continue;
            }
            0x5EA75C => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5EA75E;
                continue;
            }
            0x5EA75E => {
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
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5ea763 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ea763(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5EA763, 0);
        let mut pc = 0x5EA763u32;
        loop {
            match pc {
            0x5EA763 => {
                ecx = self.m.r32(esp.wrapping_add(4));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = esi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5EA78C; continue; }
                pc = 0x5EA76E;
                continue;
            }
            0x5EA76E => {
                fl_a = ecx; fl_b = 2;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5EA77F; continue; }
                pc = 0x5EA773;
                continue;
            }
            0x5EA773 => {
                fl_a = ecx; fl_b = 3;
                if fl_a != fl_b { pc = 0x5EA78C; continue; }
                pc = 0x5EA778;
                continue;
            }
            0x5EA778 => {
                eax = self.m.r32(0x6B2034);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5EA77F => {
                eax = self.m.r32(0x6B2034);
                self.m.w32(0x6B2034, (ecx));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5EA78C => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EA791);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5EA791); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EA763, 0x5EA791);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x16));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EA7A1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5EA7A1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EA763, 0x5EA7A1);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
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

    /// WA 0x5ea7a9 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ea7a9(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5EA7A9, 0);
        let mut pc = 0x5EA7A9u32;
        loop {
            match pc {
            0x5EA7A9 => {
                eax = self.m.r32(esp.wrapping_add(4));
                fl_a = eax; fl_b = 0xFFFFFFFE;
                if fl_a != fl_b { pc = 0x5EA7C0; continue; }
                pc = 0x5EA7B2;
                continue;
            }
            0x5EA7B2 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EA7B7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5EA7B7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EA7A9, 0x5EA7B7);
                self.m.w32(eax, (9));
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5EA7C0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = esi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5EA7CF; continue; }
                pc = 0x5EA7C7;
                continue;
            }
            0x5EA7C7 => {
                fl_a = eax; fl_b = self.m.r32(0x8C2FFC);
                if fl_a < fl_b { pc = 0x5EA7EB; continue; }
                pc = 0x5EA7CF;
                continue;
            }
            0x5EA7CF => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EA7D4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5EA7D4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EA7A9, 0x5EA7D4);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (9));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EA7E4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5EA7E4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EA7A9, 0x5EA7E4);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5EA7EB => {
                ecx = eax;
                eax = eax & 0x1F;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_mul(0x38);
                fl_c = (((ecx as i32) >> (5 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (5 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                ecx = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x8C3000));
                eax = (self.m.r8(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4)) as u32);
                eax = eax & 0x40;
                fl_a = eax; fl_b = 0;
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

    /// WA 0x5ea807 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ea807(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5EA807, 0);
        let mut pc = 0x5EA807u32;
        loop {
            match pc {
            0x5EA807 => {
                eax = self.m.r32(0x696330);
                eax = eax | 1;
                fl_a = eax; fl_b = 0;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(0x6B2A58); fl_b = eax;
                ecx = (ecx & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                eax = ecx;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5ea81d (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ea81d(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5EA81D, 0);
        let mut pc = 0x5EA81Du32;
        loop {
            match pc {
            0x5EA81D => {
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
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_add(0x10));
                if fl_a != fl_b { pc = 0x5EA843; continue; }
                pc = 0x5EA832;
                continue;
            }
            0x5EA832 => {
                fl_a = edi; fl_b = ebx;
                if fl_a <= fl_b { pc = 0x5EA843; continue; }
                pc = 0x5EA836;
                continue;
            }
            0x5EA836 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5EA83F; continue; }
                pc = 0x5EA83D;
                continue;
            }
            0x5EA83D => {
                self.m.w32(eax, (ebx));
                pc = 0x5EA83F;
                continue;
            }
            0x5EA83F => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5EA8C2;
                continue;
            }
            0x5EA843 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5EA84D; continue; }
                pc = 0x5EA84A;
                continue;
            }
            0x5EA84A => {
                { let v = (self.m.r32(eax) | 0xFFFFFFFF); self.m.w32(eax, v); }
                fl_a = self.m.r32(eax); fl_b = 0;
                pc = 0x5EA84D;
                continue;
            }
            0x5EA84D => {
                fl_a = edi; fl_b = 0x7FFFFFFF;
                if fl_a <= fl_b { pc = 0x5EA870; continue; }
                pc = 0x5EA855;
                continue;
            }
            0x5EA855 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EA85A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5EA85A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EA81D, 0x5EA85A);
                { let v = 0x16; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EA869);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5EA869); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EA81D, 0x5EA869);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                pc = 0x5EA86C;
                continue;
            }
            0x5EA86C => {
                eax = esi;
                pc = 0x5EA8C2;
                continue;
            }
            0x5EA870 => {
                { let v = self.m.r32(ebp.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(0x10);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EA87B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1803(&mut r) { self.gen_bt.push(0x5EA87B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EA81D, 0x5EA87B);
                eax = self.m.r32(ebp.wrapping_sub(0x10));
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5EA91B; continue; }
                pc = 0x5EA887;
                continue;
            }
            0x5EA887 => {
                eax = (eax & !0xFFFF) | (((self.m.r16(ebp.wrapping_add(0x14)) as u32)) & 0xFFFF);
                fl_a = (((eax & 0xFFFF)) & 0xFFFF); fl_b = ((0xFF) & 0xFFFF);
                if fl_a <= fl_b { pc = 0x5EA8C7; continue; }
                pc = 0x5EA891;
                continue;
            }
            0x5EA891 => {
                fl_a = esi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5EA8A4; continue; }
                pc = 0x5EA895;
                continue;
            }
            0x5EA895 => {
                fl_a = edi; fl_b = ebx;
                if fl_a <= fl_b { pc = 0x5EA8A4; continue; }
                pc = 0x5EA899;
                continue;
            }
            0x5EA899 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EA8A1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5EA8A1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EA81D, 0x5EA8A1);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x5EA8A4;
                continue;
            }
            0x5EA8A4 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EA8A9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5EA8A9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EA81D, 0x5EA8A9);
                self.m.w32(eax, (0x2A));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EA8B4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5EA8B4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EA81D, 0x5EA8B4);
                fl_a = (((self.m.r8(ebp.wrapping_sub(4)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                eax = self.m.r32(eax);
                if fl_a == fl_b { pc = 0x5EA8C2; continue; }
                pc = 0x5EA8BB;
                continue;
            }
            0x5EA8BB => {
                ecx = self.m.r32(ebp.wrapping_sub(8));
                { let v = (self.m.r32(ecx.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(ecx.wrapping_add(0x70), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5EA8C2;
                continue;
            }
            0x5EA8C2 => {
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
            0x5EA8C7 => {
                fl_a = esi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5EA8F9; continue; }
                pc = 0x5EA8CB;
                continue;
            }
            0x5EA8CB => {
                fl_a = edi; fl_b = ebx;
                if fl_a > fl_b { pc = 0x5EA8F7; continue; }
                pc = 0x5EA8CF;
                continue;
            }
            0x5EA8CF => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EA8D4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5EA8D4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EA81D, 0x5EA8D4);
                { let v = 0x22; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EA8E3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5EA8E3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EA81D, 0x5EA8E3);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                fl_a = (((self.m.r8(ebp.wrapping_sub(4)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5EA86C; continue; }
                pc = 0x5EA8EB;
                continue;
            }
            0x5EA8EB => {
                eax = self.m.r32(ebp.wrapping_sub(8));
                { let v = (self.m.r32(eax.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(eax.wrapping_add(0x70), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5EA86C;
                continue;
            }
            0x5EA8F7 => {
                self.m.w8(esi, ((eax & 0xFF)) as u8);
                pc = 0x5EA8F9;
                continue;
            }
            0x5EA8F9 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5EA906; continue; }
                pc = 0x5EA900;
                continue;
            }
            0x5EA900 => {
                self.m.w32(eax, (1));
                pc = 0x5EA906;
                continue;
            }
            0x5EA906 => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(4)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5EA83F; continue; }
                pc = 0x5EA90F;
                continue;
            }
            0x5EA90F => {
                eax = self.m.r32(ebp.wrapping_sub(8));
                { let v = (self.m.r32(eax.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(eax.wrapping_add(0x70), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5EA83F;
                continue;
            }
            0x5EA91B => {
                ecx = ebp.wrapping_add(0xC);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_add(0x14);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_add(0xC), (ebx));
                { let v = self.m.r32(eax.wrapping_add(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A3D8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EA935);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5EA935); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EA81D, 0x5EA935);
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5EA94D; continue; }
                pc = 0x5EA939;
                continue;
            }
            0x5EA939 => {
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5EA8A4; continue; }
                pc = 0x5EA942;
                continue;
            }
            0x5EA942 => {
                ecx = self.m.r32(ebp.wrapping_add(8));
                fl_a = ecx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5EA906; continue; }
                pc = 0x5EA949;
                continue;
            }
            0x5EA949 => {
                self.m.w32(ecx, (eax));
                pc = 0x5EA906;
                continue;
            }
            0x5EA94D => {
                let tgt = self.m.r32(0x61A3DC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EA953);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5EA953); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EA81D, 0x5EA953);
                fl_a = eax; fl_b = 0x7A;
                if fl_a != fl_b { pc = 0x5EA8A4; continue; }
                pc = 0x5EA95C;
                continue;
            }
            0x5EA95C => {
                fl_a = esi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5EA8CF; continue; }
                pc = 0x5EA964;
                continue;
            }
            0x5EA964 => {
                fl_a = edi; fl_b = ebx;
                if fl_a <= fl_b { pc = 0x5EA8CF; continue; }
                pc = 0x5EA96C;
                continue;
            }
            0x5EA96C => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EA974);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5EA974); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EA81D, 0x5EA974);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x5EA8CF;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5ea97c (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ea97c(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5EA97C, 0);
        let mut pc = 0x5EA97Cu32;
        loop {
            match pc {
            0x5EA97C => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EA993);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ea81d(&mut r) { self.gen_bt.push(0x5EA993); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EA97C, 0x5EA993);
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

    /// WA 0x5eadd9 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5eadd9(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5EADD9, 0);
        let mut pc = 0x5EADD9u32;
        loop {
            match pc {
            0x5EADD9 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(8));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5EAF67; continue; }
                pc = 0x5EADE6;
                continue;
            }
            0x5EADE6 => {
                { let v = self.m.r32(esi.wrapping_add(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EADEE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EADEE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EADD9, 0x5EADEE);
                { let v = self.m.r32(esi.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EADF6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EADF6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EADD9, 0x5EADF6);
                { let v = self.m.r32(esi.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EADFE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EADFE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EADD9, 0x5EADFE);
                { let v = self.m.r32(esi.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EAE06);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EAE06); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EADD9, 0x5EAE06);
                { let v = self.m.r32(esi.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EAE0E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EAE0E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EADD9, 0x5EAE0E);
                { let v = self.m.r32(esi.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EAE16);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EAE16); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EADD9, 0x5EAE16);
                { let v = self.m.r32(esi); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EAE1D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EAE1D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EADD9, 0x5EAE1D);
                { let v = self.m.r32(esi.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EAE25);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EAE25); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EADD9, 0x5EAE25);
                { let v = self.m.r32(esi.wrapping_add(0x24)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EAE2D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EAE2D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EADD9, 0x5EAE2D);
                { let v = self.m.r32(esi.wrapping_add(0x28)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EAE35);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EAE35); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EADD9, 0x5EAE35);
                { let v = self.m.r32(esi.wrapping_add(0x2C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EAE3D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EAE3D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EADD9, 0x5EAE3D);
                { let v = self.m.r32(esi.wrapping_add(0x30)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EAE45);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EAE45); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EADD9, 0x5EAE45);
                { let v = self.m.r32(esi.wrapping_add(0x34)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EAE4D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EAE4D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EADD9, 0x5EAE4D);
                { let v = self.m.r32(esi.wrapping_add(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EAE55);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EAE55); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EADD9, 0x5EAE55);
                { let v = self.m.r32(esi.wrapping_add(0x38)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EAE5D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EAE5D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EADD9, 0x5EAE5D);
                { let v = self.m.r32(esi.wrapping_add(0x3C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EAE65);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EAE65); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EADD9, 0x5EAE65);
                let addo = 0x40;
                esp = esp.wrapping_add(0x40);
                fl_a = esp; fl_b = addo;
                { let v = self.m.r32(esi.wrapping_add(0x40)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EAE70);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EAE70); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EADD9, 0x5EAE70);
                { let v = self.m.r32(esi.wrapping_add(0x44)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EAE78);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EAE78); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EADD9, 0x5EAE78);
                { let v = self.m.r32(esi.wrapping_add(0x48)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EAE80);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EAE80); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EADD9, 0x5EAE80);
                { let v = self.m.r32(esi.wrapping_add(0x4C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EAE88);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EAE88); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EADD9, 0x5EAE88);
                { let v = self.m.r32(esi.wrapping_add(0x50)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EAE90);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EAE90); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EADD9, 0x5EAE90);
                { let v = self.m.r32(esi.wrapping_add(0x54)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EAE98);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EAE98); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EADD9, 0x5EAE98);
                { let v = self.m.r32(esi.wrapping_add(0x58)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EAEA0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EAEA0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EADD9, 0x5EAEA0);
                { let v = self.m.r32(esi.wrapping_add(0x5C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EAEA8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EAEA8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EADD9, 0x5EAEA8);
                { let v = self.m.r32(esi.wrapping_add(0x60)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EAEB0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EAEB0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EADD9, 0x5EAEB0);
                { let v = self.m.r32(esi.wrapping_add(0x64)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EAEB8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EAEB8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EADD9, 0x5EAEB8);
                { let v = self.m.r32(esi.wrapping_add(0x68)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EAEC0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EAEC0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EADD9, 0x5EAEC0);
                { let v = self.m.r32(esi.wrapping_add(0x6C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EAEC8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EAEC8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EADD9, 0x5EAEC8);
                { let v = self.m.r32(esi.wrapping_add(0x70)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EAED0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EAED0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EADD9, 0x5EAED0);
                { let v = self.m.r32(esi.wrapping_add(0x74)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EAED8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EAED8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EADD9, 0x5EAED8);
                { let v = self.m.r32(esi.wrapping_add(0x78)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EAEE0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EAEE0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EADD9, 0x5EAEE0);
                { let v = self.m.r32(esi.wrapping_add(0x7C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EAEE8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EAEE8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EADD9, 0x5EAEE8);
                let addo = 0x40;
                esp = esp.wrapping_add(0x40);
                fl_a = esp; fl_b = addo;
                { let v = self.m.r32(esi.wrapping_add(0x80)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EAEF6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EAEF6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EADD9, 0x5EAEF6);
                { let v = self.m.r32(esi.wrapping_add(0x84)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EAF01);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EAF01); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EADD9, 0x5EAF01);
                { let v = self.m.r32(esi.wrapping_add(0x88)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EAF0C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EAF0C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EADD9, 0x5EAF0C);
                { let v = self.m.r32(esi.wrapping_add(0x8C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EAF17);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EAF17); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EADD9, 0x5EAF17);
                { let v = self.m.r32(esi.wrapping_add(0x90)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EAF22);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EAF22); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EADD9, 0x5EAF22);
                { let v = self.m.r32(esi.wrapping_add(0x94)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EAF2D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EAF2D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EADD9, 0x5EAF2D);
                { let v = self.m.r32(esi.wrapping_add(0x98)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EAF38);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EAF38); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EADD9, 0x5EAF38);
                { let v = self.m.r32(esi.wrapping_add(0x9C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EAF43);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EAF43); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EADD9, 0x5EAF43);
                { let v = self.m.r32(esi.wrapping_add(0xA0)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EAF4E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EAF4E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EADD9, 0x5EAF4E);
                { let v = self.m.r32(esi.wrapping_add(0xA4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EAF59);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EAF59); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EADD9, 0x5EAF59);
                { let v = self.m.r32(esi.wrapping_add(0xA8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EAF64);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EAF64); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EADD9, 0x5EAF64);
                let addo = 0x2C;
                esp = esp.wrapping_add(0x2C);
                fl_a = esp; fl_b = addo;
                pc = 0x5EAF67;
                continue;
            }
            0x5EAF67 => {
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

    /// WA 0x5eafdc (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5eafdc(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5EAFDC, 0);
        let mut pc = 0x5EAFDCu32;
        loop {
            match pc {
            0x5EAFDC => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(8));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5EB01A; continue; }
                pc = 0x5EAFE5;
                continue;
            }
            0x5EAFE5 => {
                eax = self.m.r32(esi);
                fl_a = eax; fl_b = self.m.r32(0x695E04);
                if fl_a == fl_b { pc = 0x5EAFF6; continue; }
                pc = 0x5EAFEF;
                continue;
            }
            0x5EAFEF => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EAFF5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EAFF5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EAFDC, 0x5EAFF5);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5EAFF6;
                continue;
            }
            0x5EAFF6 => {
                eax = self.m.r32(esi.wrapping_add(4));
                fl_a = eax; fl_b = self.m.r32(0x695E08);
                if fl_a == fl_b { pc = 0x5EB008; continue; }
                pc = 0x5EB001;
                continue;
            }
            0x5EB001 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EB007);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EB007); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EAFDC, 0x5EB007);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5EB008;
                continue;
            }
            0x5EB008 => {
                esi = self.m.r32(esi.wrapping_add(8));
                fl_a = esi; fl_b = self.m.r32(0x695E0C);
                if fl_a == fl_b { pc = 0x5EB01A; continue; }
                pc = 0x5EB013;
                continue;
            }
            0x5EB013 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EB019);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EB019); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EAFDC, 0x5EB019);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5EB01A;
                continue;
            }
            0x5EB01A => {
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

    /// WA 0x5eb1e4 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5eb1e4(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5EB1E4, 0);
        let mut pc = 0x5EB1E4u32;
        loop {
            match pc {
            0x5EB1E4 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(8));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5EB26B; continue; }
                pc = 0x5EB1ED;
                continue;
            }
            0x5EB1ED => {
                eax = self.m.r32(esi.wrapping_add(0xC));
                fl_a = eax; fl_b = self.m.r32(0x695E10);
                if fl_a == fl_b { pc = 0x5EB1FF; continue; }
                pc = 0x5EB1F8;
                continue;
            }
            0x5EB1F8 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EB1FE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EB1FE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EB1E4, 0x5EB1FE);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5EB1FF;
                continue;
            }
            0x5EB1FF => {
                eax = self.m.r32(esi.wrapping_add(0x10));
                fl_a = eax; fl_b = self.m.r32(0x695E14);
                if fl_a == fl_b { pc = 0x5EB211; continue; }
                pc = 0x5EB20A;
                continue;
            }
            0x5EB20A => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EB210);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EB210); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EB1E4, 0x5EB210);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5EB211;
                continue;
            }
            0x5EB211 => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                fl_a = eax; fl_b = self.m.r32(0x695E18);
                if fl_a == fl_b { pc = 0x5EB223; continue; }
                pc = 0x5EB21C;
                continue;
            }
            0x5EB21C => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EB222);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EB222); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EB1E4, 0x5EB222);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5EB223;
                continue;
            }
            0x5EB223 => {
                eax = self.m.r32(esi.wrapping_add(0x18));
                fl_a = eax; fl_b = self.m.r32(0x695E1C);
                if fl_a == fl_b { pc = 0x5EB235; continue; }
                pc = 0x5EB22E;
                continue;
            }
            0x5EB22E => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EB234);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EB234); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EB1E4, 0x5EB234);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5EB235;
                continue;
            }
            0x5EB235 => {
                eax = self.m.r32(esi.wrapping_add(0x1C));
                fl_a = eax; fl_b = self.m.r32(0x695E20);
                if fl_a == fl_b { pc = 0x5EB247; continue; }
                pc = 0x5EB240;
                continue;
            }
            0x5EB240 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EB246);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EB246); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EB1E4, 0x5EB246);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5EB247;
                continue;
            }
            0x5EB247 => {
                eax = self.m.r32(esi.wrapping_add(0x20));
                fl_a = eax; fl_b = self.m.r32(0x695E24);
                if fl_a == fl_b { pc = 0x5EB259; continue; }
                pc = 0x5EB252;
                continue;
            }
            0x5EB252 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EB258);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EB258); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EB1E4, 0x5EB258);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5EB259;
                continue;
            }
            0x5EB259 => {
                esi = self.m.r32(esi.wrapping_add(0x24));
                fl_a = esi; fl_b = self.m.r32(0x695E28);
                if fl_a == fl_b { pc = 0x5EB26B; continue; }
                pc = 0x5EB264;
                continue;
            }
            0x5EB264 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EB26A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5EB26A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EB1E4, 0x5EB26A);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5EB26B;
                continue;
            }
            0x5EB26B => {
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

    /// WA 0x5eb8c6 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5eb8c6(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5EB8C6, 0);
        let mut pc = 0x5EB8C6u32;
        loop {
            match pc {
            0x5EB8C6 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EB8CB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcd75(&mut r) { self.gen_bt.push(0x5EB8CB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EB8C6, 0x5EB8CB);
                ecx = eax;
                eax = self.m.r32(ecx.wrapping_add(0x6C));
                fl_a = eax; fl_b = self.m.r32(0x696B48);
                if fl_a == fl_b { pc = 0x5EB8E8; continue; }
                pc = 0x5EB8D8;
                continue;
            }
            0x5EB8D8 => {
                edx = self.m.r32(0x696A64);
                fl_a = self.m.r32(ecx.wrapping_add(0x70)) & edx; fl_b = 0;
                if fl_a != 0 { pc = 0x5EB8E8; continue; }
                pc = 0x5EB8E3;
                continue;
            }
            0x5EB8E3 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5EB8E8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5deff0(&mut r) { self.gen_bt.push(0x5EB8E8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5EB8C6, 0x5EB8E8);
                pc = 0x5EB8E8;
                continue;
            }
            0x5EB8E8 => {
                eax = self.m.r32(eax.wrapping_add(4));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

}
