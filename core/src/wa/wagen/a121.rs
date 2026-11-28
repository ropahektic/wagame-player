//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x487430 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_487430(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x487430, 0);
        let mut pc = 0x487430u32;
        loop {
            match pc {
            0x487430 => {
                eax = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60AE78; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi.wrapping_mul(4).wrapping_add(0x649BA0));
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = ((0x2B) & 0xFF);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x487477; continue; }
                pc = 0x487458;
                continue;
            }
            0x487458 => {
                ecx = self.m.r32(0x654DC4);
                edx = (edx & !0xFFFF) | (((self.m.r16(0x654DC8) as u32)) & 0xFFFF);
                self.m.w32(0x8C1CA0, (ecx));
                self.m.w16(0x8C1CA4, ((edx & 0xFFFF)) as u16);
                pc = 0x4874F6;
                continue;
            }
            0x487477 => {
                eax = esp.wrapping_add(0xC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x487481);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_45c740(&mut r) { self.gen_bt.push(0x487481); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x487430, 0x487481);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0xC);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x6441F8;
                self.m.w32(esp.wrapping_add(0x20), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x487499);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_413b90(&mut r) { self.gen_bt.push(0x487499); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x487430, 0x487499);
                ecx = self.m.r32(eax);
                edx = 0x8C1CA0;
                pc = 0x4874A0;
                continue;
            }
            0x4874A0 => {
                eax = (eax & !0xFF) | (((self.m.r8(ecx) as u32)) & 0xFF);
                self.m.w8(edx, ((eax & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x4874A0; continue; }
                pc = 0x4874AE;
                continue;
            }
            0x4874AE => {
                eax = self.m.r32(esp.wrapping_add(8));
                let addo = 0xFFFFFFF0;
                eax = eax.wrapping_add(0xFFFFFFF0);
                fl_a = eax; fl_b = addo;
                edx = eax.wrapping_add(0xC);
                ecx = ecx | 0xFFFFFFFF;
                fl_a = ecx; fl_b = 0;
                { let t = self.m.r32(edx); let n = t.wrapping_add(ecx);
                self.m.w32(edx, (n));
                ecx = t;
                fl_a = n; fl_b = 0; }
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x4874CE; continue; }
                pc = 0x4874C4;
                continue;
            }
            0x4874C4 => {
                ecx = self.m.r32(eax);
                edx = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(4));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4874CE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4874CE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x487430, 0x4874CE);
                pc = 0x4874CE;
                continue;
            }
            0x4874CE => {
                self.m.w32(esp.wrapping_add(0x18), (0xFFFFFFFF));
                eax = self.m.r32(esp.wrapping_add(0xC));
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
                if (fl_a as i32) > 0 { pc = 0x4874F6; continue; }
                pc = 0x4874EC;
                continue;
            }
            0x4874EC => {
                ecx = self.m.r32(eax);
                edx = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(4));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4874F6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x4874F6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x487430, 0x4874F6);
                pc = 0x4874F6;
                continue;
            }
            0x4874F6 => {
                eax = 0x8C1CA0;
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                pc = 0x487500;
                continue;
            }
            0x487500 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax.wrapping_add(1)) as u32)) & 0xFF);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x487500; continue; }
                pc = 0x48750A;
                continue;
            }
            0x48750A => {
                ecx = self.m.r32(0x654D40);
                edx = self.m.r32(0x654D44);
                self.m.w32(eax, (ecx));
                self.m.w32(eax.wrapping_add(4), (edx));
                eax = self.m.r32(esi.wrapping_mul(4).wrapping_add(0x649BA0));
                ecx = eax;
                pc = 0x487524;
                continue;
            }
            0x487524 => {
                edx = (edx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x487524; continue; }
                pc = 0x48752D;
                continue;
            }
            0x48752D => {
                edi = 0x8C1CA0;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                esi = ecx;
                let addo = 0xFFFFFFFF;
                edi = edi.wrapping_add(0xFFFFFFFF);
                fl_a = edi; fl_b = addo;
                pc = 0x487540;
                continue;
            }
            0x487540 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(edi.wrapping_add(1)) as u32)) & 0xFF);
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x487540; continue; }
                pc = 0x48754A;
                continue;
            }
            0x48754A => {
                ecx = eax;
                fl_c = (ecx >> (2 - 1)) & 1;
                ecx = (ecx >> (2 & 31));
                fl_a = ecx; fl_b = 0;
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                ecx = eax;
                ecx = ecx & 3;
                fl_a = ecx; fl_b = 0;
                { let n = ecx; if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r8(esi); self.m.w8(edi, v); esi = esi.wrapping_add(1); edi = edi.wrapping_add(1); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0x8C1CA0;
                esi = self.m.r32(esp);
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

    /// WA 0x487570 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_487570(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x487570, 0);
        let mut pc = 0x487570u32;
        loop {
            match pc {
            0x487570 => {
                eax = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60AE78; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi.wrapping_mul(4).wrapping_add(0x649BA0));
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = ((0x2B) & 0xFF);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x4875B7; continue; }
                pc = 0x487598;
                continue;
            }
            0x487598 => {
                ecx = self.m.r32(0x654DC4);
                edx = (edx & !0xFFFF) | (((self.m.r16(0x654DC8) as u32)) & 0xFFFF);
                self.m.w32(0x8C1BA0, (ecx));
                self.m.w16(0x8C1BA4, ((edx & 0xFFFF)) as u16);
                pc = 0x487636;
                continue;
            }
            0x4875B7 => {
                eax = esp.wrapping_add(0xC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4875C1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_45c740(&mut r) { self.gen_bt.push(0x4875C1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x487570, 0x4875C1);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0xC);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x6441F8;
                self.m.w32(esp.wrapping_add(0x20), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4875D9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_413b90(&mut r) { self.gen_bt.push(0x4875D9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x487570, 0x4875D9);
                ecx = self.m.r32(eax);
                edx = 0x8C1BA0;
                pc = 0x4875E0;
                continue;
            }
            0x4875E0 => {
                eax = (eax & !0xFF) | (((self.m.r8(ecx) as u32)) & 0xFF);
                self.m.w8(edx, ((eax & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x4875E0; continue; }
                pc = 0x4875EE;
                continue;
            }
            0x4875EE => {
                eax = self.m.r32(esp.wrapping_add(8));
                let addo = 0xFFFFFFF0;
                eax = eax.wrapping_add(0xFFFFFFF0);
                fl_a = eax; fl_b = addo;
                edx = eax.wrapping_add(0xC);
                ecx = ecx | 0xFFFFFFFF;
                fl_a = ecx; fl_b = 0;
                { let t = self.m.r32(edx); let n = t.wrapping_add(ecx);
                self.m.w32(edx, (n));
                ecx = t;
                fl_a = n; fl_b = 0; }
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x48760E; continue; }
                pc = 0x487604;
                continue;
            }
            0x487604 => {
                ecx = self.m.r32(eax);
                edx = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(4));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x48760E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x48760E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x487570, 0x48760E);
                pc = 0x48760E;
                continue;
            }
            0x48760E => {
                self.m.w32(esp.wrapping_add(0x18), (0xFFFFFFFF));
                eax = self.m.r32(esp.wrapping_add(0xC));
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
                if (fl_a as i32) > 0 { pc = 0x487636; continue; }
                pc = 0x48762C;
                continue;
            }
            0x48762C => {
                ecx = self.m.r32(eax);
                edx = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(4));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x487636);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x487636); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x487570, 0x487636);
                pc = 0x487636;
                continue;
            }
            0x487636 => {
                eax = 0x8C1BA0;
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                pc = 0x487640;
                continue;
            }
            0x487640 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax.wrapping_add(1)) as u32)) & 0xFF);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x487640; continue; }
                pc = 0x48764A;
                continue;
            }
            0x48764A => {
                ecx = self.m.r32(0x654DCC);
                edx = (edx & !0xFFFF) | (((self.m.r16(0x654DD0) as u32)) & 0xFFFF);
                self.m.w32(eax, (ecx));
                ecx = (ecx & !0xFF) | (((self.m.r8(0x654DD2) as u32)) & 0xFF);
                self.m.w16(eax.wrapping_add(4), ((edx & 0xFFFF)) as u16);
                self.m.w8(eax.wrapping_add(6), ((ecx & 0xFF)) as u8);
                eax = self.m.r32(esi.wrapping_mul(4).wrapping_add(0x649BA0));
                ecx = eax;
                pc = 0x487670;
                continue;
            }
            0x487670 => {
                edx = (edx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x487670; continue; }
                pc = 0x487679;
                continue;
            }
            0x487679 => {
                edi = 0x8C1BA0;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                esi = ecx;
                let addo = 0xFFFFFFFF;
                edi = edi.wrapping_add(0xFFFFFFFF);
                fl_a = edi; fl_b = addo;
                pc = 0x487685;
                continue;
            }
            0x487685 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(edi.wrapping_add(1)) as u32)) & 0xFF);
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x487685; continue; }
                pc = 0x48768F;
                continue;
            }
            0x48768F => {
                ecx = eax;
                fl_c = (ecx >> (2 - 1)) & 1;
                ecx = (ecx >> (2 & 31));
                fl_a = ecx; fl_b = 0;
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                ecx = eax;
                ecx = ecx & 3;
                fl_a = ecx; fl_b = 0;
                { let n = ecx; if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r8(esi); self.m.w8(edi, v); esi = esi.wrapping_add(1); edi = edi.wrapping_add(1); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0x8C1BA0;
                esi = self.m.r32(esp);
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

    /// WA 0x487f10 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_487f10(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x487F10, 0);
        let mut pc = 0x487F10u32;
        loop {
            match pc {
            0x487F10 => {
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

}
