//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x570380 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_570380(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x570380, 0);
        let mut pc = 0x570380u32;
        loop {
            match pc {
            0x570380 => {
                eax = self.m.r32(ecx.wrapping_add(0x488));
                eax = self.m.r32(eax.wrapping_add(0x24));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ecx.wrapping_add(0x4BC));
                ecx = (((self.m.r8(eax.wrapping_add(0xDB0B)) as u32) as u8 as i8 as i32) as u32);
                eax = self.m.r32(eax.wrapping_add(0xD778));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                edx = (edx & !0xFF) | (((fl_a == 0) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(3);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x500; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x8B1798; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5703BE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_564800(&mut r) { self.gen_bt.push(0x5703BE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570380, 0x5703BE);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5703D9; continue; }
                pc = 0x5703C2;
                continue;
            }
            0x5703C2 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x8B1798; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5703D0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3b76(&mut r) { self.gen_bt.push(0x5703D0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570380, 0x5703D0);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5703D6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3792(&mut r) { self.gen_bt.push(0x5703D6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570380, 0x5703D6);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                pc = 0x5703D9;
                continue;
            }
            0x5703D9 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x5703e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5703e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5703E0, 0);
        let mut pc = 0x5703E0u32;
        loop {
            match pc {
            0x5703E0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60A106; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x624;
                esp = esp.wrapping_sub(0x624);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x638));
                eax = self.m.r32(ebx.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(4));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570417);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x570417); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5703E0, 0x570417);
                ecx = self.m.r32(ebx.wrapping_add(0x488));
                ecx = self.m.r32(ecx.wrapping_add(4));
                edx = self.m.r32(ecx);
                self.m.w32(esp.wrapping_add(0x28), (eax));
                eax = self.m.r32(edx.wrapping_add(0x14));
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57042D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57042D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5703E0, 0x57042D);
                edx = self.m.r32(ebx.wrapping_add(0x488));
                esi = (((self.m.r16(eax) as u32) as u16 as i16 as i32) as u32);
                ecx = self.m.r32(edx.wrapping_add(0x7338));
                fl_a = ecx; fl_b = esi;
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57045E; continue; }
                pc = 0x570444;
                continue;
            }
            0x570444 => {
                esi = (((self.m.r16(eax.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                fl_a = ecx; fl_b = esi;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x57045E; continue; }
                pc = 0x57044C;
                continue;
            }
            0x57044C => {
                fl_a = (((self.m.r8(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x404)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x57045E; continue; }
                pc = 0x570456;
                continue;
            }
            0x570456 => {
                ecx = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(4));
                self.m.w32(esp.wrapping_add(0x20), (ecx));
                pc = 0x57045E;
                continue;
            }
            0x57045E => {
                esi = self.m.r32(edx.wrapping_add(0x24));
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(esi.wrapping_add(0x44C)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                self.m.w32(esp.wrapping_add(0x10), (ebp));
                if fl_a <= fl_b { pc = 0x5706B2; continue; }
                pc = 0x570474;
                continue;
            }
            0x570474 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x28), (edi));
                pc = 0x570480;
                continue;
            }
            0x570480 => {
                fl_a = self.m.r32(edi.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x468)); fl_b = 0;
                if fl_a != fl_b { pc = 0x570688; continue; }
                pc = 0x57048E;
                continue;
            }
            0x57048E => {
                eax = edi.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x46C);
                { let v = 0x300; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x3C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5704A5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5704A5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5703E0, 0x5704A5);
                eax = edi.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x76C);
                { let v = 0x300; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x348);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5704BF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5704BF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5703E0, 0x5704BF);
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5704C6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5704C6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5703E0, 0x5704C6);
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5704D2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5704D2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5703E0, 0x5704D2);
                let addo = 0x28;
                esp = esp.wrapping_add(0x28);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x1C), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x63C), (0));
                if fl_a == 0 { pc = 0x5704FF; continue; }
                pc = 0x5704E8;
                continue;
            }
            0x5704E8 => {
                ecx = 8;
                { let v = 0x18; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx.wrapping_add(0x18);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5704F7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x5704F7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5703E0, 0x5704F7);
                self.m.w32(esi, (0x664144));
                pc = 0x570501;
                continue;
            }
            0x5704FF => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x570501;
                continue;
            }
            0x570501 => {
                self.m.w32(esp.wrapping_add(0x63C), (0xFFFFFFFF));
                ecx = self.m.r32(ebx.wrapping_add(0x488));
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ecx.wrapping_add(ebp.wrapping_mul(8)).wrapping_add(0x434), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570520);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x570520); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5703E0, 0x570520);
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57052C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x57052C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5703E0, 0x57052C);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x1C), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x63C), (1));
                if fl_a == 0 { pc = 0x570559; continue; }
                pc = 0x570542;
                continue;
            }
            0x570542 => {
                ecx = 8;
                { let v = 0x18; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx.wrapping_add(0x18);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570551);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x570551); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5703E0, 0x570551);
                self.m.w32(esi, (0x664144));
                pc = 0x57055B;
                continue;
            }
            0x570559 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x57055B;
                continue;
            }
            0x57055B => {
                self.m.w32(esp.wrapping_add(0x63C), (0xFFFFFFFF));
                edx = self.m.r32(ebx.wrapping_add(0x488));
                eax = esp.wrapping_add(0x334);
                self.m.w32(edx.wrapping_add(ebp.wrapping_mul(8)).wrapping_add(0x438), (esi));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (eax));
                pc = 0x570580;
                continue;
            }
            0x570580 => {
                ebp = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x570582;
                continue;
            }
            0x570582 => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                eax = (self.m.r8(ecx.wrapping_add(ebp.wrapping_mul(1))) as u32);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x57065C; continue; }
                pc = 0x570592;
                continue;
            }
            0x570592 => {
                edi = self.m.r32(esp.wrapping_add(0x2C));
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                edx = (self.m.r8(esp.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x34)) as u32);
                ecx = (ecx & !0xFF) | (((self.m.r8(esp.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x35)) as u32)) & 0xFF);
                self.m.w8(esp.wrapping_add(0x10), ((edx & 0xFF)) as u8);
                edx = (self.m.r8(esp.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x36)) as u32);
                eax = self.m.r32(esp.wrapping_add(0x644));
                self.m.w8(esp.wrapping_add(0x11), ((ecx & 0xFF)) as u8);
                ecx = self.m.r32(eax.wrapping_add(0x488));
                self.m.w8(esp.wrapping_add(0x12), ((edx & 0xFF)) as u8);
                edx = self.m.r32(esp.wrapping_add(0x14));
                esi = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(8)).wrapping_add(0x434));
                edx = self.m.r32(esp.wrapping_add(0x10));
                ecx = esp.wrapping_add(0x1C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5705DA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541340(&mut r) { self.gen_bt.push(0x5705DA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5703E0, 0x5705DA);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi);
                eax = self.m.r32(eax.wrapping_add(0x14));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5705E6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5705E6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5703E0, 0x5705E6);
                ecx = self.m.r32(esp.wrapping_add(0x24));
                edx = (self.m.r8(esp.wrapping_add(0x10)) as u32);
                eax = (ecx & 0xFF);
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w8(esp.wrapping_add(0x10), ((eax & 0xFF)) as u8);
                eax = ((ecx >> 8) & 0xFF);
                ecx = (self.m.r8(esp.wrapping_add(0x11)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = (self.m.r8(esp.wrapping_add(0x12)) as u32);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                edi = self.m.r32(esp.wrapping_add(0x30));
                self.m.w8(esp.wrapping_add(0x11), ((eax & 0xFF)) as u8);
                eax = (self.m.r8(esp.wrapping_add(0x26)) as u32);
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(esp.wrapping_add(0x14));
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w8(esp.wrapping_add(0x12), ((eax & 0xFF)) as u8);
                eax = self.m.r32(esp.wrapping_add(0x644));
                ecx = self.m.r32(eax.wrapping_add(0x488));
                esi = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(8)).wrapping_add(0x438));
                edx = self.m.r32(esp.wrapping_add(0x10));
                ecx = esp.wrapping_add(0x1C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570650);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541340(&mut r) { self.gen_bt.push(0x570650); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5703E0, 0x570650);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi);
                eax = self.m.r32(eax.wrapping_add(0x14));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57065C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57065C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5703E0, 0x57065C);
                pc = 0x57065C;
                continue;
            }
            0x57065C => {
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = ebp; fl_b = 0x18;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x570582; continue; }
                pc = 0x570668;
                continue;
            }
            0x570668 => {
                let addo = 0x18;
                { let v = (self.m.r32(esp.wrapping_add(0x18)).wrapping_add(0x18)); self.m.w32(esp.wrapping_add(0x18), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = addo;
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = 0x20;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x570580; continue; }
                pc = 0x570679;
                continue;
            }
            0x570679 => {
                ebx = self.m.r32(esp.wrapping_add(0x644));
                ebp = self.m.r32(esp.wrapping_add(0x14));
                edi = self.m.r32(esp.wrapping_add(0x28));
                pc = 0x570688;
                continue;
            }
            0x570688 => {
                ecx = self.m.r32(ebx.wrapping_add(0x488));
                esi = self.m.r32(ecx.wrapping_add(0x24));
                edx = (self.m.r8(esi.wrapping_add(0x44C)) as u32);
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                let addo = 0xBB8;
                edi = edi.wrapping_add(0xBB8);
                fl_a = edi; fl_b = addo;
                fl_a = ebp; fl_b = edx;
                self.m.w32(esp.wrapping_add(0x14), (ebp));
                self.m.w32(esp.wrapping_add(0x28), (edi));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x570480; continue; }
                pc = 0x5706B1;
                continue;
            }
            0x5706B1 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5706B2;
                continue;
            }
            0x5706B2 => {
                ecx = self.m.r32(esp.wrapping_add(0x630));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x630;
                esp = esp.wrapping_add(0x630);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5706d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5706d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5706D0, 0);
        let mut pc = 0x5706D0u32;
        loop {
            match pc {
            0x5706D0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60A0DB; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x474;
                esp = esp.wrapping_sub(0x474);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x490));
                eax = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(4));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570707);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x570707); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5706D0, 0x570707);
                self.m.w32(esp.wrapping_add(0x24), (eax));
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                esi = esp.wrapping_add(0x180);
                pc = 0x570718;
                continue;
            }
            0x570718 => {
                edx = (edx & !0xFF) | ((0x3D) & 0xFF);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let p = (eax as i32 as i64) * ((edx & 0xFF) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                edx = (edx & !0xFF) | (((eax & 0xFF)) & 0xFF);
                pc = 0x570720;
                continue;
            }
            0x570720 => {
                eax = (eax & !0xFF) | (((ecx & 0xFF)) & 0xFF);
                ebx = (ebx & !0xFF) | ((0x41) & 0xFF);
                { let p = (eax as i32 as i64) * ((ebx & 0xFF) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ebx = (ebx & !0xFF) | (((edx & 0xFF)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = (((eax & 0xFF)) & 0xFF);
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_sub((eax & 0xFF))) & 0xFF);
                self.m.w8(esi.wrapping_add(ecx.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 3;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x570720; continue; }
                pc = 0x570735;
                continue;
            }
            0x570735 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 3;
                esi = esi.wrapping_add(3);
                fl_a = esi; fl_b = addo;
                fl_a = eax; fl_b = 0x100;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x570718; continue; }
                pc = 0x57074A;
                continue;
            }
            0x57074A => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                esi = esp.wrapping_add(0x2C);
                pc = 0x570750;
                continue;
            }
            0x570750 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x570752;
                continue;
            }
            0x570752 => {
                edx = eax.wrapping_add(ecx.wrapping_mul(1));
                edx = edx & 0x800000FF;
                fl_a = edx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x570765; continue; }
                pc = 0x57075D;
                continue;
            }
            0x57075D => {
                edx = edx.wrapping_sub(1);
                fl_a = edx; fl_b = 0;
                edx = edx | 0xFFFFFF00;
                fl_a = edx; fl_b = 0;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = 0;
                pc = 0x570765;
                continue;
            }
            0x570765 => {
                self.m.w8(esi.wrapping_add(eax.wrapping_mul(1)), ((edx & 0xFF)) as u8);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x14;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x570752; continue; }
                pc = 0x570770;
                continue;
            }
            0x570770 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 0x14;
                esi = esi.wrapping_add(0x14);
                fl_a = esi; fl_b = addo;
                fl_a = ecx; fl_b = 0x11;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x570750; continue; }
                pc = 0x57077B;
                continue;
            }
            0x57077B => {
                eax = self.m.r32(edi.wrapping_add(0x488));
                esi = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(esi.wrapping_add(0x44C)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                self.m.w32(esp.wrapping_add(0x10), (0));
                if fl_a <= fl_b { pc = 0x570983; continue; }
                pc = 0x570799;
                continue;
            }
            0x570799 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x1C), (edi));
                self.m.w32(esp.wrapping_add(0x18), (0x41C));
                pc = 0x5707B4;
                continue;
            }
            0x5707B0 => {
                edi = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x5707B4;
                continue;
            }
            0x5707B4 => {
                eax = edi.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0xA6C);
                { let v = 0x300; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x18C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5707CE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5707CE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5706D0, 0x5707CE);
                eax = edi.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0xD6C);
                { let v = 0x154; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x44);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5707E5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5707E5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5706D0, 0x5707E5);
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5707EC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5707EC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5706D0, 0x5707EC);
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                esi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5707F9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5707F9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5706D0, 0x5707F9);
                let addo = 0x28;
                esp = esp.wrapping_add(0x28);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x24), (esi));
                fl_a = esi; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x48C), (ebx));
                if fl_a == fl_b { pc = 0x570820; continue; }
                pc = 0x57080B;
                continue;
            }
            0x57080B => {
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx.wrapping_add(8);
                edi = ebx.wrapping_add(0x11);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570818);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x570818); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5706D0, 0x570818);
                self.m.w32(esi, (0x664144));
                pc = 0x570822;
                continue;
            }
            0x570820 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x570822;
                continue;
            }
            0x570822 => {
                eax = self.m.r32(esp.wrapping_add(0x494));
                ecx = self.m.r32(esp.wrapping_add(0x18));
                self.m.w32(esp.wrapping_add(0x48C), (0xFFFFFFFF));
                edx = self.m.r32(eax.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(edx.wrapping_mul(1)), (esi));
                eax = self.m.r32(eax.wrapping_add(0x488));
                edx = self.m.r32(eax.wrapping_add(0x7328));
                eax = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                self.m.w32(esp.wrapping_add(0x10), (edx));
                edx = 0x11;
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = ebx;
                esi = edx.wrapping_add(3);
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5708A7; continue; }
                pc = 0x570865;
                continue;
            }
            0x570865 => {
                fl_a = self.m.r32(eax.wrapping_add(0x28)); fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5708A7; continue; }
                pc = 0x57086A;
                continue;
            }
            0x57086A => {
                fl_a = self.m.r32(eax.wrapping_add(0x1C)); fl_b = esi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5708A7; continue; }
                pc = 0x57086F;
                continue;
            }
            0x57086F => {
                fl_a = self.m.r32(eax.wrapping_add(0x20)); fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5708A7; continue; }
                pc = 0x570874;
                continue;
            }
            0x570874 => {
                ebp = self.m.r32(eax.wrapping_add(0x1C));
                fl_a = ebp & ebp; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x57087D; continue; }
                pc = 0x57087B;
                continue;
            }
            0x57087B => {
                ebx = ebp;
                pc = 0x57087D;
                continue;
            }
            0x57087D => {
                ebp = self.m.r32(eax.wrapping_add(0x20));
                fl_a = ebp & ebp; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x570886; continue; }
                pc = 0x570884;
                continue;
            }
            0x570884 => {
                edi = ebp;
                pc = 0x570886;
                continue;
            }
            0x570886 => {
                fl_a = ecx; fl_b = esi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x57088C; continue; }
                pc = 0x57088A;
                continue;
            }
            0x57088A => {
                esi = ecx;
                pc = 0x57088C;
                continue;
            }
            0x57088C => {
                ecx = self.m.r32(eax.wrapping_add(0x28));
                fl_a = ecx; fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x570895; continue; }
                pc = 0x570893;
                continue;
            }
            0x570893 => {
                edx = ecx;
                pc = 0x570895;
                continue;
            }
            0x570895 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                ebp = self.m.r32(eax);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebp);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5708A7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5708A7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5706D0, 0x5708A7);
                pc = 0x5708A7;
                continue;
            }
            0x5708A7 => {
                eax = esp.wrapping_add(0x44);
                ebx = 1;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                pc = 0x5708C0;
                continue;
            }
            0x5708C0 => {
                esi = 1;
                pc = 0x5708D0;
                continue;
            }
            0x5708D0 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                eax = (self.m.r8(ecx.wrapping_add(esi.wrapping_mul(1))) as u32);
                edi = self.m.r32(esp.wrapping_add(0x28));
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                edx = (self.m.r8(esp.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x184)) as u32);
                ecx = (ecx & !0xFF) | (((self.m.r8(esp.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x185)) as u32)) & 0xFF);
                self.m.w8(esp.wrapping_add(0x20), ((edx & 0xFF)) as u8);
                edx = (self.m.r8(esp.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x186)) as u32);
                eax = self.m.r32(esp.wrapping_add(0x494));
                self.m.w8(esp.wrapping_add(0x21), ((ecx & 0xFF)) as u8);
                ecx = self.m.r32(eax.wrapping_add(0x488));
                self.m.w8(esp.wrapping_add(0x22), ((edx & 0xFF)) as u8);
                edx = self.m.r32(esp.wrapping_add(0x18));
                ebp = self.m.r32(edx.wrapping_add(ecx.wrapping_mul(1)));
                edx = self.m.r32(esp.wrapping_add(0x20));
                ecx = esp.wrapping_add(0x2C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570925);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541340(&mut r) { self.gen_bt.push(0x570925); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5706D0, 0x570925);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp);
                eax = self.m.r32(eax.wrapping_add(0x14));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570932);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x570932); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5706D0, 0x570932);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = 0x13;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5708D0; continue; }
                pc = 0x57093A;
                continue;
            }
            0x57093A => {
                let addo = 0x14;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_add(0x14)); self.m.w32(esp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = addo;
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = 0x10;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5708C0; continue; }
                pc = 0x57094B;
                continue;
            }
            0x57094B => {
                ecx = self.m.r32(esp.wrapping_add(0x494));
                edx = self.m.r32(ecx.wrapping_add(0x488));
                esi = self.m.r32(edx.wrapping_add(0x24));
                eax = self.m.r32(esp.wrapping_add(0x14));
                ecx = (self.m.r8(esi.wrapping_add(0x44C)) as u32);
                let addo = 4;
                { let v = (self.m.r32(esp.wrapping_add(0x18)).wrapping_add(4)); self.m.w32(esp.wrapping_add(0x18), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = addo;
                let addo = 0xBB8;
                { let v = (self.m.r32(esp.wrapping_add(0x1C)).wrapping_add(0xBB8)); self.m.w32(esp.wrapping_add(0x1C), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = addo;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = ecx;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5707B0; continue; }
                pc = 0x570982;
                continue;
            }
            0x570982 => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x570983;
                continue;
            }
            0x570983 => {
                ecx = self.m.r32(esp.wrapping_add(0x480));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x480;
                esp = esp.wrapping_add(0x480);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5709a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5709a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5709A0, 0);
        let mut pc = 0x5709A0u32;
        loop {
            match pc {
            0x5709A0 => {
                eax = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(ecx.wrapping_add(0x44C)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a <= fl_b { pc = 0x570A1E; continue; }
                pc = 0x5709B5;
                continue;
            }
            0x5709B5 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0x434;
                pc = 0x5709C0;
                continue;
            }
            0x5709C0 => {
                ebx = 2;
                pc = 0x5709D0;
                continue;
            }
            0x5709D0 => {
                edx = self.m.r32(edi.wrapping_add(0x488));
                fl_a = self.m.r32(esi.wrapping_add(edx.wrapping_mul(1))); fl_b = 0;
                eax = esi.wrapping_add(edx.wrapping_mul(1));
                if fl_a == fl_b { pc = 0x5709FD; continue; }
                pc = 0x5709DF;
                continue;
            }
            0x5709DF => {
                eax = self.m.r32(eax);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5709F0; continue; }
                pc = 0x5709E5;
                continue;
            }
            0x5709E5 => {
                edx = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5709F0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5709F0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5709A0, 0x5709F0);
                pc = 0x5709F0;
                continue;
            }
            0x5709F0 => {
                ecx = self.m.r32(edi.wrapping_add(0x488));
                self.m.w32(esi.wrapping_add(ecx.wrapping_mul(1)), (0));
                pc = 0x5709FD;
                continue;
            }
            0x5709FD => {
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                fl_a = ebx; fl_b = 1;
                ebx = ebx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x5709D0; continue; }
                pc = 0x570A05;
                continue;
            }
            0x570A05 => {
                edx = self.m.r32(edi.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                ecx = (self.m.r8(eax.wrapping_add(0x44C)) as u32);
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = ebp; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5709C0; continue; }
                pc = 0x570A1C;
                continue;
            }
            0x570A1C => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x570A1E;
                continue;
            }
            0x570A1E => {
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

    /// WA 0x570a20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_570a20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x570A20, 0);
        let mut pc = 0x570A20u32;
        loop {
            match pc {
            0x570A20 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                eax = self.m.r32(ebx.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(ecx.wrapping_add(0x44C)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a <= fl_b { pc = 0x570A80; continue; }
                pc = 0x570A3A;
                continue;
            }
            0x570A3A => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0x41C;
                pc = 0x570A40;
                continue;
            }
            0x570A40 => {
                fl_a = self.m.r32(esi.wrapping_add(eax.wrapping_mul(1))); fl_b = 0;
                if fl_a == fl_b { pc = 0x570A65; continue; }
                pc = 0x570A46;
                continue;
            }
            0x570A46 => {
                eax = self.m.r32(esi.wrapping_add(eax.wrapping_mul(1)));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x570A58; continue; }
                pc = 0x570A4D;
                continue;
            }
            0x570A4D => {
                edx = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570A58);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x570A58); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570A20, 0x570A58);
                pc = 0x570A58;
                continue;
            }
            0x570A58 => {
                ecx = self.m.r32(ebx.wrapping_add(0x488));
                self.m.w32(esi.wrapping_add(ecx.wrapping_mul(1)), (0));
                pc = 0x570A65;
                continue;
            }
            0x570A65 => {
                eax = self.m.r32(ebx.wrapping_add(0x488));
                edx = self.m.r32(eax.wrapping_add(0x24));
                ecx = (self.m.r8(edx.wrapping_add(0x44C)) as u32);
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                fl_a = edi; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x570A40; continue; }
                pc = 0x570A7F;
                continue;
            }
            0x570A7F => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x570A80;
                continue;
            }
            0x570A80 => {
                edi = self.m.r32(esp);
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

    /// WA 0x570a90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_570a90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x570A90, 0);
        let mut pc = 0x570A90u32;
        loop {
            match pc {
            0x570A90 => {
                ecx = self.m.r32(eax.wrapping_add(0x488));
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ecx.wrapping_add(4));
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(4));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0xC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x14);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570AB2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x570AB2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570A90, 0x570AB2);
                ecx = self.m.r32(esp.wrapping_add(0xC));
                edi = self.m.r32(esp.wrapping_add(0x10));
                ebx = self.m.r32(esi);
                eax = ecx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebx.wrapping_add(0x48));
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = 0; fl_b = edi;
                edi = 0u32.wrapping_sub(edi);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570ADB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x570ADB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570A90, 0x570ADB);
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x68));
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570AE4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x570AE4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570A90, 0x570AE4);
                ecx = self.m.r32(esp.wrapping_add(0xC));
                edi = self.m.r32(esp.wrapping_add(0x10));
                ebx = self.m.r32(esi);
                eax = ecx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(ebx.wrapping_add(0x48));
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = 0; fl_b = edi;
                edi = 0u32.wrapping_sub(edi);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570B0D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x570B0D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570A90, 0x570B0D);
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x68));
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570B16);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x570B16); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570A90, 0x570B16);
                ecx = self.m.r32(esp.wrapping_add(0xC));
                edi = self.m.r32(esp.wrapping_add(0x10));
                ebx = self.m.r32(esi);
                eax = ecx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = 0; fl_b = edi;
                edi = 0u32.wrapping_sub(edi);
                eax = self.m.r32(ebx.wrapping_add(0x48));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570B3F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x570B3F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570A90, 0x570B3F);
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x68));
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570B48);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x570B48); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570A90, 0x570B48);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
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
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x570b50 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_570b50(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x570B50, 0);
        let mut pc = 0x570B50u32;
        loop {
            match pc {
            0x570B50 => {
                eax = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x611898; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x1C));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x24)); fl_b = ebx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x570C3F; continue; }
                pc = 0x570B78;
                continue;
            }
            0x570B78 => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                ecx = self.m.r32(eax.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0xFFFFFFFF;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x570C3F; continue; }
                pc = 0x570B92;
                continue;
            }
            0x570B92 => {
                { let v = 0x28; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570B99);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x570B99); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570B50, 0x570B99);
                self.m.w32(eax, (ebx));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(eax.wrapping_add(4), (ebx));
                self.m.w32(esp.wrapping_add(0x20), (eax));
                fl_a = eax; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x14), (ebx));
                if fl_a == fl_b { pc = 0x570BBA; continue; }
                pc = 0x570BAD;
                continue;
            }
            0x570BAD => {
                edi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570BB4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fa860(&mut r) { self.gen_bt.push(0x570BB4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570B50, 0x570BB4);
                self.m.w32(esp.wrapping_add(0x20), (eax));
                pc = 0x570BBE;
                continue;
            }
            0x570BBA => {
                self.m.w32(esp.wrapping_add(0x20), (ebx));
                pc = 0x570BBE;
                continue;
            }
            0x570BBE => {
                { let v = 0x90; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x18), (0xFFFFFFFF));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570BD0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x570BD0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570B50, 0x570BD0);
                { let v = 0x70; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570BDB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x570BDB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570B50, 0x570BDB);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = edi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x570BF1; continue; }
                pc = 0x570BE2;
                continue;
            }
            0x570BE2 => {
                ecx = self.m.r32(esp.wrapping_add(0x20));
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570BED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4faa30(&mut r) { self.gen_bt.push(0x570BED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570B50, 0x570BED);
                edi = eax;
                pc = 0x570BF3;
                continue;
            }
            0x570BF1 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x570BF3;
                continue;
            }
            0x570BF3 => {
                ecx = self.m.r32(esp.wrapping_add(0x28));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x6674AC;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570C03);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4faaf0(&mut r) { self.gen_bt.push(0x570C03); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570B50, 0x570C03);
                fl_a = edi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x570C11; continue; }
                pc = 0x570C07;
                continue;
            }
            0x570C07 => {
                eax = self.m.r32(edi);
                edx = self.m.r32(eax);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570C11);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x570C11); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570B50, 0x570C11);
                pc = 0x570C11;
                continue;
            }
            0x570C11 => {
                ecx = self.m.r32(esp.wrapping_add(0x20));
                fl_a = ecx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x570C21; continue; }
                pc = 0x570C19;
                continue;
            }
            0x570C19 => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570C21);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x570C21); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570B50, 0x570C21);
                pc = 0x570C21;
                continue;
            }
            0x570C21 => {
                ecx = self.m.r32(esp.wrapping_add(0x28));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x66ACCC;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570C30);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6300(&mut r) { self.gen_bt.push(0x570C30); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570B50, 0x570C30);
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x570C3F; continue; }
                pc = 0x570C34;
                continue;
            }
            0x570C34 => {
                edx = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570C3F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x570C3F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570B50, 0x570C3F);
                pc = 0x570C3F;
                continue;
            }
            0x570C3F => {
                eax = self.m.r32(esp.wrapping_add(0x24));
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                self.m.w8(esp.wrapping_add(0x28), (0xFF) as u8);
                self.m.w8(esp.wrapping_add(0x29), (0x80) as u8);
                self.m.w8(esp.wrapping_add(0x2A), (0x80) as u8);
                self.m.w8(esp.wrapping_add(0x2B), ((ebx & 0xFF)) as u8);
                ecx = self.m.r32(esp.wrapping_add(0x28));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                if fl_a == fl_b { pc = 0x570CF7; continue; }
                pc = 0x570C66;
                continue;
            }
            0x570C66 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570C6B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5412b0(&mut r) { self.gen_bt.push(0x570C6B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570B50, 0x570C6B);
                self.m.w8(esp.wrapping_add(0x28), (0x80) as u8);
                self.m.w8(esp.wrapping_add(0x29), (0x80) as u8);
                self.m.w8(esp.wrapping_add(0x2A), (0xFF) as u8);
                self.m.w8(esp.wrapping_add(0x2B), ((ebx & 0xFF)) as u8);
                edx = self.m.r32(esp.wrapping_add(0x28));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_add(4), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570C8B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5412b0(&mut r) { self.gen_bt.push(0x570C8B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570B50, 0x570C8B);
                self.m.w32(ebp.wrapping_add(8), (eax));
                self.m.w8(esp.wrapping_add(0x28), (0x80) as u8);
                self.m.w8(esp.wrapping_add(0x29), (0xFF) as u8);
                self.m.w8(esp.wrapping_add(0x2A), (0x80) as u8);
                self.m.w8(esp.wrapping_add(0x2B), ((ebx & 0xFF)) as u8);
                eax = self.m.r32(esp.wrapping_add(0x28));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570CAB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5412b0(&mut r) { self.gen_bt.push(0x570CAB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570B50, 0x570CAB);
                self.m.w8(esp.wrapping_add(0x28), (0xFF) as u8);
                self.m.w8(esp.wrapping_add(0x29), (0xFF) as u8);
                self.m.w8(esp.wrapping_add(0x2A), (0x80) as u8);
                self.m.w8(esp.wrapping_add(0x2B), ((ebx & 0xFF)) as u8);
                ecx = self.m.r32(esp.wrapping_add(0x28));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                self.m.w32(ebp.wrapping_add(0xC), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570CCD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5412b0(&mut r) { self.gen_bt.push(0x570CCD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570B50, 0x570CCD);
                self.m.w8(esp.wrapping_add(0x28), (0xFF) as u8);
                self.m.w8(esp.wrapping_add(0x29), (0x80) as u8);
                self.m.w8(esp.wrapping_add(0x2A), (0xFF) as u8);
                self.m.w8(esp.wrapping_add(0x2B), ((ebx & 0xFF)) as u8);
                edx = self.m.r32(esp.wrapping_add(0x28));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_add(0x10), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570CED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5412b0(&mut r) { self.gen_bt.push(0x570CED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570B50, 0x570CED);
                self.m.w8(esp.wrapping_add(0x28), (0x80) as u8);
                pc = 0x570D81;
                continue;
            }
            0x570CF7 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570CFC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5412b0(&mut r) { self.gen_bt.push(0x570CFC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570B50, 0x570CFC);
                self.m.w8(esp.wrapping_add(0x28), ((ebx & 0xFF)) as u8);
                self.m.w8(esp.wrapping_add(0x29), (0x96) as u8);
                self.m.w8(esp.wrapping_add(0x2A), (0xFF) as u8);
                self.m.w8(esp.wrapping_add(0x2B), ((ebx & 0xFF)) as u8);
                edx = self.m.r32(esp.wrapping_add(0x28));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                self.m.w32(ebp.wrapping_add(4), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570D1D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5412b0(&mut r) { self.gen_bt.push(0x570D1D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570B50, 0x570D1D);
                self.m.w32(ebp.wrapping_add(8), (eax));
                self.m.w8(esp.wrapping_add(0x28), ((ebx & 0xFF)) as u8);
                self.m.w8(esp.wrapping_add(0x29), (0xD0) as u8);
                self.m.w8(esp.wrapping_add(0x2A), ((ebx & 0xFF)) as u8);
                self.m.w8(esp.wrapping_add(0x2B), ((ebx & 0xFF)) as u8);
                eax = self.m.r32(esp.wrapping_add(0x28));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570D3B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5412b0(&mut r) { self.gen_bt.push(0x570D3B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570B50, 0x570D3B);
                self.m.w8(esp.wrapping_add(0x28), (0xFF) as u8);
                self.m.w8(esp.wrapping_add(0x29), (0xFF) as u8);
                self.m.w8(esp.wrapping_add(0x2A), (0x40) as u8);
                self.m.w8(esp.wrapping_add(0x2B), ((ebx & 0xFF)) as u8);
                ecx = self.m.r32(esp.wrapping_add(0x28));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                self.m.w32(ebp.wrapping_add(0xC), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570D5D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5412b0(&mut r) { self.gen_bt.push(0x570D5D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570B50, 0x570D5D);
                self.m.w32(ebp.wrapping_add(0x10), (eax));
                eax = (eax & !0xFF) | ((0xE8) & 0xFF);
                self.m.w8(esp.wrapping_add(0x28), ((eax & 0xFF)) as u8);
                self.m.w8(esp.wrapping_add(0x2A), ((eax & 0xFF)) as u8);
                self.m.w8(esp.wrapping_add(0x29), ((ebx & 0xFF)) as u8);
                self.m.w8(esp.wrapping_add(0x2B), ((ebx & 0xFF)) as u8);
                edx = self.m.r32(esp.wrapping_add(0x28));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570D7C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5412b0(&mut r) { self.gen_bt.push(0x570D7C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570B50, 0x570D7C);
                self.m.w8(esp.wrapping_add(0x28), (0x50) as u8);
                pc = 0x570D81;
                continue;
            }
            0x570D81 => {
                self.m.w32(ebp.wrapping_add(0x14), (eax));
                self.m.w8(esp.wrapping_add(0x29), (0xFF) as u8);
                self.m.w8(esp.wrapping_add(0x2A), (0xFF) as u8);
                self.m.w8(esp.wrapping_add(0x2B), ((ebx & 0xFF)) as u8);
                eax = self.m.r32(esp.wrapping_add(0x28));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570D9E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5412b0(&mut r) { self.gen_bt.push(0x570D9E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570B50, 0x570D9E);
                self.m.w8(esp.wrapping_add(0x28), ((ebx & 0xFF)) as u8);
                self.m.w8(esp.wrapping_add(0x29), ((ebx & 0xFF)) as u8);
                self.m.w8(esp.wrapping_add(0x2A), ((ebx & 0xFF)) as u8);
                self.m.w8(esp.wrapping_add(0x2B), ((ebx & 0xFF)) as u8);
                ecx = self.m.r32(esp.wrapping_add(0x28));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                self.m.w32(ebp.wrapping_add(0x18), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570DBD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5412b0(&mut r) { self.gen_bt.push(0x570DBD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570B50, 0x570DBD);
                self.m.w32(ebp.wrapping_add(0x20), (eax));
                eax = (eax & !0xFF) | ((0x9D) & 0xFF);
                self.m.w8(esp.wrapping_add(0x28), ((eax & 0xFF)) as u8);
                self.m.w8(esp.wrapping_add(0x29), ((eax & 0xFF)) as u8);
                self.m.w8(esp.wrapping_add(0x2A), ((eax & 0xFF)) as u8);
                self.m.w8(esp.wrapping_add(0x2B), ((ebx & 0xFF)) as u8);
                edx = self.m.r32(esp.wrapping_add(0x28));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570DDC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5412b0(&mut r) { self.gen_bt.push(0x570DDC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570B50, 0x570DDC);
                self.m.w32(ebp.wrapping_add(0x1C), (eax));
                self.m.w8(esp.wrapping_add(0x28), (0xFF) as u8);
                self.m.w8(esp.wrapping_add(0x29), (0xFF) as u8);
                self.m.w8(esp.wrapping_add(0x2A), (0xFF) as u8);
                self.m.w8(esp.wrapping_add(0x2B), ((ebx & 0xFF)) as u8);
                eax = self.m.r32(esp.wrapping_add(0x28));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570DFC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5412b0(&mut r) { self.gen_bt.push(0x570DFC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570B50, 0x570DFC);
                ecx = self.m.r32(esp.wrapping_add(0xC));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp.wrapping_add(0x24), (eax));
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
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x570e20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_570e20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x570E20, 0);
        let mut pc = 0x570E20u32;
        loop {
            match pc {
            0x570E20 => {
                fl_a = self.m.r32(esi.wrapping_add(0x4C8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x570E30; continue; }
                pc = 0x570E29;
                continue;
            }
            0x570E29 => {
                eax = 5;
                pc = 0x570E48;
                continue;
            }
            0x570E30 => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0xFFFFFFFF;
                eax = (eax & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                pc = 0x570E48;
                continue;
            }
            0x570E48 => {
                ecx = self.m.r32(esi.wrapping_add(0x4D0));
                edx = self.m.r32(ecx);
                let addo = 0x69;
                eax = eax.wrapping_add(0x69);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x10));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570E5B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x570E5B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570E20, 0x570E5B);
                ecx = self.m.r32(esi.wrapping_add(0x4D0));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x10));
                { let v = 0x20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570E6C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x570E6C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570E20, 0x570E6C);
                ecx = self.m.r32(esi.wrapping_add(0x4D0));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x10));
                { let v = 0x70; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570E7D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x570E7D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570E20, 0x570E7D);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x570e80 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_570e80(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x570E80, 0);
        let mut pc = 0x570E80u32;
        loop {
            match pc {
            0x570E80 => {
                fl_a = esp; fl_b = 0x68;
                esp = esp.wrapping_sub(0x68);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x74));
                eax = self.m.r32(ebx.wrapping_mul(4).wrapping_add(0x6A90E8));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x74));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0xF;
                esi = 0x66ACD8;
                edi = esp.wrapping_add(0x38);
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                self.m.w32(esp.wrapping_add(0x10), (0x66AD18));
                self.m.w32(esp.wrapping_add(0x14), (0x66AD1C));
                self.m.w32(esp.wrapping_add(0x18), (0x66AD20));
                self.m.w32(esp.wrapping_add(0x1C), (0x66AD24));
                self.m.w32(esp.wrapping_add(0x20), (0));
                ecx = self.m.r32(esp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x14);
                { let v = 0x66AD2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r8(esi); self.m.w8(edi, v); esi = esi.wrapping_add(1); edi = edi.wrapping_add(1); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570EE3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x570EE3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570E80, 0x570EE3);
                edx = self.m.r32(ebx.wrapping_mul(4).wrapping_add(0x6A9160));
                edx = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x6A91D4));
                esi = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(esi.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x7308));
                ecx = self.m.r32(ebp.wrapping_add(0x4D0));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x8C));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x40);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x1C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570F1F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x570F1F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570E80, 0x570F1F);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x68;
                esp = esp.wrapping_add(0x68);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x570f30 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_570f30(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x570F30, 0);
        let mut pc = 0x570F30u32;
        loop {
            match pc {
            0x570F30 => {
                edx = self.m.r32(esi.wrapping_add(0x4C0));
                ecx = self.m.r32(esi.wrapping_add(0x4D0));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x88));
                { let v = 0x66AD48; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570F50);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x570F50); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x570F50);
                eax = self.m.r32(esi.wrapping_add(0x4C0));
                ecx = self.m.r32(esi.wrapping_add(0x4D0));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x88));
                { let v = 0x66AD54; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570F70);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x570F70); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x570F70);
                edx = self.m.r32(esi.wrapping_add(0x4C0));
                ecx = self.m.r32(esi.wrapping_add(0x4D0));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x88));
                { let v = 0x66AD60; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570F90);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x570F90); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x570F90);
                eax = self.m.r32(esi.wrapping_add(0x4C0));
                ecx = self.m.r32(esi.wrapping_add(0x4D0));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x88));
                { let v = 0x66AD6C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570FB0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x570FB0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x570FB0);
                edx = self.m.r32(esi.wrapping_add(0x4C0));
                ecx = self.m.r32(esi.wrapping_add(0x4D0));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x88));
                { let v = 0x66AD78; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570FD0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x570FD0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x570FD0);
                eax = self.m.r32(esi.wrapping_add(0x4C0));
                ecx = self.m.r32(esi.wrapping_add(0x4D0));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x88));
                { let v = 0x66AD84; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570FF0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x570FF0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x570FF0);
                edx = self.m.r32(esi.wrapping_add(0x4C0));
                ecx = self.m.r32(esi.wrapping_add(0x4D0));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x88));
                { let v = 0x66AD90; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571010);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x571010); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x571010);
                eax = self.m.r32(esi.wrapping_add(0x4C0));
                ecx = self.m.r32(esi.wrapping_add(0x4D0));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x88));
                { let v = 0x66AD9C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571030);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x571030); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x571030);
                edx = self.m.r32(esi.wrapping_add(0x4C0));
                ecx = self.m.r32(esi.wrapping_add(0x4D0));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x88));
                { let v = 0x66ADA8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 9; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571050);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x571050); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x571050);
                eax = self.m.r32(esi.wrapping_add(0x4C0));
                ecx = self.m.r32(esi.wrapping_add(0x4D0));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x88));
                { let v = 0x66ADB4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571070);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x571070); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x571070);
                edx = self.m.r32(esi.wrapping_add(0x4C0));
                ecx = self.m.r32(esi.wrapping_add(0x4D0));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x88));
                { let v = 0x66ADC0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xB; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571090);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x571090); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x571090);
                eax = self.m.r32(esi.wrapping_add(0x4C0));
                ecx = self.m.r32(esi.wrapping_add(0x4D0));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x88));
                { let v = 0x66ADCC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5710B0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5710B0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x5710B0);
                edx = self.m.r32(esi.wrapping_add(0x4C0));
                ecx = self.m.r32(esi.wrapping_add(0x4D0));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x88));
                { let v = 0x66ADD8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xD; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5710D0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5710D0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x5710D0);
                eax = self.m.r32(esi.wrapping_add(0x4C0));
                ecx = self.m.r32(esi.wrapping_add(0x4D0));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x88));
                { let v = 0x66ADE4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xE; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5710F0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5710F0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x5710F0);
                edx = self.m.r32(esi.wrapping_add(0x4C0));
                ecx = self.m.r32(esi.wrapping_add(0x4D0));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x88));
                { let v = 0x66ADF0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571110);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x571110); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x571110);
                eax = self.m.r32(esi.wrapping_add(0x4C0));
                ecx = self.m.r32(esi.wrapping_add(0x4D0));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x88));
                { let v = 0x66ADFC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571130);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x571130); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x571130);
                edx = self.m.r32(esi.wrapping_add(0x4C0));
                ecx = self.m.r32(esi.wrapping_add(0x4D0));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x88));
                { let v = 0x66AE08; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x11; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571150);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x571150); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x571150);
                eax = self.m.r32(esi.wrapping_add(0x4C0));
                ecx = self.m.r32(esi.wrapping_add(0x4D0));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x88));
                { let v = 0x66AE14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x12; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571170);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x571170); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x571170);
                edx = self.m.r32(esi.wrapping_add(0x4C0));
                ecx = self.m.r32(esi.wrapping_add(0x4D0));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x88));
                { let v = 0x66AE20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x13; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571190);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x571190); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x571190);
                eax = self.m.r32(esi.wrapping_add(0x4C0));
                ecx = self.m.r32(esi.wrapping_add(0x4D0));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x88));
                { let v = 0x66AE2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5711B0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5711B0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x5711B0);
                edx = self.m.r32(esi.wrapping_add(0x4C0));
                ecx = self.m.r32(esi.wrapping_add(0x4D0));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x88));
                { let v = 0x66AE38; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x15; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5711D0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5711D0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x5711D0);
                eax = self.m.r32(esi.wrapping_add(0x4C0));
                ecx = self.m.r32(esi.wrapping_add(0x4D0));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x88));
                { let v = 0x66AE44; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x16; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5711F0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5711F0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x5711F0);
                edx = self.m.r32(esi.wrapping_add(0x4C0));
                ecx = self.m.r32(esi.wrapping_add(0x4D0));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x88));
                { let v = 0x66AE50; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x17; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571210);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x571210); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x571210);
                eax = self.m.r32(esi.wrapping_add(0x4C0));
                ecx = self.m.r32(esi.wrapping_add(0x4D0));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x88));
                { let v = 0x66AE5C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x18; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571230);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x571230); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x571230);
                edx = self.m.r32(esi.wrapping_add(0x4C0));
                ecx = self.m.r32(esi.wrapping_add(0x4D0));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x88));
                { let v = 0x66AE6C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x19; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571250);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x571250); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x571250);
                eax = self.m.r32(esi.wrapping_add(0x4C0));
                ecx = self.m.r32(esi.wrapping_add(0x4D0));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x88));
                { let v = 0x66AE7C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1A; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571270);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x571270); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x571270);
                edx = self.m.r32(esi.wrapping_add(0x4C0));
                ecx = self.m.r32(esi.wrapping_add(0x4D0));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x88));
                { let v = 0x66AE8C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571290);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x571290); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x571290);
                eax = self.m.r32(esi.wrapping_add(0x4C0));
                ecx = self.m.r32(esi.wrapping_add(0x4D0));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x88));
                { let v = 0x66AE9C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5712B0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5712B0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x5712B0);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5712B8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_570e80(&mut r) { self.gen_bt.push(0x5712B8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x5712B8);
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5712C0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_570e80(&mut r) { self.gen_bt.push(0x5712C0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x5712C0);
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5712C8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_570e80(&mut r) { self.gen_bt.push(0x5712C8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x5712C8);
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5712D0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_570e80(&mut r) { self.gen_bt.push(0x5712D0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x5712D0);
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5712D8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_570e80(&mut r) { self.gen_bt.push(0x5712D8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x5712D8);
                { let v = 6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5712E0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_570e80(&mut r) { self.gen_bt.push(0x5712E0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x5712E0);
                { let v = 7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5712E8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_570e80(&mut r) { self.gen_bt.push(0x5712E8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x5712E8);
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5712F0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_570e80(&mut r) { self.gen_bt.push(0x5712F0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x5712F0);
                { let v = 9; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5712F8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_570e80(&mut r) { self.gen_bt.push(0x5712F8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x5712F8);
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571300);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_570e80(&mut r) { self.gen_bt.push(0x571300); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x571300);
                { let v = 0xB; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571308);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_570e80(&mut r) { self.gen_bt.push(0x571308); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x571308);
                { let v = 0xC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571310);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_570e80(&mut r) { self.gen_bt.push(0x571310); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x571310);
                { let v = 0xD; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571318);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_570e80(&mut r) { self.gen_bt.push(0x571318); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x571318);
                { let v = 0xE; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571320);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_570e80(&mut r) { self.gen_bt.push(0x571320); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x571320);
                { let v = 0xF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571328);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_570e80(&mut r) { self.gen_bt.push(0x571328); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x571328);
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571330);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_570e80(&mut r) { self.gen_bt.push(0x571330); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x571330);
                { let v = 0x11; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571338);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_570e80(&mut r) { self.gen_bt.push(0x571338); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x571338);
                { let v = 0x12; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571340);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_570e80(&mut r) { self.gen_bt.push(0x571340); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x571340);
                { let v = 0x13; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571348);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_570e80(&mut r) { self.gen_bt.push(0x571348); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x571348);
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571350);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_570e80(&mut r) { self.gen_bt.push(0x571350); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x571350);
                { let v = 0x15; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571358);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_570e80(&mut r) { self.gen_bt.push(0x571358); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x571358);
                { let v = 0x16; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571360);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_570e80(&mut r) { self.gen_bt.push(0x571360); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x571360);
                { let v = 0x17; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571368);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_570e80(&mut r) { self.gen_bt.push(0x571368); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x571368);
                ecx = self.m.r32(esi.wrapping_add(0x4D0));
                eax = self.m.r32(ecx);
                edx = self.m.r32(esi.wrapping_add(0x488));
                edx = self.m.r32(edx.wrapping_add(0x7328));
                eax = self.m.r32(eax.wrapping_add(0x90));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571387);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x571387); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x570F30, 0x571387);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x571390 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_571390(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x571390, 0);
        let mut pc = 0x571390u32;
        loop {
            match pc {
            0x571390 => {
                edx = self.m.r32(esp.wrapping_add(0xC));
                ecx = self.m.r32(ecx.wrapping_add(0x4D0));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x78));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0xC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x20));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x20));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x20));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x18));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5713BB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5713BB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571390, 0x5713BB);
                esp = esp.wrapping_add(0x1C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5713c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5713c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5713C0, 0);
        let mut pc = 0x5713C0u32;
        loop {
            match pc {
            0x5713C0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0x114;
                esp = esp.wrapping_sub(0x114);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(0x14));
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ecx;
                self.m.w32(esp.wrapping_add(0x10), (0));
                if fl_a == fl_b { pc = 0x571498; continue; }
                pc = 0x5713E6;
                continue;
            }
            0x5713E6 => {
                fl_a = self.m.r32(esi); fl_b = 0;
                if fl_a == fl_b { pc = 0x571498; continue; }
                pc = 0x5713EF;
                continue;
            }
            0x5713EF => {
                edi = self.m.r32(esi.wrapping_add(4));
                pc = 0x5713F2;
                continue;
            }
            0x5713F2 => {
                fl_a = (((self.m.r8(edi) as u32)) & 0xFF); fl_b = ((0x7C) & 0xFF);
                eax = edi.wrapping_add(1);
                if fl_a == fl_b { pc = 0x5713FC; continue; }
                pc = 0x5713FA;
                continue;
            }
            0x5713FA => {
                eax = edi;
                pc = 0x5713FC;
                continue;
            }
            0x5713FC => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x28);
                { let v = 0x65C624; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571410);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x571410); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5713C0, 0x571410);
                ecx = self.m.r32(ebx.wrapping_add(0x4D0));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x7C));
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                eax = esp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571434);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x571434); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5713C0, 0x571434);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x571453; continue; }
                pc = 0x571438;
                continue;
            }
            0x571438 => {
                fl_a = (((self.m.r8(edi) as u32)) & 0xFF); fl_b = ((0x7C) & 0xFF);
                if fl_a != fl_b { pc = 0x571453; continue; }
                pc = 0x57143D;
                continue;
            }
            0x57143D => {
                eax = edi;
                edx = eax.wrapping_add(1);
                pc = 0x571442;
                continue;
            }
            0x571442 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x571442; continue; }
                pc = 0x57144B;
                continue;
            }
            0x57144B => {
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edi = edi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(1);
                pc = 0x5713F2;
                continue;
            }
            0x571453 => {
                ecx = self.m.r32(ebx.wrapping_add(0x4D0));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x18));
                edx = esp.wrapping_add(0x1C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x20);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571472);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x571472); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5713C0, 0x571472);
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571479);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5717a0(&mut r) { self.gen_bt.push(0x571479); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5713C0, 0x571479);
                eax = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(ebp.wrapping_add(0x14));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                ecx = eax.wrapping_add(eax.wrapping_mul(2));
                fl_a = self.m.r32(edx.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(4)); fl_b = 0;
                esi = edx.wrapping_add(ecx.wrapping_mul(4));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                if fl_a != fl_b { pc = 0x5713E6; continue; }
                pc = 0x571498;
                continue;
            }
            0x571498 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5714b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5714b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5714B0, 0);
        let mut pc = 0x5714B0u32;
        loop {
            match pc {
            0x5714B0 => {
                fl_a = esp; fl_b = 0x104;
                esp = esp.wrapping_sub(0x104);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x10C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(0x6AF37C); fl_b = edi;
                if fl_a == fl_b { pc = 0x571520; continue; }
                pc = 0x5714CA;
                continue;
            }
            0x5714CA => {
                esi = 0x6AF378;
                pc = 0x5714D0;
                continue;
            }
            0x5714D0 => {
                fl_a = self.m.r32(esi); fl_b = 0;
                if fl_a == fl_b { pc = 0x571520; continue; }
                pc = 0x5714D5;
                continue;
            }
            0x5714D5 => {
                eax = self.m.r32(esi.wrapping_add(4));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x66AEB4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x18);
                { let v = 0x66AEA8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5714ED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x5714ED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5714B0, 0x5714ED);
                ecx = self.m.r32(ebx.wrapping_add(0x4D4));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x30));
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                eax = esp.wrapping_add(0x10);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571505);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x571505); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5714B0, 0x571505);
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57150C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5717a0(&mut r) { self.gen_bt.push(0x57150C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5714B0, 0x57150C);
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = self.m.r32(edi.wrapping_mul(8).wrapping_add(0x6AF37C)); fl_b = 0;
                esi = edi.wrapping_mul(8).wrapping_add(0x6AF378);
                if fl_a != fl_b { pc = 0x5714D0; continue; }
                pc = 0x571520;
                continue;
            }
            0x571520 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x104;
                esp = esp.wrapping_add(0x104);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x571530 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_571530(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x571530, 0);
        let mut pc = 0x571530u32;
        loop {
            match pc {
            0x571530 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                ebp = ebp | 0xFFFFFFFF;
                fl_a = ebp; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x6EE8)); fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x571595; continue; }
                pc = 0x571540;
                continue;
            }
            0x571540 => {
                ebx = esi.wrapping_add(0x14E8);
                pc = 0x571546;
                continue;
            }
            0x571546 => {
                fl_a = ebp & ebp; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x571624; continue; }
                pc = 0x57154E;
                continue;
            }
            0x57154E => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                eax = ebx;
                pc = 0x571554;
                continue;
            }
            0x571554 => {
                edx = (edx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = (((self.m.r8(ecx) as u32)) & 0xFF);
                if fl_a != fl_b { pc = 0x571574; continue; }
                pc = 0x57155A;
                continue;
            }
            0x57155A => {
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x571570; continue; }
                pc = 0x57155E;
                continue;
            }
            0x57155E => {
                edx = (edx & !0xFF) | (((self.m.r8(eax.wrapping_add(1)) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = (((self.m.r8(ecx.wrapping_add(1)) as u32)) & 0xFF);
                if fl_a != fl_b { pc = 0x571574; continue; }
                pc = 0x571566;
                continue;
            }
            0x571566 => {
                let addo = 2;
                eax = eax.wrapping_add(2);
                fl_a = eax; fl_b = addo;
                let addo = 2;
                ecx = ecx.wrapping_add(2);
                fl_a = ecx; fl_b = addo;
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x571554; continue; }
                pc = 0x571570;
                continue;
            }
            0x571570 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x571579;
                continue;
            }
            0x571574 => {
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                { let c = (fl_a < fl_b) as u32; let a = eax; let b = 0xFFFFFFFF; fl_a = a; fl_b = b; fl_c = c; }
                eax = fl_a.wrapping_sub(fl_b).wrapping_sub(fl_c);
                pc = 0x571579;
                continue;
            }
            0x571579 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x57157F; continue; }
                pc = 0x57157D;
                continue;
            }
            0x57157D => {
                ebp = edi;
                pc = 0x57157F;
                continue;
            }
            0x57157F => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                let addo = 0x40;
                ebx = ebx.wrapping_add(0x40);
                fl_a = ebx; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(esi.wrapping_add(0x6EE8));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x571546; continue; }
                pc = 0x57158D;
                continue;
            }
            0x57158D => {
                fl_a = ebp & ebp; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x571624; continue; }
                pc = 0x571595;
                continue;
            }
            0x571595 => {
                edi = self.m.r32(esi.wrapping_add(0x6EE8));
                ecx = self.m.r32(esi.wrapping_add(0x4D4));
                edx = self.m.r32(esp.wrapping_add(0x1C));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x30));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x7F;
                edi = edi.wrapping_add(0x7F);
                fl_a = edi; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5715B1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5715B1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571530, 0x5715B1);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5715BB; continue; }
                pc = 0x5715B5;
                continue;
            }
            0x5715B5 => {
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
            0x5715BB => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(esp.wrapping_add(0x14));
                ecx = eax;
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = edx.wrapping_add(ecx.wrapping_mul(4));
                ecx = self.m.r32(esi.wrapping_add(0x488));
                edx = self.m.r32(esp.wrapping_add(0x18));
                self.m.w32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x77E4), (edi));
                eax = self.m.r32(esi.wrapping_add(0x6EE8));
                { let v = 0x3F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((eax as u64) >> (32 - 6)) as u32 & 1;
                eax = eax.wrapping_shl(6 & 31);
                fl_a = eax; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x14E8);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5715F7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d34f0(&mut r) { self.gen_bt.push(0x5715F7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571530, 0x5715F7);
                edx = self.m.r32(esi.wrapping_add(0x6EE8));
                fl_c = ((edx as u64) >> (32 - 6)) as u32 & 1;
                edx = edx.wrapping_shl(6 & 31);
                fl_a = edx; fl_b = 0;
                self.m.w8(edx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x1527), (0) as u8);
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0x6EE8)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0x6EE8), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x6EE8)); fl_b = addo;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571619);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5717a0(&mut r) { self.gen_bt.push(0x571619); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571530, 0x571619);
                eax = 1;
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
            0x571624 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(esp.wrapping_add(0x14));
                ecx = eax;
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = edx.wrapping_add(ecx.wrapping_mul(4));
                ecx = self.m.r32(esi.wrapping_add(0x488));
                let addo = 0x7F;
                ebp = ebp.wrapping_add(0x7F);
                fl_a = ebp; fl_b = addo;
                self.m.w32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x77E4), (ebp));
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57164D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5717a0(&mut r) { self.gen_bt.push(0x57164D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571530, 0x57164D);
                edi = self.m.r32(esp);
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

    /// WA 0x571660 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_571660(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x571660, 0);
        let mut pc = 0x571660u32;
        loop {
            match pc {
            0x571660 => {
                fl_a = esp; fl_b = 0x200;
                esp = esp.wrapping_sub(0x200);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x208));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x214));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x571680;
                continue;
            }
            0x571680 => {
                eax = self.m.r32(edi.wrapping_mul(8).wrapping_add(0x6AF774));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x571793; continue; }
                pc = 0x57168F;
                continue;
            }
            0x57168F => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x18);
                { let v = 0x66AEA8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5716A0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x5716A0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571660, 0x5716A0);
                edx = self.m.r32(esp.wrapping_add(0x228));
                ecx = esp.wrapping_add(0x20);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x128);
                { let v = 0x650FD0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5716BF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x5716BF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571660, 0x5716BF);
                eax = self.m.r32(edi.wrapping_mul(8).wrapping_add(0x6AF770));
                let addo = 0x20;
                esp = esp.wrapping_add(0x20);
                fl_a = esp; fl_b = addo;
                ecx = esp.wrapping_add(0x110);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x14);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5716DD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_571530(&mut r) { self.gen_bt.push(0x5716DD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571660, 0x5716DD);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x571710; continue; }
                pc = 0x5716E1;
                continue;
            }
            0x5716E1 => {
                ecx = self.m.r32(edi.wrapping_mul(8).wrapping_add(0x6AF778));
                fl_a = ecx; fl_b = self.m.r32(edi.wrapping_mul(8).wrapping_add(0x6AF770));
                if fl_a != fl_b { pc = 0x57178B; continue; }
                pc = 0x5716F5;
                continue;
            }
            0x5716F5 => {
                edx = self.m.r32(edi.wrapping_mul(8).wrapping_add(0x6AF780));
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edx; fl_b = self.m.r32(edi.wrapping_mul(8).wrapping_add(0x6AF770));
                if fl_a == fl_b { pc = 0x5716F5; continue; }
                pc = 0x571708;
                continue;
            }
            0x571708 => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                pc = 0x571680;
                continue;
            }
            0x571710 => {
                eax = self.m.r32(edi.wrapping_mul(8).wrapping_add(0x6AF778));
                fl_a = eax; fl_b = self.m.r32(edi.wrapping_mul(8).wrapping_add(0x6AF770));
                if fl_a == fl_b { pc = 0x57178B; continue; }
                pc = 0x571720;
                continue;
            }
            0x571720 => {
                edx = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(edi.wrapping_mul(8).wrapping_add(0x6AF774));
                eax = self.m.r32(edx.wrapping_add(0x24));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0xF445;
                eax = eax.wrapping_add(0xF445);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x18);
                { let v = 0x66AEA8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571746);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x571746); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571660, 0x571746);
                eax = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = esp.wrapping_add(0x20);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0xF3C4;
                ecx = ecx.wrapping_add(0xF3C4);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x128);
                { let v = 0x650FD0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57176D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x57176D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571660, 0x57176D);
                edx = self.m.r32(edi.wrapping_mul(8).wrapping_add(0x6AF770));
                let addo = 0x20;
                esp = esp.wrapping_add(0x20);
                fl_a = esp; fl_b = addo;
                eax = esp.wrapping_add(0x110);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x14);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57178B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_571530(&mut r) { self.gen_bt.push(0x57178B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571660, 0x57178B);
                pc = 0x57178B;
                continue;
            }
            0x57178B => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                pc = 0x571680;
                continue;
            }
            0x571793 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x200;
                esp = esp.wrapping_add(0x200);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5717a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5717a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5717A0, 0);
        let mut pc = 0x5717A0u32;
        loop {
            match pc {
            0x5717A0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = 0x60B5A8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x28;
                esp = esp.wrapping_sub(0x28);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                ecx = 1;
                let addo = ecx;
                { let v = (self.m.r32(esi.wrapping_add(0x4D8)).wrapping_add(ecx)); self.m.w32(esi.wrapping_add(0x4D8), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x4D8)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x4D8));
                eax = eax.wrapping_mul(0x64);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = self.m.r32(esi.wrapping_add(0x4DC)) as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5717D2)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                edi = eax;
                eax = self.m.r32(esi.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x7EF8)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x571801; continue; }
                pc = 0x5717EB;
                continue;
            }
            0x5717EB => {
                edx = self.m.r32(0x7A0884);
                self.m.w32(edx.wrapping_add(0x34), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5717F9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_572e30(&mut r) { self.gen_bt.push(0x5717F9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5717A0, 0x5717F9);
                eax = self.m.r32(0x7A0884);
                self.m.w32(eax.wrapping_add(0x34), (ebx));
                pc = 0x571801;
                continue;
            }
            0x571801 => {
                eax = self.m.r32(esi.wrapping_add(0x4E0));
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 4;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5719A7; continue; }
                pc = 0x571817;
                continue;
            }
            0x571817 => {
                ecx = self.m.r32(esi.wrapping_add(0x488));
                fl_a = self.m.r32(ecx.wrapping_add(0x7EF8)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x571836; continue; }
                pc = 0x571825;
                continue;
            }
            0x571825 => {
                fl_a = (((self.m.r8(0x88E485) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x571836; continue; }
                pc = 0x57182D;
                continue;
            }
            0x57182D => {
                eax = edi;
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571836);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5719c0(&mut r) { self.gen_bt.push(0x571836); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5717A0, 0x571836);
                pc = 0x571836;
                continue;
            }
            0x571836 => {
                fl_a = edi; fl_b = 0x64;
                self.m.w32(esi.wrapping_add(0x4E0), (edi));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x571846; continue; }
                pc = 0x571841;
                continue;
            }
            0x571841 => {
                edi = 0x64;
                pc = 0x571846;
                continue;
            }
            0x571846 => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x7EF8)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x5718A2; continue; }
                pc = 0x571854;
                continue;
            }
            0x571854 => {
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x5718A2; continue; }
                pc = 0x571859;
                continue;
            }
            0x571859 => {
                edx = self.m.r32(eax.wrapping_add(0x24));
                ecx = self.m.r32(eax.wrapping_add(8));
                edx = self.m.r32(edx.wrapping_add(0xDAA8));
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
                ebp = self.m.r32(ecx);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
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
                edx = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x10000);
                eax = self.m.r32(ebp.wrapping_add(0xC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x79; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5718A2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5718A2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5717A0, 0x5718A2);
                pc = 0x5718A2;
                continue;
            }
            0x5718A2 => {
                ecx = self.m.r32(esi.wrapping_add(0x488));
                fl_a = self.m.r32(ecx.wrapping_add(0x1C)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x5719A7; continue; }
                pc = 0x5718B1;
                continue;
            }
            0x5718B1 => {
                { let v = 0x120; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x24), (0x100));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5718C3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5718C3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5717A0, 0x5718C3);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x100; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5718D4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5718D4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5717A0, 0x5718D4);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x1C), (ebp));
                self.m.w32(esp.wrapping_add(0x34), (ebx));
                self.m.w32(esp.wrapping_add(0x30), (ebx));
                self.m.w32(esp.wrapping_add(0x2C), (ebx));
                self.m.w32(esp.wrapping_add(0x28), (ebx));
                self.m.w32(esp.wrapping_add(0x24), (ebx));
                ecx = 8;
                eax = esp.wrapping_add(0x1C);
                self.m.w32(esp.wrapping_add(0x40), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571901);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9330(&mut r) { self.gen_bt.push(0x571901); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5717A0, 0x571901);
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x57190E; continue; }
                pc = 0x571905;
                continue;
            }
            0x571905 => {
                self.m.w32(eax, (0xA));
                self.m.w32(eax.wrapping_add(4), (edi));
                pc = 0x57190E;
                continue;
            }
            0x57190E => {
                edx = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(edx.wrapping_add(0x1C));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(8));
                edx = esp.wrapping_add(0x1C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571923);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x571923); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5717A0, 0x571923);
                ecx = self.m.r32(esi.wrapping_add(0x488));
                edi = self.m.r32(ecx.wrapping_add(0x1C));
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571933);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53e380(&mut r) { self.gen_bt.push(0x571933); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5717A0, 0x571933);
                eax = self.m.r32(0x7A0884);
                self.m.w32(edi.wrapping_add(0x1C), (0x64));
                edx = self.m.r32(eax.wrapping_add(0x90));
                edx = edx | self.m.r32(eax.wrapping_add(0x94));
                fl_a = edx; fl_b = 0;
                if fl_a == 0 { pc = 0x571977; continue; }
                pc = 0x57194D;
                continue;
            }
            0x57194D => {
                eax = esp.wrapping_add(0x14);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A39C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571958);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x571958); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5717A0, 0x571958);
                eax = self.m.r32(0x7A0884);
                ecx = self.m.r32(eax.wrapping_add(0x94));
                edx = self.m.r32(eax.wrapping_add(0x90));
                eax = self.m.r32(esp.wrapping_add(0x18));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x18));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x57198C;
                continue;
            }
            0x571977 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xF4240; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A384);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571983);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x571983); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5717A0, 0x571983);
                ecx = 0x3E8;
                { let p = (eax as u64) * (ecx as u64); eax = p as u32; edx = (p >> 32) as u32; fl_a = (edx != 0) as u32; fl_b = 0; }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x57198C;
                continue;
            }
            0x57198C => {
                edx = self.m.r32(esi.wrapping_add(0x488));
                esi = self.m.r32(edx.wrapping_add(0x1C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57199A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53df00(&mut r) { self.gen_bt.push(0x57199A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5717A0, 0x57199A);
                eax = self.m.r32(esp.wrapping_add(0x1C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5719A4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x5719A4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5717A0, 0x5719A4);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x5719A7;
                continue;
            }
            0x5719A7 => {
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
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5719c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5719c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5719C0, 0);
        let mut pc = 0x5719C0u32;
        loop {
            match pc {
            0x5719C0 => {
                fl_a = esp; fl_b = 0x108;
                esp = esp.wrapping_sub(0x108);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                ecx = esp.wrapping_add(0x1C);
                { let v = 0x661658; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5719DC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x5719DC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5719C0, 0x5719DC);
                ecx = self.m.r32(esi.wrapping_add(0x4D0));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(4));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                eax = esp.wrapping_add(0x14);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x14);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5719F6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5719F6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5719C0, 0x5719F6);
                edi = self.m.r32(esp.wrapping_add(0x14));
                ebx = self.m.r32(esp.wrapping_add(0x10));
                ecx = self.m.r32(esi.wrapping_add(0x4D0));
                ebp = self.m.r32(ecx);
                eax = edi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0x48));
                fl_a = 0; fl_b = edi;
                edi = 0u32.wrapping_sub(edi);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = 0; fl_b = ebx;
                ebx = 0u32.wrapping_sub(ebx);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571A23);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x571A23); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5719C0, 0x571A23);
                eax = self.m.r32(esi.wrapping_add(0x4D8));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = self.m.r32(esi.wrapping_add(0x4DC)) as i32 as i64; if d == 0 { return Err(Gap::Insn(0x571A2D)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                ecx = self.m.r32(esi.wrapping_add(0x4D0));
                edi = self.m.r32(ecx);
                edx = self.m.r32(edi.wrapping_add(0x4C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xFFD00000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571A4A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x571A4A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5719C0, 0x571A4A);
                esi = self.m.r32(esi.wrapping_add(0x4D0));
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x68));
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571A59);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x571A59); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5719C0, 0x571A59);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x108;
                esp = esp.wrapping_add(0x108);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x571a70 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_571a70(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x571A70, 0);
        let mut pc = 0x571A70u32;
        loop {
            match pc {
            0x571A70 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x488));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x5A0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x77E4;
                eax = eax.wrapping_add(0x77E4);
                fl_a = eax; fl_b = addo;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571A8B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x571A8B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571A70, 0x571A8B);
                ecx = self.m.r32(esi.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(edx.wrapping_add(0x44C)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a <= fl_b { pc = 0x571AE2; continue; }
                pc = 0x571AA2;
                continue;
            }
            0x571AA2 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x571AA4;
                continue;
            }
            0x571AA4 => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                eax = ecx.wrapping_add(ebx.wrapping_mul(1));
                edx = eax.wrapping_add(0xF507);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0xF486;
                eax = eax.wrapping_add(0xF486);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571AC5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_571660(&mut r) { self.gen_bt.push(0x571AC5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571A70, 0x571AC5);
                eax = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = (self.m.r8(ecx.wrapping_add(0x44C)) as u32);
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                let addo = 0xC2;
                ebx = ebx.wrapping_add(0xC2);
                fl_a = ebx; fl_b = addo;
                fl_a = edi; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x571AA4; continue; }
                pc = 0x571AE2;
                continue;
            }
            0x571AE2 => {
                edi = self.m.r32(esp);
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

    /// WA 0x571af0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_571af0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x571AF0, 0);
        let mut pc = 0x571AF0u32;
        loop {
            match pc {
            0x571AF0 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x571b00 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_571b00(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x571B00, 0);
        let mut pc = 0x571B00u32;
        loop {
            match pc {
            0x571B00 => {
                eax = (eax & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x571b10 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_571b10(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x571B10, 0);
        let mut pc = 0x571B10u32;
        loop {
            match pc {
            0x571B10 => {
                fl_a = (((self.m.r8(esp.wrapping_add(4)) as u32) & 1) & 0xFF); fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                self.m.w32(esi, (0x66AEEC));
                if fl_a == 0 { pc = 0x571B29; continue; }
                pc = 0x571B20;
                continue;
            }
            0x571B20 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571B26);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x571B26); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571B10, 0x571B26);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x571B29;
                continue;
            }
            0x571B29 => {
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

    /// WA 0x571b30 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_571b30(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x571B30, 0);
        let mut pc = 0x571B30u32;
        loop {
            match pc {
            0x571B30 => {
                edx = self.m.r32(ecx.wrapping_add(0x18));
                fl_a = self.m.r32(ecx.wrapping_add(0x14)); fl_b = edx;
                if fl_a != fl_b { pc = 0x571B3B; continue; }
                pc = 0x571B38;
                continue;
            }
            0x571B38 => {
                eax = (eax & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x571B3B => {
                eax = (eax & !0xFF) | (((self.m.r8(edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x1C)) as u32)) & 0xFF);
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                edx = edx & 0xFF;
                fl_a = edx; fl_b = 0;
                self.m.w32(ecx.wrapping_add(0x18), (edx));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x571b50 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_571b50(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x571B50, 0);
        let mut pc = 0x571B50u32;
        loop {
            match pc {
            0x571B50 => {
                fl_a = edx & edx; fl_b = 0;
                ecx = self.m.r32(esp.wrapping_add(4));
                eax = (eax & 0xFF);
                if (fl_a as i32) >= 0 { pc = 0x571B6C; continue; }
                pc = 0x571B5B;
                continue;
            }
            0x571B5B => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x21C)) as u32)) & 0xFF); fl_b = (((edx & 0xFF)) & 0xFF);
                edx = (edx & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                eax = edx;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x571B6C => {
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                fl_a = (((self.m.r8(eax.wrapping_add(0x21C)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x571B7C; continue; }
                pc = 0x571B77;
                continue;
            }
            0x571B77 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x571B7C => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax.wrapping_add(0x11C)) as u32)) & 0xFF);
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x571B8C; continue; }
                pc = 0x571B86;
                continue;
            }
            0x571B86 => {
                self.m.w8(eax.wrapping_add(0x21C), ((edx & 0xFF)) as u8);
                pc = 0x571B8C;
                continue;
            }
            0x571B8C => {
                eax = (ecx & 0xFF);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x571ba0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_571ba0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x571BA0, 0);
        let mut pc = 0x571BA0u32;
        loop {
            match pc {
            0x571BA0 => {
                ecx = eax.wrapping_sub(1);
                fl_a = esp; fl_b = 0x100;
                esp = esp.wrapping_sub(0x100);
                fl_a = ecx; fl_b = 0x6E;
                if fl_a > fl_b { pc = 0x571C80; continue; }
                pc = 0x571BB2;
                continue;
            }
            0x571BB2 => {
                ecx = (self.m.r8(ecx.wrapping_add(0x572198)) as u32);
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x5720CC));
                continue;
            }
            0x571BC0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                eax = (eax & !0xFF) | ((9) & 0xFF);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571BCA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_571b50(&mut r) { self.gen_bt.push(0x571BCA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571BA0, 0x571BCA);
                let addo = 0x100;
                esp = esp.wrapping_add(0x100);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x571BD1 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                eax = (eax & !0xFF) | ((0x20) & 0xFF);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571BDB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_571b50(&mut r) { self.gen_bt.push(0x571BDB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571BA0, 0x571BDB);
                let addo = 0x100;
                esp = esp.wrapping_add(0x100);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x571BE2 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                eax = (eax & !0xFF) | ((0xD) & 0xFF);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571BEC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_571b50(&mut r) { self.gen_bt.push(0x571BEC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571BA0, 0x571BEC);
                let addo = 0x100;
                esp = esp.wrapping_add(0x100);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x571BF3 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                eax = (eax & !0xFF) | ((8) & 0xFF);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571BFD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_571b50(&mut r) { self.gen_bt.push(0x571BFD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571BA0, 0x571BFD);
                let addo = 0x100;
                esp = esp.wrapping_add(0x100);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x571C04 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                eax = (eax & !0xFF) | ((0x25) & 0xFF);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571C0E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_571b50(&mut r) { self.gen_bt.push(0x571C0E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571BA0, 0x571C0E);
                let addo = 0x100;
                esp = esp.wrapping_add(0x100);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x571C15 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                eax = (eax & !0xFF) | ((0x27) & 0xFF);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571C1F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_571b50(&mut r) { self.gen_bt.push(0x571C1F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571BA0, 0x571C1F);
                let addo = 0x100;
                esp = esp.wrapping_add(0x100);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x571C26 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                eax = (eax & !0xFF) | ((0x26) & 0xFF);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571C30);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_571b50(&mut r) { self.gen_bt.push(0x571C30); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571BA0, 0x571C30);
                let addo = 0x100;
                esp = esp.wrapping_add(0x100);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x571C37 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                eax = (eax & !0xFF) | ((0x28) & 0xFF);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571C41);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_571b50(&mut r) { self.gen_bt.push(0x571C41); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571BA0, 0x571C41);
                let addo = 0x100;
                esp = esp.wrapping_add(0x100);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x571C48 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                eax = (eax & !0xFF) | ((0x26) & 0xFF);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571C52);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_571b50(&mut r) { self.gen_bt.push(0x571C52); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571BA0, 0x571C52);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x571CD0; continue; }
                pc = 0x571C56;
                continue;
            }
            0x571C56 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                eax = (eax & !0xFF) | ((0x28) & 0xFF);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571C60);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_571b50(&mut r) { self.gen_bt.push(0x571C60); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571BA0, 0x571C60);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x571CD0; continue; }
                pc = 0x571C64;
                continue;
            }
            0x571C64 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                eax = (eax & !0xFF) | (((eax & 0xFF) | 0xFF) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571C6E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_571b50(&mut r) { self.gen_bt.push(0x571C6E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571BA0, 0x571C6E);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x571CD0; continue; }
                pc = 0x571C72;
                continue;
            }
            0x571C72 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                eax = (eax & !0xFF) | ((0xC) & 0xFF);
                pc = 0x571C77;
                continue;
            }
            0x571C77 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571C7C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_571b50(&mut r) { self.gen_bt.push(0x571C7C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571BA0, 0x571C7C);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x571CD0; continue; }
                pc = 0x571C80;
                continue;
            }
            0x571C80 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                let addo = 0x100;
                esp = esp.wrapping_add(0x100);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x571C89 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                eax = (eax & !0xFF) | ((0x54) & 0xFF);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571C93);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_571b50(&mut r) { self.gen_bt.push(0x571C93); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571BA0, 0x571C93);
                let addo = 0x100;
                esp = esp.wrapping_add(0x100);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x571C9A => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                eax = (eax & !0xFF) | ((0x24) & 0xFF);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571CA4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_571b50(&mut r) { self.gen_bt.push(0x571CA4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571BA0, 0x571CA4);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x571CBF; continue; }
                pc = 0x571CA8;
                continue;
            }
            0x571CA8 => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x12D)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x571CC9; continue; }
                pc = 0x571CB1;
                continue;
            }
            0x571CB1 => {
                self.m.w8(esi.wrapping_add(0x240), (2) as u8);
                self.m.w32(esi.wrapping_add(0x10), (1));
                pc = 0x571CBF;
                continue;
            }
            0x571CBF => {
                eax = self.m.r32(esi.wrapping_add(0x10));
                let addo = 0x100;
                esp = esp.wrapping_add(0x100);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x571CC9 => {
                self.m.w32(esi.wrapping_add(0x10), (0));
                pc = 0x571CD0;
                continue;
            }
            0x571CD0 => {
                eax = 1;
                let addo = 0x100;
                esp = esp.wrapping_add(0x100);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x571CDC => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                eax = (eax & !0xFF) | ((0x24) & 0xFF);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571CE6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_571b50(&mut r) { self.gen_bt.push(0x571CE6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571BA0, 0x571CE6);
                let addo = 0x100;
                esp = esp.wrapping_add(0x100);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x571CED => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x12D)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x571C80; continue; }
                pc = 0x571CF6;
                continue;
            }
            0x571CF6 => {
                eax = (eax & !0xFF) | ((0x25) & 0xFF);
                pc = 0x571CF8;
                continue;
            }
            0x571CF8 => {
                edx = edi;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571D00);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_571b50(&mut r) { self.gen_bt.push(0x571D00); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571BA0, 0x571D00);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x571C80; continue; }
                pc = 0x571D08;
                continue;
            }
            0x571D08 => {
                eax = 1;
                let addo = 0x100;
                esp = esp.wrapping_add(0x100);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x571D14 => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x12D)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x571C80; continue; }
                pc = 0x571D21;
                continue;
            }
            0x571D21 => {
                eax = (eax & !0xFF) | ((0x27) & 0xFF);
                pc = 0x571CF8;
                continue;
            }
            0x571D25 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                eax = (eax & !0xFF) | ((0x23) & 0xFF);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571D2F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_571b50(&mut r) { self.gen_bt.push(0x571D2F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571BA0, 0x571D2F);
                let addo = 0x100;
                esp = esp.wrapping_add(0x100);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x571D36 => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x12D)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x571C80; continue; }
                pc = 0x571D43;
                continue;
            }
            0x571D43 => {
                eax = (eax & !0xFF) | ((0x2E) & 0xFF);
                pc = 0x571CF8;
                continue;
            }
            0x571D47 => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x12D)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x571C80; continue; }
                pc = 0x571D54;
                continue;
            }
            0x571D54 => {
                eax = (eax & !0xFF) | ((8) & 0xFF);
                pc = 0x571CF8;
                continue;
            }
            0x571D58 => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x12C)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x571D81; continue; }
                pc = 0x571D61;
                continue;
            }
            0x571D61 => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x12D)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x571D8E; continue; }
                pc = 0x571D6A;
                continue;
            }
            0x571D6A => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x12E)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x571D81; continue; }
                pc = 0x571D73;
                continue;
            }
            0x571D73 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                eax = (eax & !0xFF) | ((0x2D) & 0xFF);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571D7D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_571b50(&mut r) { self.gen_bt.push(0x571D7D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571BA0, 0x571D7D);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x571D08; continue; }
                pc = 0x571D81;
                continue;
            }
            0x571D81 => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x12D)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x571C80; continue; }
                pc = 0x571D8E;
                continue;
            }
            0x571D8E => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x12C)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x571C80; continue; }
                pc = 0x571D9B;
                continue;
            }
            0x571D9B => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x12E)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x571C80; continue; }
                pc = 0x571DA8;
                continue;
            }
            0x571DA8 => {
                eax = (eax & !0xFF) | ((0x56) & 0xFF);
                pc = 0x571CF8;
                continue;
            }
            0x571DAF => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x12D)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x571C80; continue; }
                pc = 0x571DBC;
                continue;
            }
            0x571DBC => {
                pc = 0x571CF6;
                continue;
            }
            0x571DC1 => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x12D)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x571C80; continue; }
                pc = 0x571DCE;
                continue;
            }
            0x571DCE => {
                eax = (eax & !0xFF) | ((0x27) & 0xFF);
                pc = 0x571CF8;
                continue;
            }
            0x571DD5 => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x12D)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x571C80; continue; }
                pc = 0x571DE2;
                continue;
            }
            0x571DE2 => {
                eax = (eax & !0xFF) | ((0x2E) & 0xFF);
                pc = 0x571CF8;
                continue;
            }
            0x571DE9 => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x12D)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x571C80; continue; }
                pc = 0x571DF6;
                continue;
            }
            0x571DF6 => {
                eax = (eax & !0xFF) | ((8) & 0xFF);
                pc = 0x571CF8;
                continue;
            }
            0x571DFD => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x12C)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x571C80; continue; }
                pc = 0x571E0A;
                continue;
            }
            0x571E0A => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x12E)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x571C80; continue; }
                pc = 0x571E17;
                continue;
            }
            0x571E17 => {
                eax = (eax & !0xFF) | ((0x2E) & 0xFF);
                pc = 0x571CF8;
                continue;
            }
            0x571E1E => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x12C)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x571C80; continue; }
                pc = 0x571E2B;
                continue;
            }
            0x571E2B => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x12E)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x571C80; continue; }
                pc = 0x571E38;
                continue;
            }
            0x571E38 => {
                eax = (eax & !0xFF) | ((0x2E) & 0xFF);
                pc = 0x571CF8;
                continue;
            }
            0x571E3F => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x12C)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x571C80; continue; }
                pc = 0x571E4C;
                continue;
            }
            0x571E4C => {
                pc = 0x571E0A;
                continue;
            }
            0x571E4E => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x12C)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x571C80; continue; }
                pc = 0x571E5B;
                continue;
            }
            0x571E5B => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x12E)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x571C80; continue; }
                pc = 0x571E68;
                continue;
            }
            0x571E68 => {
                eax = (eax & !0xFF) | ((0x2E) & 0xFF);
                pc = 0x571CF8;
                continue;
            }
            0x571E6F => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                eax = (eax & !0xFF) | ((0x1B) & 0xFF);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571E79);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_571b50(&mut r) { self.gen_bt.push(0x571E79); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571BA0, 0x571E79);
                let addo = 0x100;
                esp = esp.wrapping_add(0x100);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x571E80 => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x12C)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x571C80; continue; }
                pc = 0x571E8D;
                continue;
            }
            0x571E8D => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                eax = (eax & !0xFF) | ((0x1B) & 0xFF);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571E97);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_571b50(&mut r) { self.gen_bt.push(0x571E97); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571BA0, 0x571E97);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x571C80; continue; }
                pc = 0x571E9F;
                continue;
            }
            0x571E9F => {
                edx = esp;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(esi.wrapping_add(0x12C), (0) as u8);
                self.m.w8(esi.wrapping_add(0x137), (0) as u8);
                self.m.w8(esi.wrapping_add(0x22C), (0) as u8);
                self.m.w8(esi.wrapping_add(0x237), (0) as u8);
                let tgt = self.m.r32(0x61A574);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571EC5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x571EC5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571BA0, 0x571EC5);
                eax = esp;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(esp.wrapping_add(0x14), (0) as u8);
                self.m.w8(esp.wrapping_add(0x1F), (0) as u8);
                let tgt = self.m.r32(0x61A430);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571ED9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x571ED9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571BA0, 0x571ED9);
                eax = 1;
                let addo = 0x100;
                esp = esp.wrapping_add(0x100);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x571EE5 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                eax = (eax & !0xFF) | ((0x2D) & 0xFF);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571EEF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_571b50(&mut r) { self.gen_bt.push(0x571EEF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571BA0, 0x571EEF);
                let addo = 0x100;
                esp = esp.wrapping_add(0x100);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x571EF6 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                eax = (eax & !0xFF) | ((0x52) & 0xFF);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571F00);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_571b50(&mut r) { self.gen_bt.push(0x571F00); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571BA0, 0x571F00);
                let addo = 0x100;
                esp = esp.wrapping_add(0x100);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x571F07 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                eax = (eax & !0xFF) | ((0x53) & 0xFF);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571F11);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_571b50(&mut r) { self.gen_bt.push(0x571F11); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571BA0, 0x571F11);
                let addo = 0x100;
                esp = esp.wrapping_add(0x100);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x571F18 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                eax = (eax & !0xFF) | ((0x4D) & 0xFF);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571F22);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_571b50(&mut r) { self.gen_bt.push(0x571F22); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571BA0, 0x571F22);
                let addo = 0x100;
                esp = esp.wrapping_add(0x100);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x571F29 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                eax = (eax & !0xFF) | ((0x10) & 0xFF);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571F33);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_571b50(&mut r) { self.gen_bt.push(0x571F33); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571BA0, 0x571F33);
                let addo = 0x100;
                esp = esp.wrapping_add(0x100);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x571F3A => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                eax = (eax & !0xFF) | ((0x12) & 0xFF);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571F44);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_571b50(&mut r) { self.gen_bt.push(0x571F44); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571BA0, 0x571F44);
                let addo = 0x100;
                esp = esp.wrapping_add(0x100);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x571F4B => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((7) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF).wrapping_sub(7)) & 0xFF);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571F55);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_571b50(&mut r) { self.gen_bt.push(0x571F55); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571BA0, 0x571F55);
                let addo = 0x100;
                esp = esp.wrapping_add(0x100);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x571F5C => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                eax = (eax & !0xFF) | ((0x30) & 0xFF);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571F66);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_571b50(&mut r) { self.gen_bt.push(0x571F66); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571BA0, 0x571F66);
                let addo = 0x100;
                esp = esp.wrapping_add(0x100);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x571F6D => {
                ecx = self.m.r32(0x7749A0);
                edx = self.m.r32(ecx.wrapping_add(0xF384));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((edx & 0xFF) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x571F98; continue; }
                pc = 0x571F84;
                continue;
            }
            0x571F84 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x29; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A434);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571F8E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x571F8E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571BA0, 0x571F8E);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571F96);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_571b50(&mut r) { self.gen_bt.push(0x571F96); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571BA0, 0x571F96);
                ebx = eax;
                pc = 0x571F98;
                continue;
            }
            0x571F98 => {
                eax = self.m.r32(0x7749A0);
                ecx = self.m.r32(eax.wrapping_add(0xF384));
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((ecx & 0xFF) & 2) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x571FBD; continue; }
                pc = 0x571FAB;
                continue;
            }
            0x571FAB => {
                { let v = 0x60; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A42C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571FB3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x571FB3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571BA0, 0x571FB3);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571FBB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_571b50(&mut r) { self.gen_bt.push(0x571FBB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571BA0, 0x571FBB);
                ebx = ebx | eax;
                fl_a = ebx; fl_b = 0;
                pc = 0x571FBD;
                continue;
            }
            0x571FBD => {
                eax = ebx;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x100;
                esp = esp.wrapping_add(0x100);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x571FC7 => {
                let addo = ((0x2D) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF).wrapping_add(0x2D)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571FD1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_571b50(&mut r) { self.gen_bt.push(0x571FD1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571BA0, 0x571FD1);
                let addo = 0x100;
                esp = esp.wrapping_add(0x100);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x571FD8 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                eax = (eax & !0xFF) | ((0xBD) & 0xFF);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571FE2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_571b50(&mut r) { self.gen_bt.push(0x571FE2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571BA0, 0x571FE2);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x571CD0; continue; }
                pc = 0x571FEA;
                continue;
            }
            0x571FEA => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                eax = (eax & !0xFF) | ((0x6D) & 0xFF);
                pc = 0x571C77;
                continue;
            }
            0x571FF4 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                eax = (eax & !0xFF) | ((0x6B) & 0xFF);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x571FFE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_571b50(&mut r) { self.gen_bt.push(0x571FFE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571BA0, 0x571FFE);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x571CD0; continue; }
                pc = 0x572006;
                continue;
            }
            0x572006 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                eax = (eax & !0xFF) | ((0xBB) & 0xFF);
                pc = 0x571C77;
                continue;
            }
            0x572010 => {
                let addo = ((0x1F) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF).wrapping_add(0x1F)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57201A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_571b50(&mut r) { self.gen_bt.push(0x57201A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571BA0, 0x57201A);
                let addo = 0x100;
                esp = esp.wrapping_add(0x100);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x572021 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                eax = (eax & !0xFF) | ((0x11) & 0xFF);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57202B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_571b50(&mut r) { self.gen_bt.push(0x57202B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571BA0, 0x57202B);
                let addo = 0x100;
                esp = esp.wrapping_add(0x100);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x572032 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                eax = (eax & !0xFF) | ((0x22) & 0xFF);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57203C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_571b50(&mut r) { self.gen_bt.push(0x57203C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571BA0, 0x57203C);
                let addo = 0x100;
                esp = esp.wrapping_add(0x100);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x572043 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                eax = (eax & !0xFF) | ((0x21) & 0xFF);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57204D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_571b50(&mut r) { self.gen_bt.push(0x57204D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571BA0, 0x57204D);
                let addo = 0x100;
                esp = esp.wrapping_add(0x100);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x572054 => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x12D)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x571C80; continue; }
                pc = 0x572061;
                continue;
            }
            0x572061 => {
                eax = (eax & !0xFF) | ((0x22) & 0xFF);
                pc = 0x571CF8;
                continue;
            }
            0x572068 => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x12D)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x571C80; continue; }
                pc = 0x572075;
                continue;
            }
            0x572075 => {
                eax = (eax & !0xFF) | ((0x21) & 0xFF);
                pc = 0x571CF8;
                continue;
            }
            0x57207C => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x12D)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x571C80; continue; }
                pc = 0x572089;
                continue;
            }
            0x572089 => {
                eax = (eax & !0xFF) | ((0x28) & 0xFF);
                pc = 0x571CF8;
                continue;
            }
            0x572090 => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x12D)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x571C80; continue; }
                pc = 0x57209D;
                continue;
            }
            0x57209D => {
                eax = (eax & !0xFF) | ((0x26) & 0xFF);
                pc = 0x571CF8;
                continue;
            }
            0x5720A4 => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x34) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF).wrapping_sub(0x34)) & 0xFF);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5720AE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_571b50(&mut r) { self.gen_bt.push(0x5720AE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571BA0, 0x5720AE);
                let addo = 0x100;
                esp = esp.wrapping_add(0x100);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5720B5 => {
                { let v = 0x91; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A630);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5720C0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5720C0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x571BA0, 0x5720C0);
                eax = eax & 1;
                fl_a = eax; fl_b = 0;
                let addo = 0x100;
                esp = esp.wrapping_add(0x100);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x572210 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_572210(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x572210, 0);
        let mut pc = 0x572210u32;
        loop {
            match pc {
            0x572210 => {
                eax = self.m.r32(esp.wrapping_add(4));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57221F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_571ba0(&mut r) { self.gen_bt.push(0x57221F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x572210, 0x57221F);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x572230 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_572230(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x572230, 0);
        let mut pc = 0x572230u32;
        loop {
            match pc {
            0x572230 => {
                eax = self.m.r32(esp.wrapping_add(4));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 1;
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x572242);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_571ba0(&mut r) { self.gen_bt.push(0x572242); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x572230, 0x572242);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x572250 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_572250(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x572250, 0);
        let mut pc = 0x572250u32;
        loop {
            match pc {
            0x572250 => {
                eax = self.m.r32(esp.wrapping_add(4));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 2;
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x572262);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_571ba0(&mut r) { self.gen_bt.push(0x572262); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x572250, 0x572262);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x572270 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_572270(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x572270, 0);
        let mut pc = 0x572270u32;
        loop {
            match pc {
            0x572270 => {
                eax = self.m.r32(esp.wrapping_add(4));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = edi | 0xFFFFFFFF;
                fl_a = edi; fl_b = 0;
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x572280);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_571ba0(&mut r) { self.gen_bt.push(0x572280); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x572270, 0x572280);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x572290 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_572290(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x572290, 0);
        let mut pc = 0x572290u32;
        loop {
            match pc {
            0x572290 => {
                fl_a = esp; fl_b = 0x1C;
                esp = esp.wrapping_sub(0x1C);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(0x61A5D8);
                pc = 0x5722A0;
                continue;
            }
            0x5722A0 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x109; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x100; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x14);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5722B5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5722B5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x572290, 0x5722B5);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5722A0; continue; }
                pc = 0x5722B9;
                continue;
            }
            0x5722B9 => {
                esi = self.m.r32(esp.wrapping_add(0x24));
                let addo = 0x11C;
                esi = esi.wrapping_add(0x11C);
                fl_a = esi; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A574);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5722CA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5722CA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x572290, 0x5722CA);
                eax = esi;
                edx = 0x100;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5722D2;
                continue;
            }
            0x5722D2 => {
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                ecx = (ecx & !0xFF) | ((((fl_a as u8 as i8) < (fl_b as u8 as i8)) as u32) & 0xFF);
                self.m.w8(eax, ((ecx & 0xFF)) as u8);
                self.m.w8(eax.wrapping_add(0x100), ((ecx & 0xFF)) as u8);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x5722D2; continue; }
                pc = 0x5722E8;
                continue;
            }
            0x5722E8 => {
                let addo = 0x1C;
                esp = esp.wrapping_add(0x1C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x572320 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_572320(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x572320, 0);
        let mut pc = 0x572320u32;
        loop {
            match pc {
            0x572320 => {
                fl_a = esp; fl_b = 0x14;
                esp = esp.wrapping_sub(0x14);
                let tgt = self.m.r32(0x61A540);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x572329);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x572329); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x572320, 0x572329);
                ecx = self.m.r32(0x7A0884);
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(8));
                if fl_a == fl_b { pc = 0x5723C8; continue; }
                pc = 0x572338;
                continue;
            }
            0x572338 => {
                fl_a = eax; fl_b = self.m.r32(0x6B390C);
                if fl_a == fl_b { pc = 0x5723C8; continue; }
                pc = 0x572344;
                continue;
            }
            0x572344 => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x572356; continue; }
                pc = 0x57234D;
                continue;
            }
            0x57234D => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x57235E; continue; }
                pc = 0x572352;
                continue;
            }
            0x572352 => {
                { let v = 0x30; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x572358;
                continue;
            }
            0x572356 => {
                { let v = 0x40; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x572358;
                continue;
            }
            0x572358 => {
                let tgt = self.m.r32(0x61A598);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57235E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57235E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x572320, 0x57235E);
                pc = 0x57235E;
                continue;
            }
            0x57235E => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(esp.wrapping_add(0x18)) as u32)) & 0xFF); fl_b = (((eax & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5723C8; continue; }
                pc = 0x572366;
                continue;
            }
            0x572366 => {
                ecx = self.m.r32(0x7A0840);
                fl_a = ecx; fl_b = eax;
                edx = self.m.r32(0x6B390C);
                if fl_a != fl_b { pc = 0x57238F; continue; }
                pc = 0x572376;
                continue;
            }
            0x572376 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A674);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57237F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57237F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x572320, 0x57237F);
                self.m.w32(0x7A0844, (1));
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x57238F => {
                self.m.w32(esp.wrapping_add(0x10), (eax));
                self.m.w32(esp, (eax));
                self.m.w32(esp.wrapping_add(4), (eax));
                self.m.w32(esp.wrapping_add(8), (eax));
                self.m.w32(esp.wrapping_add(0xC), (eax));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                eax = esp;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(4), (0x14));
                self.m.w32(esp.wrapping_add(8), (edx));
                self.m.w32(esp.wrapping_add(0xC), (0xE));
                self.m.w32(esp.wrapping_add(0x10), (0xF));
                let tgt = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5723C8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5723C8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x572320, 0x5723C8);
                pc = 0x5723C8;
                continue;
            }
            0x5723C8 => {
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5723d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5723d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5723D0, 0);
        let mut pc = 0x5723D0u32;
        loop {
            match pc {
            0x5723D0 => {
                edx = self.m.r32(ecx.wrapping_add(4));
                fl_a = self.m.r32(edx); fl_b = 0;
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x20));
                edx = (edx & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5723E3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5723E3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5723D0, 0x5723E3);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5725b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5725b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5725B0, 0);
        let mut pc = 0x5725B0u32;
        loop {
            match pc {
            0x5725B0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A668);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5725BB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5725BB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5725B0, 0x5725BB);
                esi = self.m.r32(0x7A0884);
                edi = self.m.r32(esi.wrapping_add(0xA4));
                { let v = 0x100; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi.wrapping_add(0x11C);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x2C), (0));
                self.m.w32(esi.wrapping_add(0x88), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5725EB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5725EB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5725B0, 0x5725EB);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = 0x100; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x21C;
                edi = edi.wrapping_add(0x21C);
                fl_a = edi; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x572601);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x572601); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5725B0, 0x572601);
                ecx = self.m.r32(esi.wrapping_add(0x74));
                edx = self.m.r32(esi.wrapping_add(0x70));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A580);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x572612);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x572612); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5725B0, 0x572612);
                { let v = 0x7C0534; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57261C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_40d250(&mut r) { self.gen_bt.push(0x57261C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5725B0, 0x57261C);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x572620 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_572620(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x572620, 0);
        let mut pc = 0x572620u32;
        loop {
            match pc {
            0x572620 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(0x7A0884);
                let addo = 0x70;
                eax = eax.wrapping_add(0x70);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A5EC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x572630);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x572630); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x572620, 0x572630);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x572635);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_573180(&mut r) { self.gen_bt.push(0x572635); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x572620, 0x572635);
                eax = self.m.r32(0x7A0884);
                ecx = self.m.r32(eax.wrapping_add(0xA4));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax.wrapping_add(0x2C), (1));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57264D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_572290(&mut r) { self.gen_bt.push(0x57264D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x572620, 0x57264D);
                { let v = 0x7C0534; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x572657);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_40d250(&mut r) { self.gen_bt.push(0x572657); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x572620, 0x572657);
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

    /// WA 0x572660 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_572660(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x572660, 0);
        let mut pc = 0x572660u32;
        loop {
            match pc {
            0x572660 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0x9C;
                esp = esp.wrapping_sub(0x9C);
                fl_a = self.m.r32(0x6B39BC); fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(0xC));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x5726E6; continue; }
                pc = 0x57267B;
                continue;
            }
            0x57267B => {
                fl_a = self.m.r32(0x7A0860); fl_b = 0;
                if fl_a != fl_b { pc = 0x5726E6; continue; }
                pc = 0x572684;
                continue;
            }
            0x572684 => {
                eax = esi.wrapping_sub(0x100);
                fl_a = eax; fl_b = 9;
                if fl_a <= fl_b { pc = 0x5726A2; continue; }
                pc = 0x57268F;
                continue;
            }
            0x57268F => {
                ecx = esi.wrapping_sub(0x200);
                fl_a = ecx; fl_b = 0xE;
                if fl_a <= fl_b { pc = 0x5726A2; continue; }
                pc = 0x57269A;
                continue;
            }
            0x57269A => {
                fl_a = esi; fl_b = 0x311;
                if fl_a != fl_b { pc = 0x5726E6; continue; }
                pc = 0x5726A2;
                continue;
            }
            0x5726A2 => {
                eax = self.m.r32(0x7A0884);
                edx = esi.wrapping_sub(0x104);
                fl_a = edx; fl_b = 3;
                if fl_a > fl_b { pc = 0x5726BB; continue; }
                pc = 0x5726B2;
                continue;
            }
            0x5726B2 => {
                fl_a = self.m.r32(eax.wrapping_add(0x2C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5726BB; continue; }
                pc = 0x5726B8;
                continue;
            }
            0x5726B8 => {
                fl_a = esi; fl_b = 4;
                esi = esi.wrapping_sub(4);
                pc = 0x5726BB;
                continue;
            }
            0x5726BB => {
                fl_a = esi; fl_b = 0x200;
                ebx = self.m.r32(ebp.wrapping_add(0x10));
                if fl_a > fl_b { pc = 0x572A68; continue; }
                pc = 0x5726CA;
                continue;
            }
            0x5726CA => {
                if fl_a == fl_b { pc = 0x572997; continue; }
                pc = 0x5726D0;
                continue;
            }
            0x5726D0 => {
                ecx = esi.wrapping_sub(0x100);
                fl_a = ecx; fl_b = 5;
                if fl_a > fl_b { pc = 0x572B98; continue; }
                pc = 0x5726DF;
                continue;
            }
            0x5726DF => {
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x572BB4));
                continue;
            }
            0x5726E6 => {
                eax = self.m.r32(ebp.wrapping_add(0x14));
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                edx = self.m.r32(ebp.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x6B39C4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5726F9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5726F9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x572660, 0x5726F9);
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
            0x572702 => {
                fl_a = self.m.r32(eax.wrapping_add(0x2C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x572B98; continue; }
                pc = 0x57270C;
                continue;
            }
            0x57270C => {
                fl_a = self.m.r32(eax.wrapping_add(0x28)); fl_b = 0;
                if fl_a != fl_b { pc = 0x572742; continue; }
                pc = 0x572712;
                continue;
            }
            0x572712 => {
                eax = self.m.r32(eax.wrapping_add(0xA4));
                esi = self.m.r32(eax.wrapping_add(0x14));
                ecx = esi.wrapping_add(1);
                ecx = ecx & 0xFF;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0x18));
                if fl_a == fl_b { pc = 0x572749; continue; }
                pc = 0x572729;
                continue;
            }
            0x572729 => {
                edx = (edx & !0xFF) | (((self.m.r8(ebp.wrapping_add(0x10)) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x572749; continue; }
                pc = 0x572730;
                continue;
            }
            0x572730 => {
                self.m.w8(esi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x1C), ((edx & 0xFF)) as u8);
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                eax = 0;
                fl_a = 0; fl_b = 0;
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
            0x572742 => {
                self.m.w32(eax.wrapping_add(0x3C), (1));
                pc = 0x572749;
                continue;
            }
            0x572749 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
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
            0x572754 => {
                fl_a = self.m.r32(eax.wrapping_add(0x2C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x572B98; continue; }
                pc = 0x57275E;
                continue;
            }
            0x57275E => {
                fl_a = self.m.r32(eax.wrapping_add(0x28)); fl_b = 0;
                if fl_a != fl_b { pc = 0x572742; continue; }
                pc = 0x572764;
                continue;
            }
            0x572764 => {
                eax = self.m.r32(eax.wrapping_add(0xA4));
                ecx = (self.m.r8(ebp.wrapping_add(0x10)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                self.m.w8(eax.wrapping_add(0x21C), (0) as u8);
                self.m.w8(eax.wrapping_add(0x11C), (0) as u8);
                eax = 0;
                fl_a = 0; fl_b = 0;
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
            0x572789 => {
                fl_a = self.m.r32(eax.wrapping_add(0x2C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x572B98; continue; }
                pc = 0x572793;
                continue;
            }
            0x572793 => {
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                let addo = 0xFFFFFFED;
                ecx = ecx.wrapping_add(0xFFFFFFED);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 0x7E;
                ebx = 1;
                if fl_a > fl_b { pc = 0x572867; continue; }
                pc = 0x5727A7;
                continue;
            }
            0x5727A7 => {
                edx = (self.m.r8(ecx.wrapping_add(0x572BE0)) as u32);
                pc = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x572BCC));
                continue;
            }
            0x5727B5 => {
                fl_a = self.m.r32(0x7A084C); fl_b = 0;
                if fl_a == fl_b { pc = 0x572867; continue; }
                pc = 0x5727C2;
                continue;
            }
            0x5727C2 => {
                esi = self.m.r32(0x61A630);
                { let v = 0x11; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5727CC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5727CC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x572660, 0x5727CC);
                fl_a = (((eax & 0xFFFF) & (eax & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if (fl_a as u16 as i16) >= 0 { pc = 0x572862; continue; }
                pc = 0x5727D5;
                continue;
            }
            0x5727D5 => {
                { let v = 0x12; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5727D9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5727D9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x572660, 0x5727D9);
                fl_a = (((eax & 0xFFFF) & (eax & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if (fl_a as u16 as i16) < 0 { pc = 0x572862; continue; }
                pc = 0x5727E2;
                continue;
            }
            0x5727E2 => {
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5727E6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5727E6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x572660, 0x5727E6);
                fl_a = (((eax & 0xFFFF) & (eax & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if (fl_a as u16 as i16) < 0 { pc = 0x572862; continue; }
                pc = 0x5727EB;
                continue;
            }
            0x5727EB => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5727F0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5725b0(&mut r) { self.gen_bt.push(0x5727F0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x572660, 0x5727F0);
                eax = 0;
                fl_a = 0; fl_b = 0;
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
            0x5727FB => {
                esi = self.m.r32(0x61A630);
                { let v = 0x12; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x572805);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x572805); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x572660, 0x572805);
                fl_a = (((eax & 0xFFFF) & (eax & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if (fl_a as u16 as i16) >= 0 { pc = 0x572862; continue; }
                pc = 0x57280A;
                continue;
            }
            0x57280A => {
                { let v = 0x11; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57280E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57280E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x572660, 0x57280E);
                fl_a = (((eax & 0xFFFF) & (eax & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if (fl_a as u16 as i16) < 0 { pc = 0x572862; continue; }
                pc = 0x572813;
                continue;
            }
            0x572813 => {
                eax = self.m.r32(0x7A0884);
                pc = 0x572818;
                continue;
            }
            0x572818 => {
                self.m.w32(eax.wrapping_add(0x3C), (ebx));
                eax = 0;
                fl_a = 0; fl_b = 0;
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
            0x572826 => {
                esi = self.m.r32(0x61A630);
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x572830);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x572830); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x572660, 0x572830);
                fl_a = (((eax & 0xFFFF) & (eax & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if (fl_a as u16 as i16) >= 0 { pc = 0x572899; continue; }
                pc = 0x572835;
                continue;
            }
            0x572835 => {
                fl_a = (((self.m.r8(0x88E485) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x57285A; continue; }
                pc = 0x57283E;
                continue;
            }
            0x57283E => {
                ecx = self.m.r32(0x7A0884);
                edi = self.m.r32(ecx.wrapping_add(0xAC));
                edx = esp.wrapping_add(0x10);
                let addo = 0x358D;
                edi = edi.wrapping_add(0x358D);
                fl_a = edi; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57285A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a1110(&mut r) { self.gen_bt.push(0x57285A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x572660, 0x57285A);
                pc = 0x57285A;
                continue;
            }
            0x57285A => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x57285C;
                continue;
            }
            0x57285C => {
                let tgt = self.m.r32(0x61A598);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x572862);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x572862); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x572660, 0x572862);
                pc = 0x572862;
                continue;
            }
            0x572862 => {
                eax = self.m.r32(0x7A0884);
                pc = 0x572867;
                continue;
            }
            0x572867 => {
                fl_a = self.m.r32(eax.wrapping_add(0x28)); fl_b = 0;
                if fl_a != fl_b { pc = 0x572818; continue; }
                pc = 0x57286D;
                continue;
            }
            0x57286D => {
                ecx = (self.m.r8(ebp.wrapping_add(0x10)) as u32);
                eax = self.m.r32(eax.wrapping_add(0xA4));
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                fl_a = (((self.m.r8(eax.wrapping_add(0x21C)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x572888; continue; }
                pc = 0x572881;
                continue;
            }
            0x572881 => {
                self.m.w8(eax.wrapping_add(0x21C), (0) as u8);
                pc = 0x572888;
                continue;
            }
            0x572888 => {
                self.m.w8(eax.wrapping_add(0x11C), ((ebx & 0xFF)) as u8);
                eax = 0;
                fl_a = 0; fl_b = 0;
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
            0x572899 => {
                { let v = 0x12; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57289D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57289D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x572660, 0x57289D);
                fl_a = (((eax & 0xFFFF) & (eax & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if (fl_a as u16 as i16) >= 0 { pc = 0x5728B5; continue; }
                pc = 0x5728A2;
                continue;
            }
            0x5728A2 => {
                eax = self.m.r32(0x7A0884);
                ecx = self.m.r32(eax.wrapping_add(0xA0));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5728B3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_536810(&mut r) { self.gen_bt.push(0x5728B3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x572660, 0x5728B3);
                pc = 0x572862;
                continue;
            }
            0x5728B5 => {
                eax = self.m.r32(0x662918);
                edx = self.m.r32(0x662914);
                ecx = self.m.r32(0x66291C);
                self.m.w32(esp.wrapping_add(0x14), (eax));
                self.m.w32(esp.wrapping_add(0x10), (edx));
                edx = (edx & !0xFFFF) | (((self.m.r16(0x662920) as u32)) & 0xFFFF);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x14);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x20), (ecx));
                self.m.w16(esp.wrapping_add(0x24), ((edx & 0xFFFF)) as u16);
                let tgt = self.m.r32(0x61A38C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5728EB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5728EB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x572660, 0x5728EB);
                esi = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x14);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6629F0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x8C1DB8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x572902);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x572902); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x572660, 0x572902);
                edi = self.m.r32(0x61A2C8);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                { let v = 0x4000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x24);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x8C1DB8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57291C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57291C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x572660, 0x57291C);
                fl_a = eax; fl_b = 0xFFFFFFFF;
                if fl_a == fl_b { pc = 0x572951; continue; }
                pc = 0x572921;
                continue;
            }
            0x572921 => {
                let addo = ebx;
                esi = esi.wrapping_add(ebx);
                fl_a = esi; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x14);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6629F0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x8C1DB8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x572938);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x572938); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x572660, 0x572938);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                { let v = 0x4000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x24);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x8C1DB8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57294C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57294C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x572660, 0x57294C);
                fl_a = eax; fl_b = 0xFFFFFFFF;
                if fl_a != fl_b { pc = 0x572921; continue; }
                pc = 0x572951;
                continue;
            }
            0x572951 => {
                edx = self.m.r32(0x7A0884);
                eax = self.m.r32(edx.wrapping_add(0x4C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x8C1DB8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x572965);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_56c6f0(&mut r) { self.gen_bt.push(0x572965); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x572660, 0x572965);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x572862; continue; }
                pc = 0x57296D;
                continue;
            }
            0x57296D => {
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x57285C;
                continue;
            }
            0x572974 => {
                { let v = 0x11; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A630);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57297C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57297C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x572660, 0x57297C);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((eax & 0xFFFF) & (eax & 0xFFFF)) & 0xFFFF); fl_b = 0;
                eax = self.m.r32(0x7A0884);
                edx = self.m.r32(eax.wrapping_add(0xA4));
                ecx = (ecx & !0xFF) | ((((fl_a as u16 as i16) < 0) as u32) & 0xFF);
                self.m.w32(edx.wrapping_add(0xC), (ecx));
                pc = 0x572867;
                continue;
            }
            0x572997 => {
                fl_a = self.m.r32(eax.wrapping_add(0x2C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x572B98; continue; }
                pc = 0x5729A1;
                continue;
            }
            0x5729A1 => {
                fl_a = self.m.r32(eax.wrapping_add(0x54)); fl_b = 0x80000000;
                if fl_a == fl_b { pc = 0x5729EA; continue; }
                pc = 0x5729AA;
                continue;
            }
            0x5729AA => {
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                edx = (ecx & 0xFFFF);
                fl_c = (ecx >> (16 - 1)) & 1;
                ecx = (ecx >> (0x10 & 31));
                fl_a = ecx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                ecx = esp.wrapping_add(0x10);
                self.m.w32(esp.wrapping_add(0x10), (edx));
                edx = self.m.r32(eax.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A60C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5729CA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5729CA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x572660, 0x5729CA);
                eax = self.m.r32(0x7A0884);
                fl_a = self.m.r32(eax.wrapping_add(0x6C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5729F8; continue; }
                pc = 0x5729D5;
                continue;
            }
            0x5729D5 => {
                ecx = self.m.r32(eax.wrapping_add(0x58));
                edx = self.m.r32(eax.wrapping_add(0x54));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax.wrapping_add(0x6C), (0));
                let tgt = self.m.r32(0x61A580);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5729EA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5729EA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x572660, 0x5729EA);
                pc = 0x5729EA;
                continue;
            }
            0x5729EA => {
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
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5729F8 => {
                edx = self.m.r32(eax.wrapping_add(0x80));
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = edx;
                if fl_a != fl_b { pc = 0x572A10; continue; }
                pc = 0x572A04;
                continue;
            }
            0x572A04 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0x84));
                if fl_a == fl_b { pc = 0x5729EA; continue; }
                pc = 0x572A10;
                continue;
            }
            0x572A10 => {
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                esi = ecx;
                edi = ecx;
                ebx = 1;
                fl_c = (esi >> (4 - 1)) & 1;
                esi = (esi >> (4 & 31));
                fl_a = esi; fl_b = 0;
                fl_c = (edi >> (1 - 1)) & 1;
                edi = (edi >> (1 & 31));
                fl_a = edi; fl_b = 0;
                ecx = ecx & ebx;
                fl_a = ecx; fl_b = 0;
                esi = esi & ebx;
                fl_a = esi; fl_b = 0;
                edi = edi & ebx;
                fl_a = edi; fl_b = 0;
                esi = edi.wrapping_add(esi.wrapping_mul(2));
                ecx = ecx.wrapping_add(esi.wrapping_mul(2));
                self.m.w32(eax.wrapping_add(0x88), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x10));
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                let addo = ecx;
                { let v = (self.m.r32(eax.wrapping_add(0x78)).wrapping_add(ecx)); self.m.w32(eax.wrapping_add(0x78), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x78)); fl_b = addo;
                edx = self.m.r32(esp.wrapping_add(0x14));
                fl_a = edx; fl_b = self.m.r32(eax.wrapping_add(0x84));
                edx = edx.wrapping_sub(self.m.r32(eax.wrapping_add(0x84)));
                let addo = edx;
                { let v = (self.m.r32(eax.wrapping_add(0x7C)).wrapping_add(edx)); self.m.w32(eax.wrapping_add(0x7C), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x7C)); fl_b = addo;
                ecx = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(eax.wrapping_add(0x80), (ecx));
                edx = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(eax.wrapping_add(0x84), (edx));
                eax = ebx;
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
            0x572A68 => {
                fl_a = esi; fl_b = 0x311;
                if fl_a > fl_b { pc = 0x572B98; continue; }
                pc = 0x572A74;
                continue;
            }
            0x572A74 => {
                if fl_a == fl_b { pc = 0x572B5E; continue; }
                pc = 0x572A7A;
                continue;
            }
            0x572A7A => {
                ecx = esi.wrapping_sub(0x201);
                fl_a = ecx; fl_b = 7;
                if fl_a > fl_b { pc = 0x572B98; continue; }
                pc = 0x572A89;
                continue;
            }
            0x572A89 => {
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x572C60));
                continue;
            }
            0x572A90 => {
                fl_a = self.m.r32(eax.wrapping_add(0x2C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x572AA6; continue; }
                pc = 0x572A96;
                continue;
            }
            0x572A96 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x572A9B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_572620(&mut r) { self.gen_bt.push(0x572A9B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x572660, 0x572A9B);
                eax = 0;
                fl_a = 0; fl_b = 0;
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
            0x572AA6 => {
                fl_a = self.m.r32(eax.wrapping_add(0x28)); fl_b = 0;
                if fl_a != fl_b { pc = 0x572742; continue; }
                pc = 0x572AB0;
                continue;
            }
            0x572AB0 => {
                { let v = (self.m.r32(eax.wrapping_add(0x88)) | 1); self.m.w32(eax.wrapping_add(0x88), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x88)); fl_b = 0;
                eax = 0;
                fl_a = 0; fl_b = 0;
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
            0x572AC2 => {
                fl_a = self.m.r32(eax.wrapping_add(0x28)); fl_b = 0;
                if fl_a != fl_b { pc = 0x572742; continue; }
                pc = 0x572ACC;
                continue;
            }
            0x572ACC => {
                { let v = (self.m.r32(eax.wrapping_add(0x88)) & 0xFFFFFFFE); self.m.w32(eax.wrapping_add(0x88), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x88)); fl_b = 0;
                eax = 0;
                fl_a = 0; fl_b = 0;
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
            0x572ADE => {
                fl_a = self.m.r32(eax.wrapping_add(0x2C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x572A96; continue; }
                pc = 0x572AE4;
                continue;
            }
            0x572AE4 => {
                fl_a = self.m.r32(eax.wrapping_add(0x28)); fl_b = 0;
                if fl_a != fl_b { pc = 0x572742; continue; }
                pc = 0x572AEE;
                continue;
            }
            0x572AEE => {
                { let v = (self.m.r32(eax.wrapping_add(0x88)) | 2); self.m.w32(eax.wrapping_add(0x88), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x88)); fl_b = 0;
                eax = 0;
                fl_a = 0; fl_b = 0;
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
            0x572B00 => {
                fl_a = self.m.r32(eax.wrapping_add(0x28)); fl_b = 0;
                if fl_a != fl_b { pc = 0x572742; continue; }
                pc = 0x572B0A;
                continue;
            }
            0x572B0A => {
                { let v = (self.m.r32(eax.wrapping_add(0x88)) & 0xFFFFFFFD); self.m.w32(eax.wrapping_add(0x88), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x88)); fl_b = 0;
                eax = 0;
                fl_a = 0; fl_b = 0;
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
            0x572B1C => {
                fl_a = self.m.r32(eax.wrapping_add(0x2C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x572A96; continue; }
                pc = 0x572B26;
                continue;
            }
            0x572B26 => {
                fl_a = self.m.r32(eax.wrapping_add(0x28)); fl_b = 0;
                if fl_a != fl_b { pc = 0x572742; continue; }
                pc = 0x572B30;
                continue;
            }
            0x572B30 => {
                { let v = (self.m.r32(eax.wrapping_add(0x88)) | 4); self.m.w32(eax.wrapping_add(0x88), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x88)); fl_b = 0;
                eax = 0;
                fl_a = 0; fl_b = 0;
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
            0x572B42 => {
                fl_a = self.m.r32(eax.wrapping_add(0x28)); fl_b = 0;
                if fl_a != fl_b { pc = 0x572742; continue; }
                pc = 0x572B4C;
                continue;
            }
            0x572B4C => {
                { let v = (self.m.r32(eax.wrapping_add(0x88)) & 0xFFFFFFFB); self.m.w32(eax.wrapping_add(0x88), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x88)); fl_b = 0;
                eax = 0;
                fl_a = 0; fl_b = 0;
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
            0x572B5E => {
                fl_a = self.m.r32(eax.wrapping_add(0x5C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x572B98; continue; }
                pc = 0x572B64;
                continue;
            }
            0x572B64 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x572B6F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_598b50(&mut r) { self.gen_bt.push(0x572B6F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x572660, 0x572B6F);
                eax = self.m.r32(0x7A0884);
                fl_a = ebx; fl_b = self.m.r32(eax.wrapping_add(8));
                if fl_a == fl_b { pc = 0x572B98; continue; }
                pc = 0x572B79;
                continue;
            }
            0x572B79 => {
                fl_a = (((self.m.r8(0x88E485) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x572B98; continue; }
                pc = 0x572B82;
                continue;
            }
            0x572B82 => {
                edi = self.m.r32(eax.wrapping_add(0xAC));
                ecx = esp.wrapping_add(0x10);
                let addo = 0x358D;
                edi = edi.wrapping_add(0x358D);
                fl_a = edi; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x572B98);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a1110(&mut r) { self.gen_bt.push(0x572B98); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x572660, 0x572B98);
                pc = 0x572B98;
                continue;
            }
            0x572B98 => {
                edx = self.m.r32(ebp.wrapping_add(0x14));
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A438);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x572BA8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x572BA8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x572660, 0x572BA8);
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

    /// WA 0x572e30 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_572e30(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x572E30, 0);
        let mut pc = 0x572E30u32;
        loop {
            match pc {
            0x572E30 => {
                fl_a = esp; fl_b = 0x1C;
                esp = esp.wrapping_sub(0x1C);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(0x61A5D8);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x14);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(0x6B39BC, (1));
                let tgt = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x572E53);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x572E53); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x572E30, 0x572E53);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x572F37; continue; }
                pc = 0x572E5B;
                continue;
            }
            0x572E5B => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(0x61A580);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(0x61A564);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(0x61A55C);
                pc = 0x572E70;
                continue;
            }
            0x572E70 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x572E75);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ed590(&mut r) { self.gen_bt.push(0x572E75); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x572E30, 0x572E75);
                eax = self.m.r32(esp.wrapping_add(0x14));
                fl_a = eax; fl_b = 0x12;
                if fl_a != fl_b { pc = 0x572E90; continue; }
                pc = 0x572E7E;
                continue;
            }
            0x572E7E => {
                eax = self.m.r32(0x7A0884);
                ecx = 1;
                self.m.w32(eax.wrapping_add(0x3C), (ecx));
                self.m.w32(eax.wrapping_add(0x40), (ecx));
                pc = 0x572EC2;
                continue;
            }
            0x572E90 => {
                fl_a = self.m.r32(0x7A0860); fl_b = 0;
                if fl_a != fl_b { pc = 0x572EC2; continue; }
                pc = 0x572E99;
                continue;
            }
            0x572E99 => {
                ecx = eax.wrapping_sub(0x100);
                fl_a = ecx; fl_b = 9;
                if fl_a <= fl_b { pc = 0x572EB6; continue; }
                pc = 0x572EA4;
                continue;
            }
            0x572EA4 => {
                edx = eax.wrapping_sub(0x200);
                fl_a = edx; fl_b = 0xE;
                if fl_a <= fl_b { pc = 0x572EB6; continue; }
                pc = 0x572EAF;
                continue;
            }
            0x572EAF => {
                fl_a = eax; fl_b = 0x311;
                if fl_a != fl_b { pc = 0x572EC2; continue; }
                pc = 0x572EB6;
                continue;
            }
            0x572EB6 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                fl_a = eax; fl_b = self.m.r32(0x6B390C);
                if fl_a != fl_b { pc = 0x572F1D; continue; }
                pc = 0x572EC2;
                continue;
            }
            0x572EC2 => {
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x572EC9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x572EC9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x572E30, 0x572EC9);
                edx = esp.wrapping_add(0x10);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x572ED0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x572ED0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x572E30, 0x572ED0);
                eax = self.m.r32(0x7A0884);
                ecx = self.m.r32(eax.wrapping_add(0x38));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x572F1D; continue; }
                pc = 0x572EDC;
                continue;
            }
            0x572EDC => {
                fl_a = self.m.r32(ecx.wrapping_add(0xF914)); fl_b = 0;
                if fl_a != fl_b { pc = 0x572F1D; continue; }
                pc = 0x572EE5;
                continue;
            }
            0x572EE5 => {
                fl_a = (((self.m.r8(0x88E485) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x572F1D; continue; }
                pc = 0x572EEE;
                continue;
            }
            0x572EEE => {
                fl_a = self.m.r32(eax.wrapping_add(0x2C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x572F1D; continue; }
                pc = 0x572EF4;
                continue;
            }
            0x572EF4 => {
                edx = self.m.r32(eax.wrapping_add(0x54));
                fl_a = self.m.r32(eax.wrapping_add(0x80)); fl_b = edx;
                if fl_a != fl_b { pc = 0x572F0A; continue; }
                pc = 0x572EFF;
                continue;
            }
            0x572EFF => {
                ecx = self.m.r32(eax.wrapping_add(0x84));
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0x58));
                if fl_a == fl_b { pc = 0x572F1D; continue; }
                pc = 0x572F0A;
                continue;
            }
            0x572F0A => {
                ecx = self.m.r32(eax.wrapping_add(0x58));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax.wrapping_add(0x80), (edx));
                self.m.w32(eax.wrapping_add(0x84), (ecx));
                let tgt = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x572F1D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x572F1D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x572E30, 0x572F1D);
                pc = 0x572F1D;
                continue;
            }
            0x572F1D => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x20);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x572F2C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x572F2C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x572E30, 0x572F2C);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x572E70; continue; }
                pc = 0x572F34;
                continue;
            }
            0x572F34 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x572F37;
                continue;
            }
            0x572F37 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x572F3C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ed590(&mut r) { self.gen_bt.push(0x572F3C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x572E30, 0x572F3C);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x573180 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_573180(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x573180, 0);
        let mut pc = 0x573180u32;
        loop {
            match pc {
            0x573180 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0x58;
                esp = esp.wrapping_sub(0x58);
                fl_a = self.m.r32(0x7A084C); fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(0x7A0884);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x5732C0; continue; }
                pc = 0x57319E;
                continue;
            }
            0x57319E => {
                ecx = self.m.r32(0x6B390C);
                eax = esp.wrapping_add(0x28);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A608);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5731B0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5731B0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x573180, 0x5731B0);
                eax = self.m.r32(0x6B390C);
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x2C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A588);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5731C5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5731C5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x573180, 0x5731C5);
                ecx = self.m.r32(0x7C03C4);
                edi = self.m.r32(0x61A2E4);
                { let v = 0x66AF10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5731D9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5731D9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x573180, 0x5731D9);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5731EA; continue; }
                pc = 0x5731DD;
                continue;
            }
            0x5731DD => {
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x2C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5731E6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5731E6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x573180, 0x5731E6);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x57324A; continue; }
                pc = 0x5731EA;
                continue;
            }
            0x5731EA => {
                fl_a = self.m.r32(0x7A0850); fl_b = 0;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x573215; continue; }
                pc = 0x5731F5;
                continue;
            }
            0x5731F5 => {
                eax = esp.wrapping_add(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x30; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A64C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x573204);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x573204); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x573180, 0x573204);
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x2C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x10);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x573284;
                continue;
            }
            0x573215 => {
                edi = self.m.r32(0x61A5F8);
                self.m.w32(esp.wrapping_add(0x1C), (0));
                self.m.w32(esp.wrapping_add(0x20), (0));
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57322D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57322D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x573180, 0x57322D);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x24), (eax));
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x573235);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x573235); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x573180, 0x573235);
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x2C);
                self.m.w32(esp.wrapping_add(0x28), (eax));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x10);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x573284;
                continue;
            }
            0x57324A => {
                edx = self.m.r32(0x7C03C4);
                ecx = esp.wrapping_add(0x38);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x61B794; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x48), (0x28));
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x573266);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x573266); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x573180, 0x573266);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x573268);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x573268); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x573180, 0x573268);
                fl_a = self.m.r32(0x7A0850); fl_b = 0;
                eax = esp.wrapping_add(0x3C);
                if fl_a != fl_b { pc = 0x573279; continue; }
                pc = 0x573275;
                continue;
            }
            0x573275 => {
                eax = esp.wrapping_add(0x4C);
                pc = 0x573279;
                continue;
            }
            0x573279 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x2C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x573284;
                continue;
            }
            0x573284 => {
                let tgt = self.m.r32(0x61A62C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57328A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57328A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x573180, 0x57328A);
                edx = self.m.r32(esp.wrapping_add(0x10));
                eax = self.m.r32(esp.wrapping_add(8));
                ecx = self.m.r32(esp.wrapping_add(0xC));
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(esp.wrapping_add(0x14));
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x54), (eax));
                eax = edx.wrapping_add(ecx.wrapping_mul(1));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x58), (eax));
                eax = esp.wrapping_add(8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A668);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5732BA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5732BA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x573180, 0x5732BA);
                esi = self.m.r32(0x7A0884);
                pc = 0x5732C0;
                continue;
            }
            0x5732C0 => {
                ecx = self.m.r32(esi.wrapping_add(0x58));
                edx = self.m.r32(esi.wrapping_add(0x54));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A580);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5732CE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5732CE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x573180, 0x5732CE);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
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

    /// WA 0x5732e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5732e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5732E0, 0);
        let mut pc = 0x5732E0u32;
        loop {
            match pc {
            0x5732E0 => {
                self.m.w32(ecx.wrapping_add(8), (0x643F64));
                ecx = self.m.r32(ecx.wrapping_add(0xC));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5732F6; continue; }
                pc = 0x5732EE;
                continue;
            }
            0x5732EE => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5732F6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5732F6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5732E0, 0x5732F6);
                pc = 0x5732F6;
                continue;
            }
            0x5732F6 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5733b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5733b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5733B0, 0);
        let mut pc = 0x5733B0u32;
        loop {
            match pc {
            0x5733B0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = 0x60A62E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x43C;
                esp = esp.wrapping_sub(0x43C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x454));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi.wrapping_add(4);
                { let v = 0x50; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5733E3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d147c(&mut r) { self.gen_bt.push(0x5733E3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5733B0, 0x5733E3);
                ecx = self.m.r32(esp.wrapping_add(0x464));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(0x54), (esi));
                self.m.w32(edi.wrapping_add(0x5C), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5733F9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5666d0(&mut r) { self.gen_bt.push(0x5733F9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5733B0, 0x5733F9);
                esi = eax;
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi; fl_b = ebp;
                if fl_a != fl_b { pc = 0x573408; continue; }
                pc = 0x573401;
                continue;
            }
            0x573401 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5737C1;
                continue;
            }
            0x573408 => {
                fl_a = (((self.m.r8(0x88E485) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                edx = self.m.r32(edi.wrapping_add(0x5C));
                self.m.w32(esp.wrapping_add(0x14), (edx));
                if fl_a != fl_b { pc = 0x5737B2; continue; }
                pc = 0x57341C;
                continue;
            }
            0x57341C => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(8));
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x573425);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x573425); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5733B0, 0x573425);
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x44);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x573435);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x573435); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5733B0, 0x573435);
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x3C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x573445);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x573445); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5733B0, 0x573445);
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x30);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x573455);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x573455); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5733B0, 0x573455);
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x14);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                self.m.w32(esp.wrapping_add(0x18), (ebp));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x573469);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x573469); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5733B0, 0x573469);
                eax = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(0x14));
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x14C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                self.m.w8(esp.wrapping_add(0x50), (0) as u8);
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x573487);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x573487); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5733B0, 0x573487);
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5734D8; continue; }
                pc = 0x57348D;
                continue;
            }
            0x57348D => {
                ebx = esp.wrapping_add(0x149);
                pc = 0x573494;
                continue;
            }
            0x573494 => {
                eax = (eax & !0xFF) | (((self.m.r8(ebx.wrapping_sub(1)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                ecx = (ecx & !0xFF) | (((self.m.r8(ebx) as u32)) & 0xFF);
                edx = (edx & !0xFF) | (((self.m.r8(ebx.wrapping_add(1)) as u32)) & 0xFF);
                self.m.w8(esp.wrapping_add(0xC), ((eax & 0xFF)) as u8);
                self.m.w8(esp.wrapping_add(0xD), ((ecx & 0xFF)) as u8);
                self.m.w8(esp.wrapping_add(0xE), ((edx & 0xFF)) as u8);
                if fl_a != 0 { pc = 0x5734BA; continue; }
                pc = 0x5734AC;
                continue;
            }
            0x5734AC => {
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5734BA; continue; }
                pc = 0x5734B0;
                continue;
            }
            0x5734B0 => {
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5734BA; continue; }
                pc = 0x5734B4;
                continue;
            }
            0x5734B4 => {
                self.m.w8(esp.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(0x49), ((edx & 0xFF)) as u8);
                pc = 0x5734CC;
                continue;
            }
            0x5734BA => {
                eax = self.m.r32(esp.wrapping_add(0xC));
                ecx = self.m.r32(esp.wrapping_add(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5734C8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5412b0(&mut r) { self.gen_bt.push(0x5734C8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5733B0, 0x5734C8);
                self.m.w8(esp.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(0x49), ((eax & 0xFF)) as u8);
                pc = 0x5734CC;
                continue;
            }
            0x5734CC => {
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                let addo = 3;
                ebx = ebx.wrapping_add(3);
                fl_a = ebx; fl_b = addo;
                fl_a = ebp; fl_b = self.m.r32(esp.wrapping_add(0x10));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x573494; continue; }
                pc = 0x5734D8;
                continue;
            }
            0x5734D8 => {
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(0x14));
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi.wrapping_add(0x60);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5734E7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5734E7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5733B0, 0x5734E7);
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi.wrapping_add(0x64);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5734F6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5734F6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5733B0, 0x5734F6);
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi.wrapping_add(0x68);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x573505);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x573505); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5733B0, 0x573505);
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi.wrapping_add(0x6A);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x573514);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x573514); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5733B0, 0x573514);
                ebx = edi.wrapping_add(0x66);
                self.m.w16(ebx, (0) as u16);
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x573528);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x573528); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5733B0, 0x573528);
                ebp = (((self.m.r16(ebx) as u32) as u16 as i16 as i32) as u32);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                eax = ebp;
                edx = 0x14;
                { let p = (eax as u64) * (edx as u64); eax = p as u32; edx = (p >> 32) as u32; fl_a = (edx != 0) as u32; fl_b = 0; }
                ecx = (ecx & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                ecx = ecx | eax;
                fl_a = ecx; fl_b = 0;
                eax = 0;
                fl_a = 0; fl_b = 0;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                eax = (eax & !0xFF) | (((fl_a < fl_b) as u32) & 0xFF);
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57354F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x57354F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5733B0, 0x57354F);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x28), (eax));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x450), (ebx));
                if fl_a == fl_b { pc = 0x57357B; continue; }
                pc = 0x573563;
                continue;
            }
            0x573563 => {
                { let v = 0x5732E0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x573C30; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = eax.wrapping_add(4);
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (ebp));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57357B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1fb6(&mut r) { self.gen_bt.push(0x57357B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5733B0, 0x57357B);
                pc = 0x57357B;
                continue;
            }
            0x57357B => {
                self.m.w32(esp.wrapping_add(0x450), (0xFFFFFFFF));
                self.m.w32(edi.wrapping_add(0x6C), (ebx));
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(8));
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x573592);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x573592); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5733B0, 0x573592);
                fl_a = (((eax & 0xFF) & 3) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5735B3; continue; }
                pc = 0x573596;
                continue;
            }
            0x573596 => {
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(0x14));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x2B);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5735A6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5735A6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5733B0, 0x5735A6);
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(8));
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5735AF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5735AF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5733B0, 0x5735AF);
                fl_a = (((eax & 0xFF) & 3) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x573596; continue; }
                pc = 0x5735B3;
                continue;
            }
            0x5735B3 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r16(edi.wrapping_add(0x66)) as u32)) & 0xFFFF); fl_b = (((ebx & 0xFFFF)) & 0xFFFF);
                if (fl_a as u16 as i16) <= (fl_b as u16 as i16) { pc = 0x573628; continue; }
                pc = 0x5735BB;
                continue;
            }
            0x5735BB => {
                ebp = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5735C0;
                continue;
            }
            0x5735C0 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x14);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5735D0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5735D0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5733B0, 0x5735D0);
                ecx = self.m.r32(edi.wrapping_add(0x6C));
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x14));
                let addo = ebp;
                ecx = ecx.wrapping_add(ebp);
                fl_a = ecx; fl_b = addo;
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5735E1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5735E1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5733B0, 0x5735E1);
                ecx = self.m.r32(edi.wrapping_add(0x6C));
                eax = self.m.r32(esi);
                eax = self.m.r32(eax.wrapping_add(0x14));
                edx = ecx.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(2);
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5735F4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5735F4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5733B0, 0x5735F4);
                eax = self.m.r32(edi.wrapping_add(0x6C));
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(0x14));
                ecx = eax.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(4);
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x573607);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x573607); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5733B0, 0x573607);
                ecx = self.m.r32(edi.wrapping_add(0x6C));
                eax = self.m.r32(esi);
                eax = self.m.r32(eax.wrapping_add(0x14));
                edx = ecx.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(6);
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57361A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57361A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5733B0, 0x57361A);
                ecx = (((self.m.r16(edi.wrapping_add(0x66)) as u32) as u16 as i16 as i32) as u32);
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                let addo = 0x14;
                ebp = ebp.wrapping_add(0x14);
                fl_a = ebp; fl_b = addo;
                fl_a = ebx; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5735C0; continue; }
                pc = 0x573628;
                continue;
            }
            0x573628 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r16(edi.wrapping_add(0x66)) as u32)) & 0xFFFF); fl_b = (((ebx & 0xFFFF)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0x14), (ebx));
                if (fl_a as u16 as i16) <= (fl_b as u16 as i16) { pc = 0x5737B2; continue; }
                pc = 0x573638;
                continue;
            }
            0x573638 => {
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                pc = 0x573640;
                continue;
            }
            0x573640 => {
                edx = self.m.r32(edi.wrapping_add(0x6C));
                ecx = (((self.m.r16(ebx.wrapping_add(edx.wrapping_mul(1))) as u32) as u16 as i16 as i32) as u32);
                ebp = (((self.m.r16(ebx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(6)) as u32) as u16 as i16 as i32) as u32);
                eax = (((self.m.r16(ebx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(4)) as u32) as u16 as i16 as i32) as u32);
                let addo = edx;
                ebx = ebx.wrapping_add(edx);
                fl_a = ebx; fl_b = addo;
                edx = (((self.m.r16(ebx.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_a = ebp; fl_b = edx;
                ebp = ebp.wrapping_sub(edx);
                ecx = ebp;
                ecx = ecx.wrapping_mul(eax);
                fl_a = ecx & ecx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (eax));
                if fl_a == 0 { pc = 0x573790; continue; }
                pc = 0x57366C;
                continue;
            }
            0x57366C => {
                fl_a = self.m.r32(ebx.wrapping_add(0xC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x573686; continue; }
                pc = 0x573672;
                continue;
            }
            0x573672 => {
                ecx = self.m.r32(0x79D6D4);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x58));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57367F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57367F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5733B0, 0x57367F);
                self.m.w32(ebx.wrapping_add(0xC), (eax));
                eax = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x573686;
                continue;
            }
            0x573686 => {
                ebx = self.m.r32(ebx.wrapping_add(0xC));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebx);
                eax = self.m.r32(eax.wrapping_add(0x14));
                edx = esp.wrapping_add(0x50);
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57369A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57369A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5733B0, 0x57369A);
                ecx = self.m.r32(edi.wrapping_add(0x6C));
                edx = self.m.r32(esp.wrapping_add(0xC));
                fl_a = self.m.r32(edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0xC)); fl_b = 0;
                ebx = edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(8);
                if fl_a != fl_b { pc = 0x5736BC; continue; }
                pc = 0x5736AC;
                continue;
            }
            0x5736AC => {
                ecx = self.m.r32(0x79D6D4);
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x58));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5736B9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5736B9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5733B0, 0x5736B9);
                self.m.w32(ebx.wrapping_add(4), (eax));
                pc = 0x5736BC;
                continue;
            }
            0x5736BC => {
                ebx = self.m.r32(ebx.wrapping_add(4));
                eax = self.m.r32(ebx);
                eax = self.m.r32(eax.wrapping_add(0x1C));
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x38);
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5736D0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5736D0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5733B0, 0x5736D0);
                ecx = self.m.r32(edi.wrapping_add(0x6C));
                edx = self.m.r32(esp.wrapping_add(0xC));
                ebx = edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(8);
                self.m.w32(esp.wrapping_add(0x20), (0));
                fl_a = self.m.r32(ebx.wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5736F9; continue; }
                pc = 0x5736E9;
                continue;
            }
            0x5736E9 => {
                ecx = self.m.r32(0x79D6D4);
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x58));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5736F6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5736F6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5733B0, 0x5736F6);
                self.m.w32(ebx.wrapping_add(4), (eax));
                pc = 0x5736F9;
                continue;
            }
            0x5736F9 => {
                ecx = self.m.r32(ebx.wrapping_add(4));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0xC));
                edx = esp.wrapping_add(0x20);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x20);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x3C);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x573711);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x573711); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5733B0, 0x573711);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebp & ebp; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x573738; continue; }
                pc = 0x573717;
                continue;
            }
            0x573717 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(0x14));
                ecx = ebx;
                ecx = ecx.wrapping_mul(self.m.r32(esp.wrapping_add(0x20)));
                let addo = self.m.r32(esp.wrapping_add(0x1C));
                ecx = ecx.wrapping_add(self.m.r32(esp.wrapping_add(0x1C)));
                fl_a = ecx; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x573731);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x573731); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5733B0, 0x573731);
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = ebp;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x573717; continue; }
                pc = 0x573738;
                continue;
            }
            0x573738 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                ecx = self.m.r32(esp.wrapping_add(0x20));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x50);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57375B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b2beb(&mut r) { self.gen_bt.push(0x57375B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5733B0, 0x57375B);
                eax = self.m.r32(edi.wrapping_add(0x6C));
                ecx = self.m.r32(esp.wrapping_add(0xC));
                fl_a = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0xC)); fl_b = 0;
                ebp = self.m.r32(esp.wrapping_add(0x1C));
                ebx = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(8);
                if fl_a != fl_b { pc = 0x573781; continue; }
                pc = 0x573771;
                continue;
            }
            0x573771 => {
                ecx = self.m.r32(0x79D6D4);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x58));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57377E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x57377E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5733B0, 0x57377E);
                self.m.w32(ebx.wrapping_add(4), (eax));
                pc = 0x573781;
                continue;
            }
            0x573781 => {
                ecx = self.m.r32(ebx.wrapping_add(4));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x10));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x40);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x573790);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x573790); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5733B0, 0x573790);
                pc = 0x573790;
                continue;
            }
            0x573790 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                ebx = self.m.r32(esp.wrapping_add(0xC));
                ecx = (((self.m.r16(edi.wrapping_add(0x66)) as u32) as u16 as i16 as i32) as u32);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 0x14;
                ebx = ebx.wrapping_add(0x14);
                fl_a = ebx; fl_b = addo;
                fl_a = eax; fl_b = ecx;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x573640; continue; }
                pc = 0x5737B2;
                continue;
            }
            0x5737B2 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5737BC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5737BC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5733B0, 0x5737BC);
                eax = 1;
                pc = 0x5737C1;
                continue;
            }
            0x5737C1 => {
                ecx = self.m.r32(esp.wrapping_add(0x448));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x448;
                esp = esp.wrapping_add(0x448);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x573c30 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_573c30(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x573C30, 0);
        let mut pc = 0x573C30u32;
        loop {
            match pc {
            0x573C30 => {
                eax = ecx;
                self.m.w32(eax.wrapping_add(8), (0x643F64));
                self.m.w32(eax.wrapping_add(0xC), (0));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x573c50 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_573c50(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x573C50, 0);
        let mut pc = 0x573C50u32;
        loop {
            match pc {
            0x573C50 => {
                ecx = (self.m.r16(eax.wrapping_add(0x64)) as u32);
                fl_a = (((ecx & 0xFF) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x573C61; continue; }
                pc = 0x573C59;
                continue;
            }
            0x573C59 => {
                edx = edx & 0xFFFF;
                fl_a = edx; fl_b = 0;
                pc = 0x573C76;
                continue;
            }
            0x573C61 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x573C69; continue; }
                pc = 0x573C65;
                continue;
            }
            0x573C65 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x573C76;
                continue;
            }
            0x573C69 => {
                fl_a = edx; fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x573C76; continue; }
                pc = 0x573C71;
                continue;
            }
            0x573C71 => {
                edx = 0xFFFF;
                pc = 0x573C76;
                continue;
            }
            0x573C76 => {
                fl_a = (((ecx & 0xFF) & 2) & 0xFF); fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x573C9D; continue; }
                pc = 0x573C7C;
                continue;
            }
            0x573C7C => {
                esi = (((self.m.r16(eax.wrapping_add(0x66)) as u32) as u16 as i16 as i32) as u32);
                ecx = esi.wrapping_add(esi.wrapping_mul(1)).wrapping_sub(1);
                ecx = ecx.wrapping_mul(edx);
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = esi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x573CA7; continue; }
                pc = 0x573C8E;
                continue;
            }
            0x573C8E => {
                edx = (((self.m.r16(eax.wrapping_add(0x66)) as u32) as u16 as i16 as i32) as u32);
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = ecx;
                edx = edx.wrapping_sub(ecx);
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                ecx = edx;
                pc = 0x573CA7;
                continue;
            }
            0x573C9D => {
                ecx = (((self.m.r16(eax.wrapping_add(0x66)) as u32) as u16 as i16 as i32) as u32);
                ecx = ecx.wrapping_mul(edx);
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                pc = 0x573CA7;
                continue;
            }
            0x573CA7 => {
                edx = self.m.r32(eax.wrapping_add(0x6C));
                esi = self.m.r32(esp.wrapping_add(0x10));
                ecx = ecx.wrapping_add(ecx.wrapping_mul(4));
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                edx = (((self.m.r16(ecx.wrapping_add(edx.wrapping_mul(1))) as u32) as u16 as i16 as i32) as u32);
                self.m.w32(esi, (edx));
                edx = self.m.r32(eax.wrapping_add(0x6C));
                edx = (((self.m.r16(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                esi = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(esi, (edx));
                edx = self.m.r32(eax.wrapping_add(0x6C));
                edx = (((self.m.r16(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(4)) as u32) as u16 as i16 as i32) as u32);
                esi = self.m.r32(esp.wrapping_add(0x18));
                self.m.w32(esi, (edx));
                edx = self.m.r32(eax.wrapping_add(0x6C));
                edx = (((self.m.r16(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(6)) as u32) as u16 as i16 as i32) as u32);
                esi = self.m.r32(esp.wrapping_add(0x1C));
                self.m.w32(esi, (edx));
                edx = (((self.m.r16(eax.wrapping_add(0x68)) as u32) as u16 as i16 as i32) as u32);
                esi = self.m.r32(esp.wrapping_add(8));
                self.m.w32(esi, (edx));
                edx = (((self.m.r16(eax.wrapping_add(0x6A)) as u32) as u16 as i16 as i32) as u32);
                esi = self.m.r32(esp.wrapping_add(0xC));
                self.m.w32(esi, (edx));
                eax = self.m.r32(eax.wrapping_add(0x6C));
                eax = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(8);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x1C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x573d20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_573d20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x573D20, 0);
        let mut pc = 0x573D20u32;
        loop {
            match pc {
            0x573D20 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

}
