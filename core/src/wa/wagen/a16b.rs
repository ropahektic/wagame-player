//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x5ac040 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ac040(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5AC040, 0);
        let mut pc = 0x5AC040u32;
        loop {
            match pc {
            0x5AC040 => {
                let addo = 1;
                { let v = (self.m.r32(edi.wrapping_add(0xD8)).wrapping_add(1)); self.m.w32(edi.wrapping_add(0xD8), v); }
                fl_a = self.m.r32(edi.wrapping_add(0xD8)); fl_b = addo;
                eax = self.m.r32(edi.wrapping_add(0xD8));
                fl_a = eax; fl_b = self.m.r32(edi.wrapping_add(0xC4));
                if fl_a < fl_b { pc = 0x5AC133; continue; }
                pc = 0x5AC059;
                continue;
            }
            0x5AC059 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = edi.wrapping_add(0x68);
                pc = 0x5AC060;
                continue;
            }
            0x5AC060 => {
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AC069);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ae940(&mut r) { self.gen_bt.push(0x5AC069); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AC040, 0x5AC069);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5AC09B; continue; }
                pc = 0x5AC06D;
                continue;
            }
            0x5AC06D => {
                fl_a = self.m.r32(edi.wrapping_add(0x78)); fl_b = eax;
                if fl_a != fl_b { pc = 0x5AC060; continue; }
                pc = 0x5AC072;
                continue;
            }
            0x5AC072 => {
                eax = self.m.r32(edi.wrapping_add(0xA4));
                ecx = self.m.r32(edi.wrapping_add(0xA0));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AC087);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5abbe0(&mut r) { self.gen_bt.push(0x5AC087); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AC040, 0x5AC087);
                edx = self.m.r32(edi.wrapping_add(0xA0));
                eax = self.m.r32(edi.wrapping_add(0xA4));
                self.m.w32(edi.wrapping_add(0x74), (edx));
                self.m.w32(edi.wrapping_add(0x78), (eax));
                pc = 0x5AC060;
                continue;
            }
            0x5AC09B => {
                fl_a = eax; fl_b = 1;
                if fl_a == fl_b { pc = 0x5AC0F6; continue; }
                pc = 0x5AC0A0;
                continue;
            }
            0x5AC0A0 => {
                ecx = self.m.r32(edi.wrapping_add(0x80));
                fl_a = ecx & ecx; fl_b = 0;
                eax = self.m.r32(edi.wrapping_add(0x44));
                if fl_a == 0 { pc = 0x5AC0CE; continue; }
                pc = 0x5AC0AD;
                continue;
            }
            0x5AC0AD => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5AC0B8; continue; }
                pc = 0x5AC0B1;
                continue;
            }
            0x5AC0B1 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AC0B5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5AC0B5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AC040, 0x5AC0B5);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x5AC0B8;
                continue;
            }
            0x5AC0B8 => {
                eax = self.m.r32(edi.wrapping_add(0x40));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5AC0C7; continue; }
                pc = 0x5AC0BF;
                continue;
            }
            0x5AC0BF => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AC0C4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5AC0C4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AC040, 0x5AC0C4);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x5AC0C7;
                continue;
            }
            0x5AC0C7 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AC0CC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8b76(&mut r) { self.gen_bt.push(0x5AC0CC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AC040, 0x5AC0CC);
                pc = 0x5AC060;
                continue;
            }
            0x5AC0CE => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5AC0DD; continue; }
                pc = 0x5AC0D2;
                continue;
            }
            0x5AC0D2 => {
                { let v = 0x678C00; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AC0DA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5AC0DA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AC040, 0x5AC0DA);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x5AC0DD;
                continue;
            }
            0x5AC0DD => {
                eax = self.m.r32(edi.wrapping_add(0x40));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5AC0EC; continue; }
                pc = 0x5AC0E4;
                continue;
            }
            0x5AC0E4 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AC0E9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5AC0E9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AC040, 0x5AC0E9);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x5AC0EC;
                continue;
            }
            0x5AC0EC => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AC0F1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8b76(&mut r) { self.gen_bt.push(0x5AC0F1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AC040, 0x5AC0F1);
                pc = 0x5AC060;
                continue;
            }
            0x5AC0F6 => {
                ecx = self.m.r32(edi.wrapping_add(0x78));
                eax = self.m.r32(edi.wrapping_add(0xA4));
                fl_a = ecx; fl_b = eax;
                if fl_a >= fl_b { pc = 0x5AC114; continue; }
                pc = 0x5AC103;
                continue;
            }
            0x5AC103 => {
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                ecx = self.m.r32(edi.wrapping_add(0xA0));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AC114);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5abbe0(&mut r) { self.gen_bt.push(0x5AC114); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AC040, 0x5AC114);
                pc = 0x5AC114;
                continue;
            }
            0x5AC114 => {
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AC11B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ae830(&mut r) { self.gen_bt.push(0x5AC11B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AC040, 0x5AC11B);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5AC127; continue; }
                pc = 0x5AC11F;
                continue;
            }
            0x5AC11F => {
                esi = self.m.r32(ebx.wrapping_add(0x1C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AC127);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5af240(&mut r) { self.gen_bt.push(0x5AC127); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AC040, 0x5AC127);
                pc = 0x5AC127;
                continue;
            }
            0x5AC127 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(edi.wrapping_add(0x94), (0));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5AC133;
                continue;
            }
            0x5AC133 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5ac140 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ac140(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5AC140, 0);
        let mut pc = 0x5AC140u32;
        loop {
            match pc {
            0x5AC140 => {
                fl_a = esp; fl_b = 0x2C;
                esp = esp.wrapping_sub(0x2C);
                ecx = (self.m.r8(eax.wrapping_add(0xB)) as u32);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x34));
                edx = (edx & !0xFF) | (((self.m.r8(ebx.wrapping_add(0x119)) as u32)) & 0xFF);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(eax.wrapping_add(4));
                eax = self.m.r32(ebx.wrapping_add(0xDC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 7;
                ecx = ecx.wrapping_add(7);
                fl_a = ecx; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebx.wrapping_add(0xE0));
                fl_c = (((ecx as i32) >> (3 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (3 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                fl_a = (((edx & 0xFF) & 8) & 0xFF); fl_b = 0;
                self.m.w8(esp.wrapping_add(0x13), ((edx & 0xFF)) as u8);
                self.m.w32(esp.wrapping_add(0x14), (ebp));
                self.m.w32(esp.wrapping_add(0x20), (ecx));
                self.m.w32(esp.wrapping_add(0x28), (eax));
                self.m.w32(esp.wrapping_add(0x1C), (edi));
                self.m.w32(esp.wrapping_add(0x24), (edi));
                self.m.w32(esp.wrapping_add(0x18), (0x7FFFFFFF));
                if fl_a == 0 { pc = 0x5AC1CB; continue; }
                pc = 0x5AC18F;
                continue;
            }
            0x5AC18F => {
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = ((8) & 0xFF);
                if fl_a == fl_b { pc = 0x5AC1CB; continue; }
                pc = 0x5AC194;
                continue;
            }
            0x5AC194 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebp; fl_b = edx;
                self.m.w32(esp.wrapping_add(0x2C), (edx));
                if fl_a <= fl_b { pc = 0x5AC1C3; continue; }
                pc = 0x5AC19E;
                continue;
            }
            0x5AC19E => {
                pc = 0x5AC1A0;
                continue;
            }
            0x5AC1A0 => {
                esi = (self.m.r8(edi.wrapping_add(edx.wrapping_mul(1)).wrapping_add(1)) as u32);
                fl_a = esi; fl_b = 0x80;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5AC1B1; continue; }
                pc = 0x5AC1AD;
                continue;
            }
            0x5AC1AD => {
                eax = esi;
                pc = 0x5AC1B8;
                continue;
            }
            0x5AC1B1 => {
                eax = 0x100;
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                pc = 0x5AC1B8;
                continue;
            }
            0x5AC1B8 => {
                let addo = eax;
                { let v = (self.m.r32(esp.wrapping_add(0x2C)).wrapping_add(eax)); self.m.w32(esp.wrapping_add(0x2C), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x2C)); fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = ebp;
                if fl_a < fl_b { pc = 0x5AC1A0; continue; }
                pc = 0x5AC1C3;
                continue;
            }
            0x5AC1C3 => {
                edx = self.m.r32(esp.wrapping_add(0x2C));
                self.m.w32(esp.wrapping_add(0x18), (edx));
                pc = 0x5AC1CB;
                continue;
            }
            0x5AC1CB => {
                eax = (eax & !0xFF) | (((self.m.r8(esp.wrapping_add(0x13)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x10) & 0xFF);
                if fl_a != fl_b { pc = 0x5AC289; continue; }
                pc = 0x5AC1D7;
                continue;
            }
            0x5AC1D7 => {
                eax = self.m.r32(ebx.wrapping_add(0xE4));
                ebp = 0;
                fl_a = 0; fl_b = 0;
                esi = edi.wrapping_add(1);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = ecx & ecx; fl_b = 0;
                edx = esi;
                if fl_a == 0 { pc = 0x5AC1FF; continue; }
                pc = 0x5AC1EB;
                continue;
            }
            0x5AC1EB => {
                edi = ecx;
                ebp = ecx;
                pc = 0x5AC1F0;
                continue;
            }
            0x5AC1F0 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(edx) as u32)) & 0xFF);
                self.m.w8(eax, ((ecx & 0xFF)) as u8);
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = edi; fl_b = 1;
                edi = edi.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x5AC1F0; continue; }
                pc = 0x5AC1FF;
                continue;
            }
            0x5AC1FF => {
                edi = self.m.r32(esp.wrapping_add(0x14));
                fl_a = ebp; fl_b = edi;
                if fl_a >= fl_b { pc = 0x5AC224; continue; }
                pc = 0x5AC207;
                continue;
            }
            0x5AC207 => {
                fl_a = edi; fl_b = ebp;
                edi = edi.wrapping_sub(ebp);
                pc = 0x5AC210;
                continue;
            }
            0x5AC210 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(edx) as u32)) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = (((self.m.r8(esi) as u32)) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_sub((self.m.r8(esi) as u32))) & 0xFF);
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                self.m.w8(eax, ((ecx & 0xFF)) as u8);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = edi; fl_b = 1;
                edi = edi.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x5AC210; continue; }
                pc = 0x5AC224;
                continue;
            }
            0x5AC224 => {
                edx = self.m.r32(ebx.wrapping_add(0xE4));
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                pc = 0x5AC22E;
                continue;
            }
            0x5AC22E => {
                fl_a = (((self.m.r8(esp.wrapping_add(0x13)) as u32) & 0x20) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5AC41E; continue; }
                pc = 0x5AC239;
                continue;
            }
            0x5AC239 => {
                eax = self.m.r32(esp.wrapping_add(0x40));
                edx = self.m.r32(eax.wrapping_add(0xE8));
                esi = self.m.r32(esp.wrapping_add(0x24));
                eax = self.m.r32(esp.wrapping_add(0x28));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                ebx = 0;
                fl_a = 0; fl_b = 0;
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = ecx;
                if fl_a <= fl_b { pc = 0x5AC406; continue; }
                pc = 0x5AC262;
                continue;
            }
            0x5AC262 => {
                ebp = eax;
                fl_a = ebp; fl_b = esi;
                ebp = ebp.wrapping_sub(esi);
                pc = 0x5AC266;
                continue;
            }
            0x5AC266 => {
                eax = (eax & !0xFF) | (((self.m.r8(esi) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = (((self.m.r8(esi.wrapping_add(ebp.wrapping_mul(1))) as u32)) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF).wrapping_sub((self.m.r8(esi.wrapping_add(ebp.wrapping_mul(1))) as u32))) & 0xFF);
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                self.m.w8(edx.wrapping_sub(1), ((eax & 0xFF)) as u8);
                eax = (eax & 0xFF);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = eax; fl_b = 0x80;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5AC3EA; continue; }
                pc = 0x5AC282;
                continue;
            }
            0x5AC282 => {
                edi = eax;
                pc = 0x5AC3F1;
                continue;
            }
            0x5AC289 => {
                fl_a = (((eax & 0xFF) & 0x10) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5AC331; continue; }
                pc = 0x5AC291;
                continue;
            }
            0x5AC291 => {
                eax = self.m.r32(esp.wrapping_add(0x40));
                edx = self.m.r32(eax.wrapping_add(0xE4));
                eax = self.m.r32(esp.wrapping_add(0x20));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                ebp = 0;
                fl_a = 0; fl_b = 0;
                ebx = edi.wrapping_add(1);
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                esi = ebx;
                if fl_a == 0 { pc = 0x5AC2DE; continue; }
                pc = 0x5AC2AF;
                continue;
            }
            0x5AC2AF => {
                self.m.w32(esp.wrapping_add(0x30), (eax));
                ebp = eax;
                pc = 0x5AC2B5;
                continue;
            }
            0x5AC2B5 => {
                eax = (eax & !0xFF) | (((self.m.r8(esi) as u32)) & 0xFF);
                edi = (eax & 0xFF);
                fl_a = edi; fl_b = 0x80;
                self.m.w8(edx, ((eax & 0xFF)) as u8);
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5AC2C8; continue; }
                pc = 0x5AC2C4;
                continue;
            }
            0x5AC2C4 => {
                eax = edi;
                pc = 0x5AC2CF;
                continue;
            }
            0x5AC2C8 => {
                eax = 0x100;
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                pc = 0x5AC2CF;
                continue;
            }
            0x5AC2CF => {
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x30)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x30)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x30), v); }
                if fl_a != fl_b { pc = 0x5AC2B5; continue; }
                pc = 0x5AC2DE;
                continue;
            }
            0x5AC2DE => {
                fl_a = ebp; fl_b = self.m.r32(esp.wrapping_add(0x14));
                if fl_a >= fl_b { pc = 0x5AC319; continue; }
                pc = 0x5AC2E4;
                continue;
            }
            0x5AC2E4 => {
                eax = (eax & !0xFF) | (((self.m.r8(esi) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = (((self.m.r8(ebx) as u32)) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF).wrapping_sub((self.m.r8(ebx) as u32))) & 0xFF);
                self.m.w8(edx, ((eax & 0xFF)) as u8);
                eax = (eax & 0xFF);
                fl_a = eax; fl_b = 0x80;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5AC2F8; continue; }
                pc = 0x5AC2F4;
                continue;
            }
            0x5AC2F4 => {
                edi = eax;
                pc = 0x5AC2FF;
                continue;
            }
            0x5AC2F8 => {
                edi = 0x100;
                fl_a = edi; fl_b = eax;
                edi = edi.wrapping_sub(eax);
                pc = 0x5AC2FF;
                continue;
            }
            0x5AC2FF => {
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x18));
                if fl_a > fl_b { pc = 0x5AC331; continue; }
                pc = 0x5AC307;
                continue;
            }
            0x5AC307 => {
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = ebp; fl_b = self.m.r32(esp.wrapping_add(0x14));
                if fl_a < fl_b { pc = 0x5AC2E4; continue; }
                pc = 0x5AC319;
                continue;
            }
            0x5AC319 => {
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x18));
                if fl_a >= fl_b { pc = 0x5AC331; continue; }
                pc = 0x5AC31F;
                continue;
            }
            0x5AC31F => {
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x40));
                edx = self.m.r32(ecx.wrapping_add(0xE4));
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                pc = 0x5AC331;
                continue;
            }
            0x5AC331 => {
                fl_a = (((self.m.r8(esp.wrapping_add(0x13)) as u32)) & 0xFF); fl_b = ((0x20) & 0xFF);
                if fl_a != fl_b { pc = 0x5AC22E; continue; }
                pc = 0x5AC33C;
                continue;
            }
            0x5AC33C => {
                ebx = self.m.r32(esp.wrapping_add(0x40));
                eax = self.m.r32(ebx.wrapping_add(0xE8));
                ebp = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(esp.wrapping_add(0x24));
                edx = 0;
                fl_a = 0; fl_b = 0;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = ebp & ebp; fl_b = 0;
                edi = ecx.wrapping_add(1);
                if fl_a == 0 { pc = 0x5AC376; continue; }
                pc = 0x5AC35A;
                continue;
            }
            0x5AC35A => {
                esi = edi;
                fl_a = esi; fl_b = ecx;
                esi = esi.wrapping_sub(ecx);
                let addo = self.m.r32(esp.wrapping_add(0x28));
                esi = esi.wrapping_add(self.m.r32(esp.wrapping_add(0x28)));
                fl_a = esi; fl_b = addo;
                pc = 0x5AC362;
                continue;
            }
            0x5AC362 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(edi.wrapping_add(edx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = (((self.m.r8(esi) as u32)) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_sub((self.m.r8(esi) as u32))) & 0xFF);
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                self.m.w8(eax, ((ecx & 0xFF)) as u8);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = edx; fl_b = ebp;
                if fl_a < fl_b { pc = 0x5AC362; continue; }
                pc = 0x5AC376;
                continue;
            }
            0x5AC376 => {
                edx = self.m.r32(ebx.wrapping_add(0xE8));
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                pc = 0x5AC380;
                continue;
            }
            0x5AC380 => {
                fl_a = (((self.m.r8(esp.wrapping_add(0x13)) as u32) & 0x40) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5AC5AC; continue; }
                pc = 0x5AC38B;
                continue;
            }
            0x5AC38B => {
                edx = self.m.r32(esp.wrapping_add(0x40));
                ebp = self.m.r32(esp.wrapping_add(0x24));
                esi = self.m.r32(edx.wrapping_add(0xEC));
                edi = self.m.r32(esp.wrapping_add(0x28));
                eax = self.m.r32(esp.wrapping_add(0x20));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = eax; fl_b = ecx;
                self.m.w32(esp.wrapping_add(0x2C), (ecx));
                ebx = ebp;
                if fl_a <= fl_b { pc = 0x5AC53A; continue; }
                pc = 0x5AC3BA;
                continue;
            }
            0x5AC3BA => {
                self.m.w32(esp.wrapping_add(0x30), (eax));
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                pc = 0x5AC3C2;
                continue;
            }
            0x5AC3C2 => {
                edx = (edx & !0xFF) | (((self.m.r8(edi) as u32)) & 0xFF);
                eax = (eax & !0xFF) | (((self.m.r8(ebx) as u32)) & 0xFF);
                fl_c = ((((edx & 0xFF)) & 0xFF) >> (1 - 1)) & 1;
                edx = (edx & !0xFF) | ((((((edx & 0xFF)) & 0xFF) >> (1 & 31))) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = (((edx & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF).wrapping_sub((edx & 0xFF))) & 0xFF);
                self.m.w8(esi, ((eax & 0xFF)) as u8);
                eax = (eax & 0xFF);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = eax; fl_b = 0x80;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5AC526; continue; }
                pc = 0x5AC3E3;
                continue;
            }
            0x5AC3E3 => {
                edx = eax;
                pc = 0x5AC52D;
                continue;
            }
            0x5AC3EA => {
                edi = 0x100;
                fl_a = edi; fl_b = eax;
                edi = edi.wrapping_sub(eax);
                pc = 0x5AC3F1;
                continue;
            }
            0x5AC3F1 => {
                let addo = edi;
                ebx = ebx.wrapping_add(edi);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x18));
                if fl_a > fl_b { pc = 0x5AC41E; continue; }
                pc = 0x5AC3F9;
                continue;
            }
            0x5AC3F9 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x14));
                if fl_a < fl_b { pc = 0x5AC266; continue; }
                pc = 0x5AC406;
                continue;
            }
            0x5AC406 => {
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x18));
                if fl_a >= fl_b { pc = 0x5AC41E; continue; }
                pc = 0x5AC40C;
                continue;
            }
            0x5AC40C => {
                ecx = self.m.r32(esp.wrapping_add(0x40));
                edx = self.m.r32(ecx.wrapping_add(0xE8));
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                pc = 0x5AC41E;
                continue;
            }
            0x5AC41E => {
                fl_a = (((self.m.r8(esp.wrapping_add(0x13)) as u32)) & 0xFF); fl_b = ((0x40) & 0xFF);
                if fl_a != fl_b { pc = 0x5AC380; continue; }
                pc = 0x5AC429;
                continue;
            }
            0x5AC429 => {
                ecx = self.m.r32(esp.wrapping_add(0x40));
                ebp = self.m.r32(esp.wrapping_add(0x24));
                esi = self.m.r32(ecx.wrapping_add(0xEC));
                edi = self.m.r32(esp.wrapping_add(0x28));
                eax = 0;
                fl_a = 0; fl_b = 0;
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x20)); fl_b = eax;
                ebx = ebp;
                if fl_a <= fl_b { pc = 0x5AC470; continue; }
                pc = 0x5AC44E;
                continue;
            }
            0x5AC44E => {
                eax = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(esp.wrapping_add(0x30), (eax));
                pc = 0x5AC456;
                continue;
            }
            0x5AC456 => {
                edx = (edx & !0xFF) | (((self.m.r8(edi) as u32)) & 0xFF);
                ecx = (ecx & !0xFF) | (((self.m.r8(ebx) as u32)) & 0xFF);
                fl_c = ((((edx & 0xFF)) & 0xFF) >> (1 - 1)) & 1;
                edx = (edx & !0xFF) | ((((((edx & 0xFF)) & 0xFF) >> (1 & 31))) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = (((edx & 0xFF)) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_sub((edx & 0xFF))) & 0xFF);
                self.m.w8(esi, ((ecx & 0xFF)) as u8);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x30)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x30)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x30), v); }
                if fl_a != fl_b { pc = 0x5AC456; continue; }
                pc = 0x5AC470;
                continue;
            }
            0x5AC470 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                fl_a = eax; fl_b = ecx;
                if fl_a >= fl_b { pc = 0x5AC4A5; continue; }
                pc = 0x5AC478;
                continue;
            }
            0x5AC478 => {
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                pc = 0x5AC480;
                continue;
            }
            0x5AC480 => {
                edx = (self.m.r8(ebp) as u32);
                eax = (self.m.r8(edi) as u32);
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = (edx & !0xFF) | (((self.m.r8(ebx) as u32)) & 0xFF);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = (((eax & 0xFF)) & 0xFF);
                edx = (edx & !0xFF) | (((edx & 0xFF).wrapping_sub((eax & 0xFF))) & 0xFF);
                self.m.w8(esi, ((edx & 0xFF)) as u8);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x5AC480; continue; }
                pc = 0x5AC4A5;
                continue;
            }
            0x5AC4A5 => {
                eax = self.m.r32(esp.wrapping_add(0x40));
                ecx = self.m.r32(eax.wrapping_add(0xEC));
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                pc = 0x5AC4B3;
                continue;
            }
            0x5AC4B3 => {
                fl_a = (((self.m.r8(esp.wrapping_add(0x13)) as u32) & 0x80) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5AC7B7; continue; }
                pc = 0x5AC4BE;
                continue;
            }
            0x5AC4BE => {
                edx = self.m.r32(esp.wrapping_add(0x40));
                ebp = self.m.r32(esp.wrapping_add(0x24));
                esi = self.m.r32(esp.wrapping_add(0x28));
                edi = self.m.r32(edx.wrapping_add(0xF0));
                eax = self.m.r32(esp.wrapping_add(0x20));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = eax; fl_b = ecx;
                self.m.w32(esp.wrapping_add(0x30), (ecx));
                self.m.w32(esp.wrapping_add(0x2C), (ecx));
                ebx = ebp;
                self.m.w32(esp.wrapping_add(0x24), (ebp));
                self.m.w32(esp.wrapping_add(0x28), (esi));
                if fl_a <= fl_b { pc = 0x5AC6C9; continue; }
                pc = 0x5AC4F9;
                continue;
            }
            0x5AC4F9 => {
                self.m.w32(esp.wrapping_add(0x30), (eax));
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                pc = 0x5AC501;
                continue;
            }
            0x5AC501 => {
                eax = (eax & !0xFF) | (((self.m.r8(ebx) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = (((self.m.r8(esi) as u32)) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF).wrapping_sub((self.m.r8(esi) as u32))) & 0xFF);
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                self.m.w8(edi.wrapping_sub(1), ((eax & 0xFF)) as u8);
                eax = (eax & 0xFF);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = eax; fl_b = 0x80;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5AC6AD; continue; }
                pc = 0x5AC51F;
                continue;
            }
            0x5AC51F => {
                edx = eax;
                pc = 0x5AC6B4;
                continue;
            }
            0x5AC526 => {
                edx = 0x100;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                pc = 0x5AC52D;
                continue;
            }
            0x5AC52D => {
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x30)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x30)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x30), v); }
                if fl_a != fl_b { pc = 0x5AC3C2; continue; }
                pc = 0x5AC53A;
                continue;
            }
            0x5AC53A => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                fl_a = self.m.r32(esp.wrapping_add(0x2C)); fl_b = eax;
                if fl_a >= fl_b { pc = 0x5AC594; continue; }
                pc = 0x5AC544;
                continue;
            }
            0x5AC544 => {
                edx = (self.m.r8(ebp) as u32);
                eax = (self.m.r8(edi) as u32);
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = eax;
                eax = (eax & !0xFF) | (((self.m.r8(ebx) as u32)) & 0xFF);
                fl_c = (((edx as i32) >> (1 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (1 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = (((edx & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF).wrapping_sub((edx & 0xFF))) & 0xFF);
                self.m.w8(esi, ((eax & 0xFF)) as u8);
                eax = (eax & 0xFF);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = eax; fl_b = 0x80;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5AC574; continue; }
                pc = 0x5AC570;
                continue;
            }
            0x5AC570 => {
                edx = eax;
                pc = 0x5AC57B;
                continue;
            }
            0x5AC574 => {
                edx = 0x100;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                pc = 0x5AC57B;
                continue;
            }
            0x5AC57B => {
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x18));
                if fl_a > fl_b { pc = 0x5AC5AC; continue; }
                pc = 0x5AC583;
                continue;
            }
            0x5AC583 => {
                eax = self.m.r32(esp.wrapping_add(0x2C));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                if fl_a < fl_b { pc = 0x5AC544; continue; }
                pc = 0x5AC594;
                continue;
            }
            0x5AC594 => {
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x18));
                if fl_a >= fl_b { pc = 0x5AC5AC; continue; }
                pc = 0x5AC59A;
                continue;
            }
            0x5AC59A => {
                eax = self.m.r32(esp.wrapping_add(0x40));
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                ecx = self.m.r32(eax.wrapping_add(0xEC));
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                pc = 0x5AC5AC;
                continue;
            }
            0x5AC5AC => {
                fl_a = (((self.m.r8(esp.wrapping_add(0x13)) as u32)) & 0xFF); fl_b = ((0x80) & 0xFF);
                if fl_a != fl_b { pc = 0x5AC4B3; continue; }
                pc = 0x5AC5B7;
                continue;
            }
            0x5AC5B7 => {
                edx = self.m.r32(esp.wrapping_add(0x40));
                ebx = self.m.r32(edx.wrapping_add(0xF0));
                eax = self.m.r32(esp.wrapping_add(0x24));
                edx = self.m.r32(esp.wrapping_add(0x28));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x20)); fl_b = ecx;
                esi = eax;
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                edi = edx;
                if fl_a <= fl_b { pc = 0x5AC60D; continue; }
                pc = 0x5AC5E2;
                continue;
            }
            0x5AC5E2 => {
                ebp = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(esp.wrapping_add(0x30), (ebp));
                pc = 0x5AC5F0;
                continue;
            }
            0x5AC5F0 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(esi) as u32)) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = (((self.m.r8(edi) as u32)) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_sub((self.m.r8(edi) as u32))) & 0xFF);
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                self.m.w8(ebx.wrapping_sub(1), ((ecx & 0xFF)) as u8);
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = ebp; fl_b = 1;
                ebp = ebp.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x5AC5F0; continue; }
                pc = 0x5AC605;
                continue;
            }
            0x5AC605 => {
                ecx = self.m.r32(esp.wrapping_add(0x30));
                self.m.w32(esp.wrapping_add(0x2C), (esi));
                pc = 0x5AC60D;
                continue;
            }
            0x5AC60D => {
                esi = self.m.r32(esp.wrapping_add(0x14));
                fl_a = ecx; fl_b = esi;
                ebp = eax;
                if fl_a >= fl_b { pc = 0x5AC7A9; continue; }
                pc = 0x5AC61B;
                continue;
            }
            0x5AC61B => {
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                fl_a = esi; fl_b = ecx;
                esi = esi.wrapping_sub(ecx);
                self.m.w32(esp.wrapping_add(0x28), (edx));
                self.m.w32(esp.wrapping_add(0x24), (esi));
                pc = 0x5AC634;
                continue;
            }
            0x5AC630 => {
                edx = self.m.r32(esp.wrapping_add(0x28));
                pc = 0x5AC634;
                continue;
            }
            0x5AC634 => {
                esi = (self.m.r8(edx.wrapping_add(ebp.wrapping_mul(1))) as u32);
                eax = (self.m.r8(edi) as u32);
                edx = (self.m.r8(ebp) as u32);
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                self.m.w32(esp.wrapping_add(0x20), (edx));
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = edx; fl_b = esi;
                edx = edx.wrapping_sub(esi);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x5AC65F; continue; }
                pc = 0x5AC655;
                continue;
            }
            0x5AC655 => {
                ecx = eax;
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                self.m.w32(esp.wrapping_add(0x30), (ecx));
                pc = 0x5AC663;
                continue;
            }
            0x5AC65F => {
                self.m.w32(esp.wrapping_add(0x30), (eax));
                pc = 0x5AC663;
                continue;
            }
            0x5AC663 => {
                fl_a = edx & edx; fl_b = 0;
                ecx = edx;
                if (fl_a as i32) >= 0 { pc = 0x5AC66B; continue; }
                pc = 0x5AC669;
                continue;
            }
            0x5AC669 => {
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                pc = 0x5AC66B;
                continue;
            }
            0x5AC66B => {
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                if (fl_a as i32) >= 0 { pc = 0x5AC671; continue; }
                pc = 0x5AC66F;
                continue;
            }
            0x5AC66F => {
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                pc = 0x5AC671;
                continue;
            }
            0x5AC671 => {
                edx = self.m.r32(esp.wrapping_add(0x30));
                fl_a = edx; fl_b = ecx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5AC683; continue; }
                pc = 0x5AC679;
                continue;
            }
            0x5AC679 => {
                fl_a = edx; fl_b = eax;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5AC683; continue; }
                pc = 0x5AC67D;
                continue;
            }
            0x5AC67D => {
                eax = self.m.r32(esp.wrapping_add(0x20));
                pc = 0x5AC68D;
                continue;
            }
            0x5AC683 => {
                fl_a = ecx; fl_b = eax;
                eax = self.m.r32(esp.wrapping_add(0x1C));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5AC68D; continue; }
                pc = 0x5AC68B;
                continue;
            }
            0x5AC68B => {
                eax = esi;
                pc = 0x5AC68D;
                continue;
            }
            0x5AC68D => {
                esi = self.m.r32(esp.wrapping_add(0x2C));
                edx = (edx & !0xFF) | (((self.m.r8(esi) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = (((eax & 0xFF)) & 0xFF);
                edx = (edx & !0xFF) | (((edx & 0xFF).wrapping_sub((eax & 0xFF))) & 0xFF);
                self.m.w8(ebx, ((edx & 0xFF)) as u8);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x24)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x24)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x24), v); }
                self.m.w32(esp.wrapping_add(0x2C), (esi));
                if fl_a != fl_b { pc = 0x5AC630; continue; }
                pc = 0x5AC6A8;
                continue;
            }
            0x5AC6A8 => {
                pc = 0x5AC7A9;
                continue;
            }
            0x5AC6AD => {
                edx = 0x100;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                pc = 0x5AC6B4;
                continue;
            }
            0x5AC6B4 => {
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x30)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x30)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x30), v); }
                if fl_a != fl_b { pc = 0x5AC501; continue; }
                pc = 0x5AC6C1;
                continue;
            }
            0x5AC6C1 => {
                self.m.w32(esp.wrapping_add(0x30), (ecx));
                self.m.w32(esp.wrapping_add(0x24), (ebx));
                pc = 0x5AC6C9;
                continue;
            }
            0x5AC6C9 => {
                edx = self.m.r32(esp.wrapping_add(0x2C));
                fl_a = edx; fl_b = self.m.r32(esp.wrapping_add(0x14));
                eax = ebp;
                if fl_a >= fl_b { pc = 0x5AC7A3; continue; }
                pc = 0x5AC6D9;
                continue;
            }
            0x5AC6D9 => {
                ecx = self.m.r32(esp.wrapping_add(0x28));
                fl_a = ecx; fl_b = ebp;
                ecx = ecx.wrapping_sub(ebp);
                self.m.w32(esp.wrapping_add(0x28), (ecx));
                pc = 0x5AC6FC;
                continue;
            }
            0x5AC6F0 => {
                esi = self.m.r32(esp.wrapping_add(0x34));
                eax = self.m.r32(esp.wrapping_add(0x38));
                ecx = self.m.r32(esp.wrapping_add(0x28));
                pc = 0x5AC6FC;
                continue;
            }
            0x5AC6FC => {
                ebp = (self.m.r8(esi) as u32);
                ebx = (self.m.r8(eax) as u32);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x34), (esi));
                esi = (self.m.r8(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(1)) as u32);
                self.m.w32(esp.wrapping_add(0x38), (eax));
                eax = ebp;
                edx = ebx;
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                fl_a = edx; fl_b = esi;
                edx = edx.wrapping_sub(esi);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x5AC72B; continue; }
                pc = 0x5AC721;
                continue;
            }
            0x5AC721 => {
                ecx = eax;
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                self.m.w32(esp.wrapping_add(0x20), (ecx));
                pc = 0x5AC72F;
                continue;
            }
            0x5AC72B => {
                self.m.w32(esp.wrapping_add(0x20), (eax));
                pc = 0x5AC72F;
                continue;
            }
            0x5AC72F => {
                fl_a = edx & edx; fl_b = 0;
                ecx = edx;
                if (fl_a as i32) >= 0 { pc = 0x5AC737; continue; }
                pc = 0x5AC735;
                continue;
            }
            0x5AC735 => {
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                pc = 0x5AC737;
                continue;
            }
            0x5AC737 => {
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                if (fl_a as i32) >= 0 { pc = 0x5AC73D; continue; }
                pc = 0x5AC73B;
                continue;
            }
            0x5AC73B => {
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                pc = 0x5AC73D;
                continue;
            }
            0x5AC73D => {
                edx = self.m.r32(esp.wrapping_add(0x20));
                fl_a = edx; fl_b = ecx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5AC74D; continue; }
                pc = 0x5AC745;
                continue;
            }
            0x5AC745 => {
                fl_a = edx; fl_b = eax;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5AC74D; continue; }
                pc = 0x5AC749;
                continue;
            }
            0x5AC749 => {
                edx = ebx;
                pc = 0x5AC755;
                continue;
            }
            0x5AC74D => {
                fl_a = ecx; fl_b = eax;
                edx = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5AC755; continue; }
                pc = 0x5AC753;
                continue;
            }
            0x5AC753 => {
                edx = esi;
                pc = 0x5AC755;
                continue;
            }
            0x5AC755 => {
                ecx = self.m.r32(esp.wrapping_add(0x24));
                eax = (eax & !0xFF) | (((self.m.r8(ecx) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = (((edx & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF).wrapping_sub((edx & 0xFF))) & 0xFF);
                self.m.w8(edi, ((eax & 0xFF)) as u8);
                eax = (eax & 0xFF);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = eax; fl_b = 0x80;
                self.m.w32(esp.wrapping_add(0x24), (ecx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5AC777; continue; }
                pc = 0x5AC773;
                continue;
            }
            0x5AC773 => {
                edx = eax;
                pc = 0x5AC77E;
                continue;
            }
            0x5AC777 => {
                edx = 0x100;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                pc = 0x5AC77E;
                continue;
            }
            0x5AC77E => {
                ecx = self.m.r32(esp.wrapping_add(0x30));
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x18));
                self.m.w32(esp.wrapping_add(0x30), (ecx));
                if fl_a > fl_b { pc = 0x5AC7B7; continue; }
                pc = 0x5AC78E;
                continue;
            }
            0x5AC78E => {
                eax = self.m.r32(esp.wrapping_add(0x2C));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                if fl_a < fl_b { pc = 0x5AC6F0; continue; }
                pc = 0x5AC7A3;
                continue;
            }
            0x5AC7A3 => {
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x18));
                if fl_a >= fl_b { pc = 0x5AC7B7; continue; }
                pc = 0x5AC7A9;
                continue;
            }
            0x5AC7A9 => {
                eax = self.m.r32(esp.wrapping_add(0x40));
                ecx = self.m.r32(eax.wrapping_add(0xF0));
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                pc = 0x5AC7B7;
                continue;
            }
            0x5AC7B7 => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                ecx = self.m.r32(esp.wrapping_add(0x40));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AC7C4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ac7d0(&mut r) { self.gen_bt.push(0x5AC7C4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AC140, 0x5AC7C4);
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
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5ac7d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ac7d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5AC7D0, 0);
        let mut pc = 0x5AC7D0u32;
        loop {
            match pc {
            0x5A8FE0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5A90BB; continue; }
                pc = 0x5A8FEB;
                continue;
            }
            0x5A8FEB => {
                eax = self.m.r32(esi.wrapping_add(0xD8));
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0xC4));
                if fl_a >= fl_b { pc = 0x5A90BB; continue; }
                pc = 0x5A8FFD;
                continue;
            }
            0x5A8FFD => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi.wrapping_add(0x68);
                pc = 0x5A9001;
                continue;
            }
            0x5A9001 => {
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A900A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ae940(&mut r) { self.gen_bt.push(0x5A900A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AC7D0, 0x5A900A);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5A9045; continue; }
                pc = 0x5A900E;
                continue;
            }
            0x5A900E => {
                ecx = self.m.r32(esi.wrapping_add(0x80));
                fl_a = ecx & ecx; fl_b = 0;
                eax = self.m.r32(esi.wrapping_add(0x44));
                if fl_a == 0 { pc = 0x5A9022; continue; }
                pc = 0x5A901B;
                continue;
            }
            0x5A901B => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5A9031; continue; }
                pc = 0x5A901F;
                continue;
            }
            0x5A901F => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5A902B;
                continue;
            }
            0x5A9022 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5A9031; continue; }
                pc = 0x5A9026;
                continue;
            }
            0x5A9026 => {
                { let v = 0x678C00; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5A902B;
                continue;
            }
            0x5A902B => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A902E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A902E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AC7D0, 0x5A902E);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x5A9031;
                continue;
            }
            0x5A9031 => {
                eax = self.m.r32(esi.wrapping_add(0x40));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5A9040; continue; }
                pc = 0x5A9038;
                continue;
            }
            0x5A9038 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A903D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A903D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AC7D0, 0x5A903D);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x5A9040;
                continue;
            }
            0x5A9040 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A9045);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8b76(&mut r) { self.gen_bt.push(0x5A9045); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AC7D0, 0x5A9045);
                pc = 0x5A9045;
                continue;
            }
            0x5A9045 => {
                fl_a = self.m.r32(esi.wrapping_add(0x78)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5A9072; continue; }
                pc = 0x5A904B;
                continue;
            }
            0x5A904B => {
                ecx = self.m.r32(esi.wrapping_add(0xA4));
                edx = self.m.r32(esi.wrapping_add(0xA0));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A905E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5abbe0(&mut r) { self.gen_bt.push(0x5A905E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AC7D0, 0x5A905E);
                eax = self.m.r32(esi.wrapping_add(0xA0));
                ecx = self.m.r32(esi.wrapping_add(0xA4));
                self.m.w32(esi.wrapping_add(0x74), (eax));
                self.m.w32(esi.wrapping_add(0x78), (ecx));
                pc = 0x5A9001;
                continue;
            }
            0x5A9072 => {
                eax = self.m.r32(esi.wrapping_add(0xA4));
                ecx = self.m.r32(esi.wrapping_add(0x78));
                fl_a = eax; fl_b = ecx;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == fl_b { pc = 0x5A90A1; continue; }
                pc = 0x5A9080;
                continue;
            }
            0x5A9080 => {
                edx = self.m.r32(esi.wrapping_add(0xA0));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A908F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5abbe0(&mut r) { self.gen_bt.push(0x5A908F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AC7D0, 0x5A908F);
                eax = self.m.r32(esi.wrapping_add(0xA0));
                ecx = self.m.r32(esi.wrapping_add(0xA4));
                self.m.w32(esi.wrapping_add(0x74), (eax));
                self.m.w32(esi.wrapping_add(0x78), (ecx));
                pc = 0x5A90A1;
                continue;
            }
            0x5A90A1 => {
                eax = self.m.r32(esi.wrapping_add(0x124));
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x12C), (0));
                if fl_a == 0 { pc = 0x5A90BB; continue; }
                pc = 0x5A90B5;
                continue;
            }
            0x5A90B5 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5A90B8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5A90B8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AC7D0, 0x5A90B8);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x5A90BB;
                continue;
            }
            0x5A90BB => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5AC7D0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                ecx = self.m.r32(esi.wrapping_add(0xF8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi.wrapping_add(0x68);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w32(edi, (eax));
                self.m.w32(esi.wrapping_add(0x6C), (ecx));
                pc = 0x5AC7E5;
                continue;
            }
            0x5AC7E5 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AC7EE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ae940(&mut r) { self.gen_bt.push(0x5AC7EE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AC7D0, 0x5AC7EE);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5AC829; continue; }
                pc = 0x5AC7F2;
                continue;
            }
            0x5AC7F2 => {
                ecx = self.m.r32(esi.wrapping_add(0x80));
                fl_a = ecx & ecx; fl_b = 0;
                eax = self.m.r32(esi.wrapping_add(0x44));
                if fl_a == 0 { pc = 0x5AC806; continue; }
                pc = 0x5AC7FF;
                continue;
            }
            0x5AC7FF => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5AC815; continue; }
                pc = 0x5AC803;
                continue;
            }
            0x5AC803 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5AC80F;
                continue;
            }
            0x5AC806 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5AC815; continue; }
                pc = 0x5AC80A;
                continue;
            }
            0x5AC80A => {
                { let v = 0x678C00; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5AC80F;
                continue;
            }
            0x5AC80F => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AC812);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5AC812); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AC7D0, 0x5AC812);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x5AC815;
                continue;
            }
            0x5AC815 => {
                eax = self.m.r32(esi.wrapping_add(0x40));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5AC824; continue; }
                pc = 0x5AC81C;
                continue;
            }
            0x5AC81C => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AC821);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5AC821); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AC7D0, 0x5AC821);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x5AC824;
                continue;
            }
            0x5AC824 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AC829);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8b76(&mut r) { self.gen_bt.push(0x5AC829); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AC7D0, 0x5AC829);
                pc = 0x5AC829;
                continue;
            }
            0x5AC829 => {
                fl_a = self.m.r32(esi.wrapping_add(0x78)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5AC854; continue; }
                pc = 0x5AC82F;
                continue;
            }
            0x5AC82F => {
                edx = self.m.r32(esi.wrapping_add(0xA4));
                eax = self.m.r32(esi.wrapping_add(0xA0));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AC842);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5abbe0(&mut r) { self.gen_bt.push(0x5AC842); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AC7D0, 0x5AC842);
                ecx = self.m.r32(esi.wrapping_add(0xA0));
                edx = self.m.r32(esi.wrapping_add(0xA4));
                self.m.w32(esi.wrapping_add(0x74), (ecx));
                self.m.w32(esi.wrapping_add(0x78), (edx));
                pc = 0x5AC854;
                continue;
            }
            0x5AC854 => {
                fl_a = self.m.r32(esi.wrapping_add(0x6C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5AC7E5; continue; }
                pc = 0x5AC85A;
                continue;
            }
            0x5AC85A => {
                eax = self.m.r32(esi.wrapping_add(0xDC));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5AC876; continue; }
                pc = 0x5AC864;
                continue;
            }
            0x5AC864 => {
                ecx = self.m.r32(esi.wrapping_add(0xE0));
                self.m.w32(esi.wrapping_add(0xDC), (ecx));
                self.m.w32(esi.wrapping_add(0xE0), (eax));
                pc = 0x5AC876;
                continue;
            }
            0x5AC876 => {
                edi = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AC87D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ac040(&mut r) { self.gen_bt.push(0x5AC87D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AC7D0, 0x5AC87D);
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0x12C)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0x12C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x12C)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x128));
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esi.wrapping_add(0x12C));
                if fl_a == 0 { pc = 0x5AC8A1; continue; }
                pc = 0x5AC894;
                continue;
            }
            0x5AC894 => {
                fl_a = ecx; fl_b = eax;
                if fl_a < fl_b { pc = 0x5AC8A1; continue; }
                pc = 0x5AC898;
                continue;
            }
            0x5AC898 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5A8FE0;
                continue;
            }
            0x5AC8A1 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x5ae2d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ae2d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5AE2D0, 0);
        let mut pc = 0x5AE2D0u32;
        loop {
            match pc {
            0x5AE2D0 => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5AE2D9; continue; }
                pc = 0x5AE2D4;
                continue;
            }
            0x5AE2D4 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5AE2D9 => {
                eax = self.m.r32(esp.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(8));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AE2E7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ae2f0(&mut r) { self.gen_bt.push(0x5AE2E7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AE2D0, 0x5AE2E7);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5ae2f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ae2f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5AE2F0, 0);
        let mut pc = 0x5AE2F0u32;
        loop {
            match pc {
            0x5AE2F0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(8));
                fl_a = esi & esi; fl_b = 0;
                eax = !eax;
                if fl_a == 0 { pc = 0x5AE322; continue; }
                pc = 0x5AE2FB;
                continue;
            }
            0x5AE2FB => {
                pc = 0x5AE300;
                continue;
            }
            0x5AE300 => {
                fl_a = (((ecx & 0xFF) & 3) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5AE322; continue; }
                pc = 0x5AE305;
                continue;
            }
            0x5AE305 => {
                edx = (self.m.r8(ecx) as u32);
                edx = edx ^ eax;
                fl_a = edx; fl_b = 0;
                edx = edx & 0xFF;
                fl_a = edx; fl_b = 0;
                fl_c = (eax >> (8 - 1)) & 1;
                eax = (eax >> (8 & 31));
                fl_a = eax; fl_b = 0;
                eax = eax ^ self.m.r32(edx.wrapping_mul(4).wrapping_add(0x646130));
                fl_a = eax; fl_b = 0;
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = esi; fl_b = 1;
                esi = esi.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x5AE300; continue; }
                pc = 0x5AE322;
                continue;
            }
            0x5AE322 => {
                fl_a = esi; fl_b = 0x20;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a < fl_b { pc = 0x5AE50C; continue; }
                pc = 0x5AE32D;
                continue;
            }
            0x5AE32D => {
                edi = esi;
                fl_c = (edi >> (5 - 1)) & 1;
                edi = (edi >> (5 & 31));
                fl_a = edi; fl_b = 0;
                pc = 0x5AE332;
                continue;
            }
            0x5AE332 => {
                eax = eax ^ self.m.r32(ecx);
                fl_a = eax; fl_b = 0;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                edx = eax;
                fl_c = (edx >> (16 - 1)) & 1;
                edx = (edx >> (0x10 & 31));
                fl_a = edx; fl_b = 0;
                ebx = ((eax >> 8) & 0xFF);
                edx = edx & 0xFF;
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x646530));
                edx = edx ^ self.m.r32(ebx.wrapping_mul(4).wrapping_add(0x646930));
                fl_a = edx; fl_b = 0;
                ebx = eax;
                eax = eax & 0xFF;
                fl_a = eax; fl_b = 0;
                fl_c = (ebx >> (24 - 1)) & 1;
                ebx = (ebx >> (0x18 & 31));
                fl_a = ebx; fl_b = 0;
                edx = edx ^ self.m.r32(ebx.wrapping_mul(4).wrapping_add(0x646130));
                fl_a = edx; fl_b = 0;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                edx = edx ^ self.m.r32(eax.wrapping_mul(4).wrapping_add(0x646D30));
                fl_a = edx; fl_b = 0;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                edx = edx ^ self.m.r32(ecx.wrapping_sub(8));
                fl_a = edx; fl_b = 0;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                eax = edx;
                fl_c = (eax >> (16 - 1)) & 1;
                eax = (eax >> (0x10 & 31));
                fl_a = eax; fl_b = 0;
                eax = eax & 0xFF;
                fl_a = eax; fl_b = 0;
                eax = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x646530));
                ebx = ((edx >> 8) & 0xFF);
                eax = eax ^ self.m.r32(ebx.wrapping_mul(4).wrapping_add(0x646930));
                fl_a = eax; fl_b = 0;
                ebx = edx;
                edx = edx & 0xFF;
                fl_a = edx; fl_b = 0;
                fl_c = (ebx >> (24 - 1)) & 1;
                ebx = (ebx >> (0x18 & 31));
                fl_a = ebx; fl_b = 0;
                eax = eax ^ self.m.r32(ebx.wrapping_mul(4).wrapping_add(0x646130));
                fl_a = eax; fl_b = 0;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                eax = eax ^ self.m.r32(edx.wrapping_mul(4).wrapping_add(0x646D30));
                fl_a = eax; fl_b = 0;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                eax = eax ^ self.m.r32(ecx.wrapping_sub(0x10));
                fl_a = eax; fl_b = 0;
                edx = eax;
                fl_c = (edx >> (16 - 1)) & 1;
                edx = (edx >> (0x10 & 31));
                fl_a = edx; fl_b = 0;
                ebx = ((eax >> 8) & 0xFF);
                edx = edx & 0xFF;
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x646530));
                edx = edx ^ self.m.r32(ebx.wrapping_mul(4).wrapping_add(0x646930));
                fl_a = edx; fl_b = 0;
                ebx = eax;
                eax = eax & 0xFF;
                fl_a = eax; fl_b = 0;
                fl_c = (ebx >> (24 - 1)) & 1;
                ebx = (ebx >> (0x18 & 31));
                fl_a = ebx; fl_b = 0;
                edx = edx ^ self.m.r32(ebx.wrapping_mul(4).wrapping_add(0x646130));
                fl_a = edx; fl_b = 0;
                edx = edx ^ self.m.r32(eax.wrapping_mul(4).wrapping_add(0x646D30));
                fl_a = edx; fl_b = 0;
                edx = edx ^ self.m.r32(ecx.wrapping_sub(0xC));
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (16 - 1)) & 1;
                eax = (eax >> (0x10 & 31));
                fl_a = eax; fl_b = 0;
                eax = eax & 0xFF;
                fl_a = eax; fl_b = 0;
                eax = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x646530));
                ebx = ((edx >> 8) & 0xFF);
                eax = eax ^ self.m.r32(ebx.wrapping_mul(4).wrapping_add(0x646930));
                fl_a = eax; fl_b = 0;
                ebx = edx;
                edx = edx & 0xFF;
                fl_a = edx; fl_b = 0;
                fl_c = (ebx >> (24 - 1)) & 1;
                ebx = (ebx >> (0x18 & 31));
                fl_a = ebx; fl_b = 0;
                eax = eax ^ self.m.r32(ebx.wrapping_mul(4).wrapping_add(0x646130));
                fl_a = eax; fl_b = 0;
                eax = eax ^ self.m.r32(edx.wrapping_mul(4).wrapping_add(0x646D30));
                fl_a = eax; fl_b = 0;
                eax = eax ^ self.m.r32(ecx.wrapping_sub(8));
                fl_a = eax; fl_b = 0;
                edx = eax;
                fl_c = (edx >> (16 - 1)) & 1;
                edx = (edx >> (0x10 & 31));
                fl_a = edx; fl_b = 0;
                ebx = ((eax >> 8) & 0xFF);
                edx = edx & 0xFF;
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x646530));
                edx = edx ^ self.m.r32(ebx.wrapping_mul(4).wrapping_add(0x646930));
                fl_a = edx; fl_b = 0;
                ebx = eax;
                eax = eax & 0xFF;
                fl_a = eax; fl_b = 0;
                fl_c = (ebx >> (24 - 1)) & 1;
                ebx = (ebx >> (0x18 & 31));
                fl_a = ebx; fl_b = 0;
                edx = edx ^ self.m.r32(ebx.wrapping_mul(4).wrapping_add(0x646130));
                fl_a = edx; fl_b = 0;
                edx = edx ^ self.m.r32(eax.wrapping_mul(4).wrapping_add(0x646D30));
                fl_a = edx; fl_b = 0;
                edx = edx ^ self.m.r32(ecx.wrapping_sub(4));
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (16 - 1)) & 1;
                eax = (eax >> (0x10 & 31));
                fl_a = eax; fl_b = 0;
                eax = eax & 0xFF;
                fl_a = eax; fl_b = 0;
                eax = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x646530));
                ebx = ((edx >> 8) & 0xFF);
                eax = eax ^ self.m.r32(ebx.wrapping_mul(4).wrapping_add(0x646930));
                fl_a = eax; fl_b = 0;
                ebx = edx;
                fl_c = (ebx >> (24 - 1)) & 1;
                ebx = (ebx >> (0x18 & 31));
                fl_a = ebx; fl_b = 0;
                eax = eax ^ self.m.r32(ebx.wrapping_mul(4).wrapping_add(0x646130));
                fl_a = eax; fl_b = 0;
                edx = edx & 0xFF;
                fl_a = edx; fl_b = 0;
                eax = eax ^ self.m.r32(edx.wrapping_mul(4).wrapping_add(0x646D30));
                fl_a = eax; fl_b = 0;
                eax = eax ^ self.m.r32(ecx);
                fl_a = eax; fl_b = 0;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                edx = eax;
                fl_c = (edx >> (16 - 1)) & 1;
                edx = (edx >> (0x10 & 31));
                fl_a = edx; fl_b = 0;
                ebx = ((eax >> 8) & 0xFF);
                edx = edx & 0xFF;
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x646530));
                edx = edx ^ self.m.r32(ebx.wrapping_mul(4).wrapping_add(0x646930));
                fl_a = edx; fl_b = 0;
                ebx = eax;
                eax = eax & 0xFF;
                fl_a = eax; fl_b = 0;
                fl_c = (ebx >> (24 - 1)) & 1;
                ebx = (ebx >> (0x18 & 31));
                fl_a = ebx; fl_b = 0;
                edx = edx ^ self.m.r32(ebx.wrapping_mul(4).wrapping_add(0x646130));
                fl_a = edx; fl_b = 0;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                edx = edx ^ self.m.r32(eax.wrapping_mul(4).wrapping_add(0x646D30));
                fl_a = edx; fl_b = 0;
                fl_a = esi; fl_b = 0x20;
                esi = esi.wrapping_sub(0x20);
                edx = edx ^ self.m.r32(ecx.wrapping_sub(4));
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (16 - 1)) & 1;
                eax = (eax >> (0x10 & 31));
                fl_a = eax; fl_b = 0;
                eax = eax & 0xFF;
                fl_a = eax; fl_b = 0;
                eax = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x646530));
                ebx = ((edx >> 8) & 0xFF);
                eax = eax ^ self.m.r32(ebx.wrapping_mul(4).wrapping_add(0x646930));
                fl_a = eax; fl_b = 0;
                ebx = edx;
                fl_c = (ebx >> (24 - 1)) & 1;
                ebx = (ebx >> (0x18 & 31));
                fl_a = ebx; fl_b = 0;
                eax = eax ^ self.m.r32(ebx.wrapping_mul(4).wrapping_add(0x646130));
                fl_a = eax; fl_b = 0;
                edx = edx & 0xFF;
                fl_a = edx; fl_b = 0;
                eax = eax ^ self.m.r32(edx.wrapping_mul(4).wrapping_add(0x646D30));
                fl_a = eax; fl_b = 0;
                fl_a = edi; fl_b = 1;
                edi = edi.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x5AE332; continue; }
                pc = 0x5AE50C;
                continue;
            }
            0x5AE50C => {
                fl_a = esi; fl_b = 4;
                if fl_a < fl_b { pc = 0x5AE559; continue; }
                pc = 0x5AE511;
                continue;
            }
            0x5AE511 => {
                edx = esi;
                fl_c = (edx >> (2 - 1)) & 1;
                edx = (edx >> (2 & 31));
                fl_a = edx; fl_b = 0;
                pc = 0x5AE516;
                continue;
            }
            0x5AE516 => {
                eax = eax ^ self.m.r32(ecx);
                fl_a = eax; fl_b = 0;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                edi = eax;
                fl_c = (edi >> (16 - 1)) & 1;
                edi = (edi >> (0x10 & 31));
                fl_a = edi; fl_b = 0;
                edi = edi & 0xFF;
                fl_a = edi; fl_b = 0;
                edi = self.m.r32(edi.wrapping_mul(4).wrapping_add(0x646530));
                ebx = ((eax >> 8) & 0xFF);
                edi = edi ^ self.m.r32(ebx.wrapping_mul(4).wrapping_add(0x646930));
                fl_a = edi; fl_b = 0;
                ebx = eax;
                fl_c = (ebx >> (24 - 1)) & 1;
                ebx = (ebx >> (0x18 & 31));
                fl_a = ebx; fl_b = 0;
                edi = edi ^ self.m.r32(ebx.wrapping_mul(4).wrapping_add(0x646130));
                fl_a = edi; fl_b = 0;
                eax = eax & 0xFF;
                fl_a = eax; fl_b = 0;
                edi = edi ^ self.m.r32(eax.wrapping_mul(4).wrapping_add(0x646D30));
                fl_a = edi; fl_b = 0;
                fl_a = esi; fl_b = 4;
                esi = esi.wrapping_sub(4);
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                eax = edi;
                if fl_a != fl_b { pc = 0x5AE516; continue; }
                pc = 0x5AE559;
                continue;
            }
            0x5AE559 => {
                fl_a = esi & esi; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x5AE57D; continue; }
                pc = 0x5AE55F;
                continue;
            }
            0x5AE55F => {
                pc = 0x5AE560;
                continue;
            }
            0x5AE560 => {
                edx = (self.m.r8(ecx) as u32);
                edx = edx ^ eax;
                fl_a = edx; fl_b = 0;
                edx = edx & 0xFF;
                fl_a = edx; fl_b = 0;
                fl_c = (eax >> (8 - 1)) & 1;
                eax = (eax >> (8 & 31));
                fl_a = eax; fl_b = 0;
                eax = eax ^ self.m.r32(edx.wrapping_mul(4).wrapping_add(0x646130));
                fl_a = eax; fl_b = 0;
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = esi; fl_b = 1;
                esi = esi.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x5AE560; continue; }
                pc = 0x5AE57D;
                continue;
            }
            0x5AE57D => {
                eax = !eax;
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

    /// WA 0x5ae590 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ae590(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5AE590, 0);
        let mut pc = 0x5AE590u32;
        loop {
            match pc {
            0x5AE590 => {
                eax = self.m.r32(edi.wrapping_add(0x44));
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(edi.wrapping_add(0x4C));
                edx = eax.wrapping_add(esi.wrapping_mul(2));
                pc = 0x5AE5A0;
                continue;
            }
            0x5AE5A0 => {
                eax = (self.m.r16(edx.wrapping_sub(2)) as u32);
                fl_a = edx; fl_b = 2;
                edx = edx.wrapping_sub(2);
                fl_a = eax; fl_b = ecx;
                if fl_a < fl_b { pc = 0x5AE5AF; continue; }
                pc = 0x5AE5AB;
                continue;
            }
            0x5AE5AB => {
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                pc = 0x5AE5B1;
                continue;
            }
            0x5AE5AF => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5AE5B1;
                continue;
            }
            0x5AE5B1 => {
                fl_a = esi; fl_b = 1;
                esi = esi.wrapping_sub(1);
                self.m.w16(edx, ((eax & 0xFFFF)) as u16);
                if fl_a != fl_b { pc = 0x5AE5A0; continue; }
                pc = 0x5AE5B9;
                continue;
            }
            0x5AE5B9 => {
                edx = self.m.r32(edi.wrapping_add(0x40));
                esi = ecx;
                edx = edx.wrapping_add(ecx.wrapping_mul(2));
                pc = 0x5AE5C1;
                continue;
            }
            0x5AE5C1 => {
                eax = (self.m.r16(edx.wrapping_sub(2)) as u32);
                fl_a = edx; fl_b = 2;
                edx = edx.wrapping_sub(2);
                fl_a = eax; fl_b = ecx;
                if fl_a < fl_b { pc = 0x5AE5D0; continue; }
                pc = 0x5AE5CC;
                continue;
            }
            0x5AE5CC => {
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                pc = 0x5AE5D2;
                continue;
            }
            0x5AE5D0 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5AE5D2;
                continue;
            }
            0x5AE5D2 => {
                fl_a = esi; fl_b = 1;
                esi = esi.wrapping_sub(1);
                self.m.w16(edx, ((eax & 0xFFFF)) as u16);
                if fl_a != fl_b { pc = 0x5AE5C1; continue; }
                pc = 0x5AE5DA;
                continue;
            }
            0x5AE5DA => {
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

    /// WA 0x5ae5e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ae5e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5AE5E0, 0);
        let mut pc = 0x5AE5E0u32;
        loop {
            match pc {
            0x5AE5E0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x10));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi; fl_b = eax;
                ebp = 1;
                if fl_a != fl_b { pc = 0x5AE5FF; continue; }
                pc = 0x5AE5F4;
                continue;
            }
            0x5AE5F4 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0xFFFFFFFE;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5AE5FF => {
                fl_a = self.m.r32(esi.wrapping_add(0x20)); fl_b = eax;
                self.m.w32(esi.wrapping_add(0x18), (eax));
                if fl_a != fl_b { pc = 0x5AE611; continue; }
                pc = 0x5AE607;
                continue;
            }
            0x5AE607 => {
                self.m.w32(esi.wrapping_add(0x20), (0x5B0D50));
                self.m.w32(esi.wrapping_add(0x28), (eax));
                pc = 0x5AE611;
                continue;
            }
            0x5AE611 => {
                fl_a = self.m.r32(esi.wrapping_add(0x24)); fl_b = eax;
                if fl_a != fl_b { pc = 0x5AE61D; continue; }
                pc = 0x5AE616;
                continue;
            }
            0x5AE616 => {
                self.m.w32(esi.wrapping_add(0x24), (0x5B0D70));
                pc = 0x5AE61D;
                continue;
            }
            0x5AE61D => {
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 0xFFFFFFFF;
                if fl_a != fl_b { pc = 0x5AE62C; continue; }
                pc = 0x5AE624;
                continue;
            }
            0x5AE624 => {
                self.m.w32(esp.wrapping_add(0x10), (6));
                pc = 0x5AE62C;
                continue;
            }
            0x5AE62C => {
                fl_a = ebx; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5AE636; continue; }
                pc = 0x5AE630;
                continue;
            }
            0x5AE630 => {
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = 0; fl_b = ebx;
                ebx = 0u32.wrapping_sub(ebx);
                pc = 0x5AE643;
                continue;
            }
            0x5AE636 => {
                fl_a = ebx; fl_b = 0xF;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5AE643; continue; }
                pc = 0x5AE63B;
                continue;
            }
            0x5AE63B => {
                ebp = 2;
                fl_a = ebx; fl_b = 0x10;
                ebx = ebx.wrapping_sub(0x10);
                pc = 0x5AE643;
                continue;
            }
            0x5AE643 => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 8;
                if fl_a > fl_b { pc = 0x5AE5F4; continue; }
                pc = 0x5AE64F;
                continue;
            }
            0x5AE64F => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 8;
                if fl_a != fl_b { pc = 0x5AE5F4; continue; }
                pc = 0x5AE656;
                continue;
            }
            0x5AE656 => {
                ecx = ebx.wrapping_sub(8);
                fl_a = ecx; fl_b = 7;
                if fl_a > fl_b { pc = 0x5AE5F4; continue; }
                pc = 0x5AE65E;
                continue;
            }
            0x5AE65E => {
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 9;
                if fl_a > fl_b { pc = 0x5AE5F4; continue; }
                pc = 0x5AE665;
                continue;
            }
            0x5AE665 => {
                fl_a = self.m.r32(esp.wrapping_add(0x20)); fl_b = 4;
                if fl_a > fl_b { pc = 0x5AE5F4; continue; }
                pc = 0x5AE66C;
                continue;
            }
            0x5AE66C => {
                fl_a = ebx; fl_b = 8;
                if fl_a != fl_b { pc = 0x5AE67D; continue; }
                pc = 0x5AE671;
                continue;
            }
            0x5AE671 => {
                fl_a = ebp; fl_b = 1;
                if fl_a != fl_b { pc = 0x5AE5F4; continue; }
                pc = 0x5AE67A;
                continue;
            }
            0x5AE67A => {
                ebx = ebp.wrapping_add(8);
                pc = 0x5AE67D;
                continue;
            }
            0x5AE67D => {
                edx = self.m.r32(esi.wrapping_add(0x28));
                eax = self.m.r32(esi.wrapping_add(0x20));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x16C4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AE68E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5AE68E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AE5E0, 0x5AE68E);
                edi = eax;
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x5AE7BF; continue; }
                pc = 0x5AE698;
                continue;
            }
            0x5AE698 => {
                self.m.w32(esi.wrapping_add(0x1C), (edi));
                self.m.w32(edi.wrapping_add(0x18), (ebp));
                ecx = ebx;
                ebp = 1;
                ebp = ebp.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = ebp; fl_b = 0;
                self.m.w32(edi.wrapping_add(0x30), (ebx));
                ebx = self.m.r32(esp.wrapping_add(0x20));
                eax = 1;
                ecx = ebp.wrapping_sub(1);
                self.m.w32(edi.wrapping_add(0x34), (ecx));
                ecx = ebx.wrapping_add(7);
                eax = eax.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = eax; fl_b = 0;
                self.m.w32(edi.wrapping_add(0x50), (ecx));
                let addo = 2;
                ecx = ecx.wrapping_add(2);
                fl_a = ecx; fl_b = addo;
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(0x4C), (eax));
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                self.m.w32(edi.wrapping_add(0x54), (eax));
                eax = 0xAAAAAAAB;
                { let p = (eax as u64) * (ecx as u64); eax = p as u32; edx = (p >> 32) as u32; fl_a = (edx != 0) as u32; fl_b = 0; }
                fl_c = (edx >> (1 - 1)) & 1;
                edx = (edx >> (1 & 31));
                fl_a = edx; fl_b = 0;
                self.m.w32(edi, (esi));
                self.m.w32(edi.wrapping_add(4), (0x2A));
                self.m.w32(edi.wrapping_add(0x1C), (0));
                self.m.w32(edi.wrapping_add(0x2C), (ebp));
                self.m.w32(edi.wrapping_add(0x58), (edx));
                edx = self.m.r32(esi.wrapping_add(0x28));
                eax = self.m.r32(esi.wrapping_add(0x20));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AE6F8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5AE6F8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AE5E0, 0x5AE6F8);
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(0x38), (eax));
                edx = self.m.r32(esi.wrapping_add(0x28));
                eax = self.m.r32(esi.wrapping_add(0x20));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AE70A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5AE70A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AE5E0, 0x5AE70A);
                ecx = self.m.r32(edi.wrapping_add(0x4C));
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(0x40), (eax));
                edx = self.m.r32(esi.wrapping_add(0x28));
                eax = self.m.r32(esi.wrapping_add(0x20));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AE71C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5AE71C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AE5E0, 0x5AE71C);
                self.m.w32(edi.wrapping_add(0x44), (eax));
                ecx = ebx.wrapping_add(6);
                eax = 1;
                eax = eax.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = eax; fl_b = 0;
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(0x16C0), (0));
                self.m.w32(edi.wrapping_add(0x169C), (eax));
                ecx = self.m.r32(esi.wrapping_add(0x28));
                edx = self.m.r32(esi.wrapping_add(0x20));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AE745);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5AE745); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AE5E0, 0x5AE745);
                fl_a = self.m.r32(edi.wrapping_add(0x38)); fl_b = 0;
                ecx = self.m.r32(edi.wrapping_add(0x169C));
                edx = ecx.wrapping_mul(4);
                self.m.w32(edi.wrapping_add(8), (eax));
                self.m.w32(edi.wrapping_add(0xC), (edx));
                if fl_a == fl_b { pc = 0x5AE7AC; continue; }
                pc = 0x5AE75E;
                continue;
            }
            0x5AE75E => {
                fl_a = self.m.r32(edi.wrapping_add(0x40)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5AE7AC; continue; }
                pc = 0x5AE764;
                continue;
            }
            0x5AE764 => {
                fl_a = self.m.r32(edi.wrapping_add(0x44)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5AE7AC; continue; }
                pc = 0x5AE76A;
                continue;
            }
            0x5AE76A => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5AE7AC; continue; }
                pc = 0x5AE76E;
                continue;
            }
            0x5AE76E => {
                edx = ecx;
                fl_c = (edx >> (1 - 1)) & 1;
                edx = (edx >> (1 & 31));
                fl_a = edx; fl_b = 0;
                edx = eax.wrapping_add(edx.wrapping_mul(2));
                eax = eax.wrapping_add(ecx.wrapping_mul(2));
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                ecx = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(edi.wrapping_add(0x16A4), (edx));
                edx = self.m.r32(esp.wrapping_add(0x24));
                self.m.w32(edi.wrapping_add(0x1698), (eax));
                eax = esi;
                self.m.w32(edi.wrapping_add(0x84), (ecx));
                self.m.w32(edi.wrapping_add(0x88), (edx));
                self.m.w8(edi.wrapping_add(0x24), (8) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AE7A5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ae8a0(&mut r) { self.gen_bt.push(0x5AE7A5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AE5E0, 0x5AE7A5);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5AE7AC => {
                self.m.w32(edi.wrapping_add(4), (0x29A));
                self.m.w32(esi.wrapping_add(0x18), (0x679640));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AE7BF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5af120(&mut r) { self.gen_bt.push(0x5AE7BF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AE5E0, 0x5AE7BF);
                pc = 0x5AE7BF;
                continue;
            }
            0x5AE7BF => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0xFFFFFFFC;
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

    /// WA 0x5ae7d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ae7d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5AE7D0, 0);
        let mut pc = 0x5AE7D0u32;
        loop {
            match pc {
            0x5AE7D0 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5AE81B; continue; }
                pc = 0x5AE7D4;
                continue;
            }
            0x5AE7D4 => {
                fl_a = self.m.r32(eax.wrapping_add(0x20)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5AE81B; continue; }
                pc = 0x5AE7DA;
                continue;
            }
            0x5AE7DA => {
                fl_a = self.m.r32(eax.wrapping_add(0x24)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5AE81B; continue; }
                pc = 0x5AE7E0;
                continue;
            }
            0x5AE7E0 => {
                ecx = self.m.r32(eax.wrapping_add(0x1C));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5AE81B; continue; }
                pc = 0x5AE7E7;
                continue;
            }
            0x5AE7E7 => {
                fl_a = self.m.r32(ecx); fl_b = eax;
                if fl_a != fl_b { pc = 0x5AE81B; continue; }
                pc = 0x5AE7EB;
                continue;
            }
            0x5AE7EB => {
                eax = self.m.r32(ecx.wrapping_add(4));
                fl_a = eax; fl_b = 0x2A;
                if fl_a == fl_b { pc = 0x5AE818; continue; }
                pc = 0x5AE7F3;
                continue;
            }
            0x5AE7F3 => {
                fl_a = eax; fl_b = 0x39;
                if fl_a == fl_b { pc = 0x5AE818; continue; }
                pc = 0x5AE7F8;
                continue;
            }
            0x5AE7F8 => {
                fl_a = eax; fl_b = 0x45;
                if fl_a == fl_b { pc = 0x5AE818; continue; }
                pc = 0x5AE7FD;
                continue;
            }
            0x5AE7FD => {
                fl_a = eax; fl_b = 0x49;
                if fl_a == fl_b { pc = 0x5AE818; continue; }
                pc = 0x5AE802;
                continue;
            }
            0x5AE802 => {
                fl_a = eax; fl_b = 0x5B;
                if fl_a == fl_b { pc = 0x5AE818; continue; }
                pc = 0x5AE807;
                continue;
            }
            0x5AE807 => {
                fl_a = eax; fl_b = 0x67;
                if fl_a == fl_b { pc = 0x5AE818; continue; }
                pc = 0x5AE80C;
                continue;
            }
            0x5AE80C => {
                fl_a = eax; fl_b = 0x71;
                if fl_a == fl_b { pc = 0x5AE818; continue; }
                pc = 0x5AE811;
                continue;
            }
            0x5AE811 => {
                fl_a = eax; fl_b = 0x29A;
                if fl_a != fl_b { pc = 0x5AE81B; continue; }
                pc = 0x5AE818;
                continue;
            }
            0x5AE818 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5AE81B => {
                eax = 1;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5ae830 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ae830(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5AE830, 0);
        let mut pc = 0x5AE830u32;
        loop {
            match pc {
            0x5AE830 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AE837);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ae7d0(&mut r) { self.gen_bt.push(0x5AE837); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AE830, 0x5AE837);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5AE841; continue; }
                pc = 0x5AE83B;
                continue;
            }
            0x5AE83B => {
                eax = 0xFFFFFFFE;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5AE841 => {
                edx = self.m.r32(esi.wrapping_add(0x1C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x14), (edi));
                self.m.w32(esi.wrapping_add(8), (edi));
                self.m.w32(esi.wrapping_add(0x18), (edi));
                self.m.w32(esi.wrapping_add(0x2C), (2));
                eax = self.m.r32(edx.wrapping_add(8));
                self.m.w32(edx.wrapping_add(0x10), (eax));
                eax = self.m.r32(edx.wrapping_add(0x18));
                fl_a = eax; fl_b = edi;
                self.m.w32(edx.wrapping_add(0x14), (edi));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5AE86C; continue; }
                pc = 0x5AE867;
                continue;
            }
            0x5AE867 => {
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                self.m.w32(edx.wrapping_add(0x18), (eax));
                pc = 0x5AE86C;
                continue;
            }
            0x5AE86C => {
                ecx = self.m.r32(edx.wrapping_add(0x18));
                fl_a = ecx; fl_b = 2;
                if fl_a != fl_b { pc = 0x5AE879; continue; }
                pc = 0x5AE874;
                continue;
            }
            0x5AE874 => {
                eax = ecx.wrapping_add(0x37);
                pc = 0x5AE885;
                continue;
            }
            0x5AE879 => {
                eax = ecx;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                eax = eax & 0xFFFFFFB9;
                fl_a = eax; fl_b = 0;
                let addo = 0x71;
                eax = eax.wrapping_add(0x71);
                fl_a = eax; fl_b = addo;
                pc = 0x5AE885;
                continue;
            }
            0x5AE885 => {
                self.m.w32(edx.wrapping_add(4), (eax));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = 2;
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                self.m.w32(esi.wrapping_add(0x30), (eax));
                self.m.w32(edx.wrapping_add(0x28), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AE89B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b11f0(&mut r) { self.gen_bt.push(0x5AE89B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AE830, 0x5AE89B);
                eax = 0;
                fl_a = 0; fl_b = 0;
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

    /// WA 0x5ae8a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ae8a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5AE8A0, 0);
        let mut pc = 0x5AE8A0u32;
        loop {
            match pc {
            0x5AE8A0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AE8A9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ae830(&mut r) { self.gen_bt.push(0x5AE8A9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AE8A0, 0x5AE8A9);
                edi = eax;
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x5AE8B9; continue; }
                pc = 0x5AE8AF;
                continue;
            }
            0x5AE8AF => {
                esi = self.m.r32(esi.wrapping_add(0x1C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AE8B7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5af240(&mut r) { self.gen_bt.push(0x5AE8B7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AE8A0, 0x5AE8B7);
                eax = edi;
                pc = 0x5AE8B9;
                continue;
            }
            0x5AE8B9 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x5ae8c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ae8c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5AE8C0, 0);
        let mut pc = 0x5AE8C0u32;
        loop {
            match pc {
            0x5AE8C0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(eax.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(eax.wrapping_add(0x14));
                edx = ecx;
                fl_c = (edx >> (8 - 1)) & 1;
                edx = (edx >> (8 & 31));
                fl_a = edx; fl_b = 0;
                self.m.w8(esi.wrapping_add(edi.wrapping_mul(1)), ((edx & 0xFF)) as u8);
                edi = self.m.r32(eax.wrapping_add(8));
                esi = 1;
                let addo = esi;
                { let v = (self.m.r32(eax.wrapping_add(0x14)).wrapping_add(esi)); self.m.w32(eax.wrapping_add(0x14), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = addo;
                edx = self.m.r32(eax.wrapping_add(0x14));
                self.m.w8(edx.wrapping_add(edi.wrapping_mul(1)), ((ecx & 0xFF)) as u8);
                let addo = esi;
                { let v = (self.m.r32(eax.wrapping_add(0x14)).wrapping_add(esi)); self.m.w32(eax.wrapping_add(0x14), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x5ae8f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ae8f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5AE8F0, 0);
        let mut pc = 0x5AE8F0u32;
        loop {
            match pc {
            0x5AE8F0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(edi.wrapping_add(0x1C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AE8FC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b28e0(&mut r) { self.gen_bt.push(0x5AE8FC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AE8F0, 0x5AE8FC);
                esi = self.m.r32(ebx.wrapping_add(0x14));
                eax = self.m.r32(edi.wrapping_add(0x10));
                fl_a = esi; fl_b = eax;
                if fl_a <= fl_b { pc = 0x5AE908; continue; }
                pc = 0x5AE906;
                continue;
            }
            0x5AE906 => {
                esi = eax;
                pc = 0x5AE908;
                continue;
            }
            0x5AE908 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5AE934; continue; }
                pc = 0x5AE90C;
                continue;
            }
            0x5AE90C => {
                eax = self.m.r32(ebx.wrapping_add(0x10));
                ecx = self.m.r32(edi.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AE91A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5AE91A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AE8F0, 0x5AE91A);
                let addo = esi;
                { let v = (self.m.r32(edi.wrapping_add(0xC)).wrapping_add(esi)); self.m.w32(edi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(edi.wrapping_add(0xC)); fl_b = addo;
                let addo = esi;
                { let v = (self.m.r32(ebx.wrapping_add(0x10)).wrapping_add(esi)); self.m.w32(ebx.wrapping_add(0x10), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x10)); fl_b = addo;
                let addo = esi;
                { let v = (self.m.r32(edi.wrapping_add(0x14)).wrapping_add(esi)); self.m.w32(edi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(edi.wrapping_add(0x14)); fl_b = addo;
                fl_a = self.m.r32(edi.wrapping_add(0x10)); fl_b = esi;
                { let v = (self.m.r32(edi.wrapping_add(0x10)).wrapping_sub(esi)); self.m.w32(edi.wrapping_add(0x10), v); }
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = self.m.r32(ebx.wrapping_add(0x14)); fl_b = esi;
                { let v = (self.m.r32(ebx.wrapping_add(0x14)).wrapping_sub(esi)); self.m.w32(ebx.wrapping_add(0x14), v); }
                if fl_a != fl_b { pc = 0x5AE934; continue; }
                pc = 0x5AE92E;
                continue;
            }
            0x5AE92E => {
                edx = self.m.r32(ebx.wrapping_add(8));
                self.m.w32(ebx.wrapping_add(0x10), (edx));
                pc = 0x5AE934;
                continue;
            }
            0x5AE934 => {
                esi = self.m.r32(esp);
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

    /// WA 0x5ae940 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ae940(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5AE940, 0);
        let mut pc = 0x5AE940u32;
        loop {
            match pc {
            0x5AE940 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0xC));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AE94E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ae7d0(&mut r) { self.gen_bt.push(0x5AE94E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AE940, 0x5AE94E);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5AF111; continue; }
                pc = 0x5AE956;
                continue;
            }
            0x5AE956 => {
                fl_a = self.m.r32(edi.wrapping_add(0xC)); fl_b = eax;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(edi.wrapping_add(0x1C));
                if fl_a == fl_b { pc = 0x5AF0FE; continue; }
                pc = 0x5AE963;
                continue;
            }
            0x5AE963 => {
                fl_a = self.m.r32(edi.wrapping_add(4)); fl_b = eax;
                if fl_a == fl_b { pc = 0x5AE970; continue; }
                pc = 0x5AE968;
                continue;
            }
            0x5AE968 => {
                fl_a = self.m.r32(edi); fl_b = eax;
                if fl_a == fl_b { pc = 0x5AF0FE; continue; }
                pc = 0x5AE970;
                continue;
            }
            0x5AE970 => {
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = 0x29A;
                if fl_a != fl_b { pc = 0x5AE982; continue; }
                pc = 0x5AE979;
                continue;
            }
            0x5AE979 => {
                fl_a = ebx; fl_b = 4;
                if fl_a != fl_b { pc = 0x5AF0FE; continue; }
                pc = 0x5AE982;
                continue;
            }
            0x5AE982 => {
                fl_a = self.m.r32(edi.wrapping_add(0x10)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5AE9E4; continue; }
                pc = 0x5AE988;
                continue;
            }
            0x5AE988 => {
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = 0;
                eax = self.m.r32(esi.wrapping_add(0x28));
                self.m.w32(esi.wrapping_add(0x28), (ebx));
                if fl_a == fl_b { pc = 0x5AE9AF; continue; }
                pc = 0x5AE994;
                continue;
            }
            0x5AE994 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AE999);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ae8f0(&mut r) { self.gen_bt.push(0x5AE999); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AE940, 0x5AE999);
                fl_a = self.m.r32(edi.wrapping_add(0x10)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5AE9D4; continue; }
                pc = 0x5AE99F;
                continue;
            }
            0x5AE99F => {
                self.m.w32(esi.wrapping_add(0x28), (0xFFFFFFFF));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5AE9AF => {
                fl_a = self.m.r32(edi.wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5AE9D4; continue; }
                pc = 0x5AE9B5;
                continue;
            }
            0x5AE9B5 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = 4;
                ecx = (ecx & !0xFF) | ((((fl_a as i32) <= (fl_b as i32)) as u32) & 0xFF);
                edx = eax.wrapping_add(eax.wrapping_mul(1));
                eax = ebx.wrapping_add(ebx.wrapping_mul(1));
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                ecx = ecx & 9;
                fl_a = ecx; fl_b = 0;
                fl_a = edx; fl_b = ecx;
                edx = edx.wrapping_sub(ecx);
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5AE9D4; continue; }
                pc = 0x5AE9CF;
                continue;
            }
            0x5AE9CF => {
                fl_a = ebx; fl_b = 4;
                if fl_a != fl_b { pc = 0x5AE9E4; continue; }
                pc = 0x5AE9D4;
                continue;
            }
            0x5AE9D4 => {
                eax = self.m.r32(esi.wrapping_add(4));
                fl_a = eax; fl_b = 0x29A;
                if fl_a != fl_b { pc = 0x5AE9F7; continue; }
                pc = 0x5AE9DE;
                continue;
            }
            0x5AE9DE => {
                fl_a = self.m.r32(edi.wrapping_add(4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5AE9F7; continue; }
                pc = 0x5AE9E4;
                continue;
            }
            0x5AE9E4 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(edi.wrapping_add(0x18), (0x679630));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0xFFFFFFFB;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5AE9F7 => {
                fl_a = eax; fl_b = 0x2A;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = 1;
                if fl_a != fl_b { pc = 0x5AEAA2; continue; }
                pc = 0x5AEA06;
                continue;
            }
            0x5AEA06 => {
                ecx = self.m.r32(esi.wrapping_add(0x30));
                fl_a = ecx; fl_b = 8;
                ecx = ecx.wrapping_sub(8);
                fl_c = ((ecx as u64) >> (32 - 12)) as u32 & 1;
                ecx = ecx.wrapping_shl(0xC & 31);
                fl_a = ecx; fl_b = 0;
                let addo = 0x800;
                ecx = ecx.wrapping_add(0x800);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(0x88)); fl_b = 2;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5AEA41; continue; }
                pc = 0x5AEA1E;
                continue;
            }
            0x5AEA1E => {
                eax = self.m.r32(esi.wrapping_add(0x84));
                fl_a = eax; fl_b = 2;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5AEA41; continue; }
                pc = 0x5AEA29;
                continue;
            }
            0x5AEA29 => {
                fl_a = eax; fl_b = 6;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5AEA32; continue; }
                pc = 0x5AEA2E;
                continue;
            }
            0x5AEA2E => {
                eax = ebp;
                pc = 0x5AEA43;
                continue;
            }
            0x5AEA32 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = 6;
                edx = (edx & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                let addo = 2;
                edx = edx.wrapping_add(2);
                fl_a = edx; fl_b = addo;
                eax = edx;
                pc = 0x5AEA43;
                continue;
            }
            0x5AEA41 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5AEA43;
                continue;
            }
            0x5AEA43 => {
                fl_c = ((eax as u64) >> (32 - 6)) as u32 & 1;
                eax = eax.wrapping_shl(6 & 31);
                fl_a = eax; fl_b = 0;
                ecx = ecx | eax;
                fl_a = ecx; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x6C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5AEA51; continue; }
                pc = 0x5AEA4E;
                continue;
            }
            0x5AEA4E => {
                ecx = ecx | 0x20;
                fl_a = ecx; fl_b = 0;
                pc = 0x5AEA51;
                continue;
            }
            0x5AEA51 => {
                eax = 0x8421085;
                { let p = (eax as u64) * (ecx as u64); eax = p as u32; edx = (p >> 32) as u32; fl_a = (edx != 0) as u32; fl_b = 0; }
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                fl_c = (ecx >> (1 - 1)) & 1;
                ecx = (ecx >> (1 & 31));
                fl_a = ecx; fl_b = 0;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                fl_c = (ecx >> (4 - 1)) & 1;
                ecx = (ecx >> (4 & 31));
                fl_a = ecx; fl_b = 0;
                let addo = ebp;
                ecx = ecx.wrapping_add(ebp);
                fl_a = ecx; fl_b = addo;
                eax = ecx;
                fl_c = ((ecx as u64) >> (32 - 5)) as u32 & 1;
                ecx = ecx.wrapping_shl(5 & 31);
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AEA71);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ae8c0(&mut r) { self.gen_bt.push(0x5AEA71); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AE940, 0x5AEA71);
                fl_a = self.m.r32(esi.wrapping_add(0x6C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5AEA89; continue; }
                pc = 0x5AEA77;
                continue;
            }
            0x5AEA77 => {
                ecx = (self.m.r16(edi.wrapping_add(0x32)) as u32);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AEA80);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ae8c0(&mut r) { self.gen_bt.push(0x5AEA80); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AE940, 0x5AEA80);
                ecx = (self.m.r16(edi.wrapping_add(0x30)) as u32);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AEA89);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ae8c0(&mut r) { self.gen_bt.push(0x5AEA89); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AE940, 0x5AEA89);
                pc = 0x5AEA89;
                continue;
            }
            0x5AEA89 => {
                self.m.w32(edi.wrapping_add(0x30), (ebp));
                self.m.w32(esi.wrapping_add(4), (0x71));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AEA98);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ae8f0(&mut r) { self.gen_bt.push(0x5AEA98); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AE940, 0x5AEA98);
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5AEB7D; continue; }
                pc = 0x5AEAA2;
                continue;
            }
            0x5AEAA2 => {
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = 0x39;
                if fl_a != fl_b { pc = 0x5AECB8; continue; }
                pc = 0x5AEAAC;
                continue;
            }
            0x5AEAAC => {
                self.m.w32(edi.wrapping_add(0x30), (0));
                eax = self.m.r32(esi.wrapping_add(0x14));
                ecx = self.m.r32(esi.wrapping_add(8));
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)), (0x1F) as u8);
                let addo = ebp;
                { let v = (self.m.r32(esi.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x14));
                edx = self.m.r32(esi.wrapping_add(8));
                self.m.w8(eax.wrapping_add(edx.wrapping_mul(1)), (0x8B) as u8);
                let addo = ebp;
                { let v = (self.m.r32(esi.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x14));
                ecx = self.m.r32(esi.wrapping_add(8));
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)), (8) as u8);
                let addo = ebp;
                { let v = (self.m.r32(esi.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x1C));
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esi.wrapping_add(0x14));
                if fl_a != 0 { pc = 0x5AEB8E; continue; }
                pc = 0x5AEAE8;
                continue;
            }
            0x5AEAE8 => {
                edx = self.m.r32(esi.wrapping_add(8));
                self.m.w8(ecx.wrapping_add(edx.wrapping_mul(1)), ((eax & 0xFF)) as u8);
                let addo = ebp;
                { let v = (self.m.r32(esi.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x14));
                ecx = self.m.r32(esi.wrapping_add(8));
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)), (0) as u8);
                let addo = ebp;
                { let v = (self.m.r32(esi.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x14));
                edx = self.m.r32(esi.wrapping_add(8));
                self.m.w8(eax.wrapping_add(edx.wrapping_mul(1)), (0) as u8);
                let addo = ebp;
                { let v = (self.m.r32(esi.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x14));
                ecx = self.m.r32(esi.wrapping_add(8));
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)), (0) as u8);
                let addo = ebp;
                { let v = (self.m.r32(esi.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x14));
                edx = self.m.r32(esi.wrapping_add(8));
                self.m.w8(eax.wrapping_add(edx.wrapping_mul(1)), (0) as u8);
                let addo = ebp;
                { let v = (self.m.r32(esi.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x84));
                fl_a = eax; fl_b = 9;
                ecx = self.m.r32(esi.wrapping_add(0x14));
                if fl_a != fl_b { pc = 0x5AEB3A; continue; }
                pc = 0x5AEB33;
                continue;
            }
            0x5AEB33 => {
                eax = 2;
                pc = 0x5AEB51;
                continue;
            }
            0x5AEB3A => {
                fl_a = self.m.r32(esi.wrapping_add(0x88)); fl_b = 2;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5AEB4C; continue; }
                pc = 0x5AEB43;
                continue;
            }
            0x5AEB43 => {
                fl_a = eax; fl_b = 2;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5AEB4C; continue; }
                pc = 0x5AEB48;
                continue;
            }
            0x5AEB48 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5AEB51;
                continue;
            }
            0x5AEB4C => {
                eax = 4;
                pc = 0x5AEB51;
                continue;
            }
            0x5AEB51 => {
                edx = self.m.r32(esi.wrapping_add(8));
                self.m.w8(ecx.wrapping_add(edx.wrapping_mul(1)), ((eax & 0xFF)) as u8);
                let addo = ebp;
                { let v = (self.m.r32(esi.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x14));
                ecx = self.m.r32(esi.wrapping_add(8));
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)), (0xA) as u8);
                let addo = ebp;
                { let v = (self.m.r32(esi.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = addo;
                self.m.w32(esi.wrapping_add(4), (0x71));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AEB73);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ae8f0(&mut r) { self.gen_bt.push(0x5AEB73); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AE940, 0x5AEB73);
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5AECB8; continue; }
                pc = 0x5AEB7D;
                continue;
            }
            0x5AEB7D => {
                self.m.w32(esi.wrapping_add(0x28), (0xFFFFFFFF));
                pc = 0x5AEB84;
                continue;
            }
            0x5AEB84 => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5AEB8E => {
                edx = self.m.r32(eax.wrapping_add(0x24));
                ebx = self.m.r32(eax.wrapping_add(0x2C));
                fl_a = 0; fl_b = edx;
                edx = 0u32.wrapping_sub(edx);
                edx = (edx & !0xFF) | ((if fl_a < fl_b { 0xFFFF_FFFF } else { 0 }) & 0xFF);
                edx = edx & 0x10;
                fl_a = edx; fl_b = 0;
                fl_a = 0; fl_b = ebx;
                ebx = 0u32.wrapping_sub(ebx);
                ebx = (ebx & !0xFF) | ((if fl_a < fl_b { 0xFFFF_FFFF } else { 0 }) & 0xFF);
                ebx = ebx & 2;
                fl_a = ebx; fl_b = 0;
                let addo = (((ebx & 0xFF)) & 0xFF);
                edx = (edx & !0xFF) | (((edx & 0xFF).wrapping_add((ebx & 0xFF))) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = addo;
                ebx = self.m.r32(eax.wrapping_add(0x1C));
                fl_a = 0; fl_b = ebx;
                ebx = 0u32.wrapping_sub(ebx);
                ebx = (ebx & !0xFF) | ((if fl_a < fl_b { 0xFFFF_FFFF } else { 0 }) & 0xFF);
                ebx = ebx & 8;
                fl_a = ebx; fl_b = 0;
                let addo = (((ebx & 0xFF)) & 0xFF);
                edx = (edx & !0xFF) | (((edx & 0xFF).wrapping_add((ebx & 0xFF))) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = addo;
                ebx = self.m.r32(eax.wrapping_add(0x10));
                fl_a = 0; fl_b = ebx;
                ebx = 0u32.wrapping_sub(ebx);
                ebx = (ebx & !0xFF) | ((if fl_a < fl_b { 0xFFFF_FFFF } else { 0 }) & 0xFF);
                ebx = ebx & 4;
                fl_a = ebx; fl_b = 0;
                let addo = (((ebx & 0xFF)) & 0xFF);
                edx = (edx & !0xFF) | (((edx & 0xFF).wrapping_add((ebx & 0xFF))) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = addo;
                fl_a = self.m.r32(eax); fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                let addo = (((eax & 0xFF)) & 0xFF);
                edx = (edx & !0xFF) | (((edx & 0xFF).wrapping_add((eax & 0xFF))) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(8));
                self.m.w8(ecx.wrapping_add(eax.wrapping_mul(1)), ((edx & 0xFF)) as u8);
                let addo = ebp;
                { let v = (self.m.r32(esi.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x14));
                ecx = self.m.r32(esi.wrapping_add(0x1C));
                ecx = (self.m.r8(ecx.wrapping_add(4)) as u32);
                edx = self.m.r32(esi.wrapping_add(8));
                self.m.w8(eax.wrapping_add(edx.wrapping_mul(1)), ((ecx & 0xFF)) as u8);
                let addo = ebp;
                { let v = (self.m.r32(esi.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = addo;
                edx = self.m.r32(esi.wrapping_add(0x1C));
                edx = (self.m.r8(edx.wrapping_add(5)) as u32);
                eax = self.m.r32(esi.wrapping_add(0x14));
                ecx = self.m.r32(esi.wrapping_add(8));
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)), ((edx & 0xFF)) as u8);
                let addo = ebp;
                { let v = (self.m.r32(esi.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = addo;
                ecx = self.m.r32(esi.wrapping_add(0x1C));
                ecx = (self.m.r8(ecx.wrapping_add(6)) as u32);
                eax = self.m.r32(esi.wrapping_add(0x14));
                edx = self.m.r32(esi.wrapping_add(8));
                self.m.w8(eax.wrapping_add(edx.wrapping_mul(1)), ((ecx & 0xFF)) as u8);
                let addo = ebp;
                { let v = (self.m.r32(esi.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = addo;
                edx = self.m.r32(esi.wrapping_add(0x1C));
                edx = (self.m.r8(edx.wrapping_add(7)) as u32);
                eax = self.m.r32(esi.wrapping_add(0x14));
                ecx = self.m.r32(esi.wrapping_add(8));
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)), ((edx & 0xFF)) as u8);
                let addo = ebp;
                { let v = (self.m.r32(esi.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x84));
                fl_a = eax; fl_b = 9;
                ecx = self.m.r32(esi.wrapping_add(0x14));
                if fl_a != fl_b { pc = 0x5AEC2E; continue; }
                pc = 0x5AEC27;
                continue;
            }
            0x5AEC27 => {
                eax = 2;
                pc = 0x5AEC45;
                continue;
            }
            0x5AEC2E => {
                fl_a = self.m.r32(esi.wrapping_add(0x88)); fl_b = 2;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5AEC40; continue; }
                pc = 0x5AEC37;
                continue;
            }
            0x5AEC37 => {
                fl_a = eax; fl_b = 2;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5AEC40; continue; }
                pc = 0x5AEC3C;
                continue;
            }
            0x5AEC3C => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5AEC45;
                continue;
            }
            0x5AEC40 => {
                eax = 4;
                pc = 0x5AEC45;
                continue;
            }
            0x5AEC45 => {
                edx = self.m.r32(esi.wrapping_add(8));
                self.m.w8(ecx.wrapping_add(edx.wrapping_mul(1)), ((eax & 0xFF)) as u8);
                let addo = ebp;
                { let v = (self.m.r32(esi.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = addo;
                ecx = self.m.r32(esi.wrapping_add(0x1C));
                eax = self.m.r32(esi.wrapping_add(0x14));
                ecx = (ecx & !0xFF) | (((self.m.r8(ecx.wrapping_add(0xC)) as u32)) & 0xFF);
                edx = self.m.r32(esi.wrapping_add(8));
                self.m.w8(eax.wrapping_add(edx.wrapping_mul(1)), ((ecx & 0xFF)) as u8);
                let addo = ebp;
                { let v = (self.m.r32(esi.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x1C));
                fl_a = self.m.r32(eax.wrapping_add(0x10)); fl_b = 0;
                ecx = self.m.r32(esi.wrapping_add(0x14));
                if fl_a == fl_b { pc = 0x5AEC8D; continue; }
                pc = 0x5AEC6C;
                continue;
            }
            0x5AEC6C => {
                eax = (eax & !0xFF) | (((self.m.r8(eax.wrapping_add(0x14)) as u32)) & 0xFF);
                edx = self.m.r32(esi.wrapping_add(8));
                self.m.w8(ecx.wrapping_add(edx.wrapping_mul(1)), ((eax & 0xFF)) as u8);
                let addo = ebp;
                { let v = (self.m.r32(esi.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = addo;
                ecx = self.m.r32(esi.wrapping_add(0x1C));
                ecx = (ecx & !0xFF) | (((self.m.r8(ecx.wrapping_add(0x15)) as u32)) & 0xFF);
                eax = self.m.r32(esi.wrapping_add(0x14));
                edx = self.m.r32(esi.wrapping_add(8));
                self.m.w8(eax.wrapping_add(edx.wrapping_mul(1)), ((ecx & 0xFF)) as u8);
                let addo = ebp;
                { let v = (self.m.r32(esi.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = addo;
                ecx = self.m.r32(esi.wrapping_add(0x14));
                pc = 0x5AEC8D;
                continue;
            }
            0x5AEC8D => {
                edx = self.m.r32(esi.wrapping_add(0x1C));
                fl_a = self.m.r32(edx.wrapping_add(0x2C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5AECA6; continue; }
                pc = 0x5AEC96;
                continue;
            }
            0x5AEC96 => {
                eax = self.m.r32(edi.wrapping_add(0x30));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AECA3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ae2d0(&mut r) { self.gen_bt.push(0x5AECA3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AE940, 0x5AECA3);
                self.m.w32(edi.wrapping_add(0x30), (eax));
                pc = 0x5AECA6;
                continue;
            }
            0x5AECA6 => {
                ebx = self.m.r32(esp.wrapping_add(0x18));
                self.m.w32(esi.wrapping_add(0x20), (0));
                self.m.w32(esi.wrapping_add(4), (0x45));
                pc = 0x5AECB8;
                continue;
            }
            0x5AECB8 => {
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = 0x45;
                if fl_a != fl_b { pc = 0x5AEDB4; continue; }
                pc = 0x5AECC2;
                continue;
            }
            0x5AECC2 => {
                eax = self.m.r32(esi.wrapping_add(0x1C));
                fl_a = self.m.r32(eax.wrapping_add(0x10)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5AEDAD; continue; }
                pc = 0x5AECCF;
                continue;
            }
            0x5AECCF => {
                eax = (self.m.r16(eax.wrapping_add(0x14)) as u32);
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x20));
                eax = eax.wrapping_sub(self.m.r32(esi.wrapping_add(0x20)));
                ebx = self.m.r32(esi.wrapping_add(0x14));
                ecx = ebx;
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(esi.wrapping_add(0xC));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                if fl_a <= fl_b { pc = 0x5AED59; continue; }
                pc = 0x5AECE6;
                continue;
            }
            0x5AECE6 => {
                edx = self.m.r32(esi.wrapping_add(0x1C));
                eax = self.m.r32(esi.wrapping_add(0x14));
                ecx = self.m.r32(edx.wrapping_add(0x10));
                ebp = self.m.r32(esi.wrapping_add(0xC));
                let addo = self.m.r32(esi.wrapping_add(0x20));
                ecx = ecx.wrapping_add(self.m.r32(esi.wrapping_add(0x20)));
                fl_a = ecx; fl_b = addo;
                edx = self.m.r32(esi.wrapping_add(8));
                fl_a = ebp; fl_b = eax;
                ebp = ebp.wrapping_sub(eax);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AED04);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5AED04); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AE940, 0x5AED04);
                eax = self.m.r32(esi.wrapping_add(0xC));
                ecx = self.m.r32(esi.wrapping_add(0x1C));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x14), (eax));
                fl_a = self.m.r32(ecx.wrapping_add(0x2C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5AED2E; continue; }
                pc = 0x5AED16;
                continue;
            }
            0x5AED16 => {
                fl_a = eax; fl_b = ebx;
                if fl_a <= fl_b { pc = 0x5AED2E; continue; }
                pc = 0x5AED1A;
                continue;
            }
            0x5AED1A => {
                edx = self.m.r32(edi.wrapping_add(0x30));
                ecx = self.m.r32(esi.wrapping_add(8));
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = ebx;
                ecx = ecx.wrapping_add(ebx);
                fl_a = ecx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AED2B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ae2d0(&mut r) { self.gen_bt.push(0x5AED2B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AE940, 0x5AED2B);
                self.m.w32(edi.wrapping_add(0x30), (eax));
                pc = 0x5AED2E;
                continue;
            }
            0x5AED2E => {
                let addo = ebp;
                { let v = (self.m.r32(esi.wrapping_add(0x20)).wrapping_add(ebp)); self.m.w32(esi.wrapping_add(0x20), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x20)); fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AED36);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ae8f0(&mut r) { self.gen_bt.push(0x5AED36); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AE940, 0x5AED36);
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5AEB7D; continue; }
                pc = 0x5AED40;
                continue;
            }
            0x5AED40 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                ecx = self.m.r32(esi.wrapping_add(0x14));
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = self.m.r32(esi.wrapping_add(0xC));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                if fl_a > fl_b { pc = 0x5AECE6; continue; }
                pc = 0x5AED56;
                continue;
            }
            0x5AED56 => {
                ebp = ebx.wrapping_add(1);
                pc = 0x5AED59;
                continue;
            }
            0x5AED59 => {
                eax = self.m.r32(esi.wrapping_add(0x1C));
                edx = self.m.r32(esp.wrapping_add(0x10));
                ecx = self.m.r32(eax.wrapping_add(0x10));
                let addo = self.m.r32(esi.wrapping_add(0x20));
                ecx = ecx.wrapping_add(self.m.r32(esi.wrapping_add(0x20)));
                fl_a = ecx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0x14));
                let addo = self.m.r32(esi.wrapping_add(8));
                edx = edx.wrapping_add(self.m.r32(esi.wrapping_add(8)));
                fl_a = edx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AED74);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5AED74); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AE940, 0x5AED74);
                eax = self.m.r32(esp.wrapping_add(0x1C));
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x14)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = addo;
                ecx = self.m.r32(esi.wrapping_add(0x1C));
                eax = self.m.r32(esi.wrapping_add(0x14));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = self.m.r32(ecx.wrapping_add(0x2C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5AEDA2; continue; }
                pc = 0x5AED8A;
                continue;
            }
            0x5AED8A => {
                fl_a = eax; fl_b = ebx;
                if fl_a <= fl_b { pc = 0x5AEDA2; continue; }
                pc = 0x5AED8E;
                continue;
            }
            0x5AED8E => {
                edx = self.m.r32(edi.wrapping_add(0x30));
                ecx = self.m.r32(esi.wrapping_add(8));
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = ebx;
                ecx = ecx.wrapping_add(ebx);
                fl_a = ecx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AED9F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ae2d0(&mut r) { self.gen_bt.push(0x5AED9F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AE940, 0x5AED9F);
                self.m.w32(edi.wrapping_add(0x30), (eax));
                pc = 0x5AEDA2;
                continue;
            }
            0x5AEDA2 => {
                ebx = self.m.r32(esp.wrapping_add(0x18));
                self.m.w32(esi.wrapping_add(0x20), (0));
                pc = 0x5AEDAD;
                continue;
            }
            0x5AEDAD => {
                self.m.w32(esi.wrapping_add(4), (0x49));
                pc = 0x5AEDB4;
                continue;
            }
            0x5AEDB4 => {
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = 0x49;
                if fl_a != fl_b { pc = 0x5AEE61; continue; }
                pc = 0x5AEDBE;
                continue;
            }
            0x5AEDBE => {
                eax = self.m.r32(esi.wrapping_add(0x1C));
                fl_a = self.m.r32(eax.wrapping_add(0x1C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5AEE5A; continue; }
                pc = 0x5AEDCB;
                continue;
            }
            0x5AEDCB => {
                ebx = self.m.r32(esi.wrapping_add(0x14));
                pc = 0x5AEDD0;
                continue;
            }
            0x5AEDD0 => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0xC));
                if fl_a != fl_b { pc = 0x5AEE0B; continue; }
                pc = 0x5AEDD8;
                continue;
            }
            0x5AEDD8 => {
                ecx = self.m.r32(esi.wrapping_add(0x1C));
                fl_a = self.m.r32(ecx.wrapping_add(0x2C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5AEDF9; continue; }
                pc = 0x5AEDE1;
                continue;
            }
            0x5AEDE1 => {
                fl_a = eax; fl_b = ebx;
                if fl_a <= fl_b { pc = 0x5AEDF9; continue; }
                pc = 0x5AEDE5;
                continue;
            }
            0x5AEDE5 => {
                edx = self.m.r32(edi.wrapping_add(0x30));
                ecx = self.m.r32(esi.wrapping_add(8));
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = ebx;
                ecx = ecx.wrapping_add(ebx);
                fl_a = ecx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AEDF6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ae2d0(&mut r) { self.gen_bt.push(0x5AEDF6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AE940, 0x5AEDF6);
                self.m.w32(edi.wrapping_add(0x30), (eax));
                pc = 0x5AEDF9;
                continue;
            }
            0x5AEDF9 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AEDFE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ae8f0(&mut r) { self.gen_bt.push(0x5AEDFE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AE940, 0x5AEDFE);
                eax = self.m.r32(esi.wrapping_add(0x14));
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5AEB7D; continue; }
                pc = 0x5AEE09;
                continue;
            }
            0x5AEE09 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5AEE0B;
                continue;
            }
            0x5AEE0B => {
                ecx = self.m.r32(esi.wrapping_add(0x20));
                edx = self.m.r32(esi.wrapping_add(0x1C));
                edx = self.m.r32(edx.wrapping_add(0x1C));
                edx = (self.m.r8(edx.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x20), (ecx));
                ecx = self.m.r32(esi.wrapping_add(8));
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)), ((edx & 0xFF)) as u8);
                let addo = ebp;
                { let v = (self.m.r32(esi.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = addo;
                fl_a = edx & edx; fl_b = 0;
                eax = self.m.r32(esi.wrapping_add(0x14));
                if fl_a != 0 { pc = 0x5AEDD0; continue; }
                pc = 0x5AEE2E;
                continue;
            }
            0x5AEE2E => {
                edx = self.m.r32(esi.wrapping_add(0x1C));
                fl_a = self.m.r32(edx.wrapping_add(0x2C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5AEE4F; continue; }
                pc = 0x5AEE37;
                continue;
            }
            0x5AEE37 => {
                fl_a = eax; fl_b = ebx;
                if fl_a <= fl_b { pc = 0x5AEE4F; continue; }
                pc = 0x5AEE3B;
                continue;
            }
            0x5AEE3B => {
                ecx = self.m.r32(esi.wrapping_add(8));
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi.wrapping_add(0x30));
                let addo = ebx;
                ecx = ecx.wrapping_add(ebx);
                fl_a = ecx; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AEE4C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ae2d0(&mut r) { self.gen_bt.push(0x5AEE4C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AE940, 0x5AEE4C);
                self.m.w32(edi.wrapping_add(0x30), (eax));
                pc = 0x5AEE4F;
                continue;
            }
            0x5AEE4F => {
                ebx = self.m.r32(esp.wrapping_add(0x18));
                self.m.w32(esi.wrapping_add(0x20), (0));
                pc = 0x5AEE5A;
                continue;
            }
            0x5AEE5A => {
                self.m.w32(esi.wrapping_add(4), (0x5B));
                pc = 0x5AEE61;
                continue;
            }
            0x5AEE61 => {
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = 0x5B;
                if fl_a != fl_b { pc = 0x5AEF0A; continue; }
                pc = 0x5AEE6B;
                continue;
            }
            0x5AEE6B => {
                ecx = self.m.r32(esi.wrapping_add(0x1C));
                fl_a = self.m.r32(ecx.wrapping_add(0x24)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5AEF03; continue; }
                pc = 0x5AEE78;
                continue;
            }
            0x5AEE78 => {
                ebx = self.m.r32(esi.wrapping_add(0x14));
                pc = 0x5AEE80;
                continue;
            }
            0x5AEE80 => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0xC));
                if fl_a != fl_b { pc = 0x5AEEBB; continue; }
                pc = 0x5AEE88;
                continue;
            }
            0x5AEE88 => {
                edx = self.m.r32(esi.wrapping_add(0x1C));
                fl_a = self.m.r32(edx.wrapping_add(0x2C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5AEEA9; continue; }
                pc = 0x5AEE91;
                continue;
            }
            0x5AEE91 => {
                fl_a = eax; fl_b = ebx;
                if fl_a <= fl_b { pc = 0x5AEEA9; continue; }
                pc = 0x5AEE95;
                continue;
            }
            0x5AEE95 => {
                ecx = self.m.r32(esi.wrapping_add(8));
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi.wrapping_add(0x30));
                let addo = ebx;
                ecx = ecx.wrapping_add(ebx);
                fl_a = ecx; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AEEA6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ae2d0(&mut r) { self.gen_bt.push(0x5AEEA6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AE940, 0x5AEEA6);
                self.m.w32(edi.wrapping_add(0x30), (eax));
                pc = 0x5AEEA9;
                continue;
            }
            0x5AEEA9 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AEEAE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ae8f0(&mut r) { self.gen_bt.push(0x5AEEAE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AE940, 0x5AEEAE);
                eax = self.m.r32(esi.wrapping_add(0x14));
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5AEB7D; continue; }
                pc = 0x5AEEB9;
                continue;
            }
            0x5AEEB9 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5AEEBB;
                continue;
            }
            0x5AEEBB => {
                ecx = self.m.r32(esi.wrapping_add(0x20));
                edx = self.m.r32(esi.wrapping_add(0x1C));
                edx = self.m.r32(edx.wrapping_add(0x24));
                edx = (self.m.r8(edx.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x20), (ecx));
                ecx = self.m.r32(esi.wrapping_add(8));
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)), ((edx & 0xFF)) as u8);
                let addo = ebp;
                { let v = (self.m.r32(esi.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = addo;
                fl_a = edx & edx; fl_b = 0;
                eax = self.m.r32(esi.wrapping_add(0x14));
                if fl_a != 0 { pc = 0x5AEE80; continue; }
                pc = 0x5AEEDE;
                continue;
            }
            0x5AEEDE => {
                edx = self.m.r32(esi.wrapping_add(0x1C));
                fl_a = self.m.r32(edx.wrapping_add(0x2C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5AEEFF; continue; }
                pc = 0x5AEEE7;
                continue;
            }
            0x5AEEE7 => {
                fl_a = eax; fl_b = ebx;
                if fl_a <= fl_b { pc = 0x5AEEFF; continue; }
                pc = 0x5AEEEB;
                continue;
            }
            0x5AEEEB => {
                ecx = self.m.r32(esi.wrapping_add(8));
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi.wrapping_add(0x30));
                let addo = ebx;
                ecx = ecx.wrapping_add(ebx);
                fl_a = ecx; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AEEFC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ae2d0(&mut r) { self.gen_bt.push(0x5AEEFC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AE940, 0x5AEEFC);
                self.m.w32(edi.wrapping_add(0x30), (eax));
                pc = 0x5AEEFF;
                continue;
            }
            0x5AEEFF => {
                ebx = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x5AEF03;
                continue;
            }
            0x5AEF03 => {
                self.m.w32(esi.wrapping_add(4), (0x67));
                pc = 0x5AEF0A;
                continue;
            }
            0x5AEF0A => {
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = 0x67;
                if fl_a != fl_b { pc = 0x5AEF6E; continue; }
                pc = 0x5AEF10;
                continue;
            }
            0x5AEF10 => {
                ecx = self.m.r32(esi.wrapping_add(0x1C));
                fl_a = self.m.r32(ecx.wrapping_add(0x2C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5AEF58; continue; }
                pc = 0x5AEF19;
                continue;
            }
            0x5AEF19 => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                edx = eax.wrapping_add(2);
                fl_a = edx; fl_b = self.m.r32(esi.wrapping_add(0xC));
                if fl_a <= fl_b { pc = 0x5AEF34; continue; }
                pc = 0x5AEF24;
                continue;
            }
            0x5AEF24 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AEF29);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ae8f0(&mut r) { self.gen_bt.push(0x5AEF29); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AE940, 0x5AEF29);
                eax = self.m.r32(esi.wrapping_add(0x14));
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5AEB7D; continue; }
                pc = 0x5AEF34;
                continue;
            }
            0x5AEF34 => {
                edx = (self.m.r8(edi.wrapping_add(0x30)) as u32);
                ecx = self.m.r32(esi.wrapping_add(8));
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)), ((edx & 0xFF)) as u8);
                let addo = ebp;
                { let v = (self.m.r32(esi.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = addo;
                edx = (self.m.r8(edi.wrapping_add(0x31)) as u32);
                eax = self.m.r32(esi.wrapping_add(0x14));
                ecx = self.m.r32(esi.wrapping_add(8));
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)), ((edx & 0xFF)) as u8);
                let addo = ebp;
                { let v = (self.m.r32(esi.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = addo;
                self.m.w32(edi.wrapping_add(0x30), (0));
                pc = 0x5AEF58;
                continue;
            }
            0x5AEF58 => {
                self.m.w32(esi.wrapping_add(4), (0x71));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AEF64);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ae8f0(&mut r) { self.gen_bt.push(0x5AEF64); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AE940, 0x5AEF64);
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5AEB7D; continue; }
                pc = 0x5AEF6E;
                continue;
            }
            0x5AEF6E => {
                fl_a = self.m.r32(edi.wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5AEF8B; continue; }
                pc = 0x5AEF74;
                continue;
            }
            0x5AEF74 => {
                fl_a = self.m.r32(esi.wrapping_add(0x74)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5AEF8B; continue; }
                pc = 0x5AEF7A;
                continue;
            }
            0x5AEF7A => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x5AF009; continue; }
                pc = 0x5AEF82;
                continue;
            }
            0x5AEF82 => {
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = 0x29A;
                if fl_a == fl_b { pc = 0x5AF009; continue; }
                pc = 0x5AEF8B;
                continue;
            }
            0x5AEF8B => {
                eax = self.m.r32(esi.wrapping_add(0x84));
                fl_a = eax & eax; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != 0 { pc = 0x5AEF9E; continue; }
                pc = 0x5AEF96;
                continue;
            }
            0x5AEF96 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AEF9C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5af5e0(&mut r) { self.gen_bt.push(0x5AEF9C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AE940, 0x5AEF9C);
                pc = 0x5AEFC9;
                continue;
            }
            0x5AEF9E => {
                ecx = self.m.r32(esi.wrapping_add(0x88));
                fl_a = ecx; fl_b = 2;
                if fl_a != fl_b { pc = 0x5AEFB0; continue; }
                pc = 0x5AEFA9;
                continue;
            }
            0x5AEFA9 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AEFAE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b04a0(&mut r) { self.gen_bt.push(0x5AEFAE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AE940, 0x5AEFAE);
                pc = 0x5AEFC9;
                continue;
            }
            0x5AEFB0 => {
                fl_a = ecx; fl_b = 3;
                if fl_a != fl_b { pc = 0x5AEFBC; continue; }
                pc = 0x5AEFB5;
                continue;
            }
            0x5AEFB5 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AEFBA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b01b0(&mut r) { self.gen_bt.push(0x5AEFBA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AE940, 0x5AEFBA);
                pc = 0x5AEFC9;
                continue;
            }
            0x5AEFBC => {
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                ecx = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x6460B8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AEFC9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5AEFC9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AE940, 0x5AEFC9);
                pc = 0x5AEFC9;
                continue;
            }
            0x5AEFC9 => {
                fl_a = eax; fl_b = 2;
                if fl_a == fl_b { pc = 0x5AEFD3; continue; }
                pc = 0x5AEFCE;
                continue;
            }
            0x5AEFCE => {
                fl_a = eax; fl_b = 3;
                if fl_a != fl_b { pc = 0x5AEFDA; continue; }
                pc = 0x5AEFD3;
                continue;
            }
            0x5AEFD3 => {
                self.m.w32(esi.wrapping_add(4), (0x29A));
                pc = 0x5AEFDA;
                continue;
            }
            0x5AEFDA => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5AF0E3; continue; }
                pc = 0x5AEFE2;
                continue;
            }
            0x5AEFE2 => {
                fl_a = eax; fl_b = 2;
                if fl_a == fl_b { pc = 0x5AF0E3; continue; }
                pc = 0x5AEFEB;
                continue;
            }
            0x5AEFEB => {
                fl_a = eax; fl_b = ebp;
                if fl_a != fl_b { pc = 0x5AF009; continue; }
                pc = 0x5AEFEF;
                continue;
            }
            0x5AEFEF => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AEFFA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b2180(&mut r) { self.gen_bt.push(0x5AEFFA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AE940, 0x5AEFFA);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AEFFF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ae8f0(&mut r) { self.gen_bt.push(0x5AEFFF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AE940, 0x5AEFFF);
                fl_a = self.m.r32(edi.wrapping_add(0x10)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5AEB7D; continue; }
                pc = 0x5AF009;
                continue;
            }
            0x5AF009 => {
                fl_a = ebx; fl_b = 4;
                if fl_a != fl_b { pc = 0x5AEB84; continue; }
                pc = 0x5AF012;
                continue;
            }
            0x5AF012 => {
                eax = self.m.r32(esi.wrapping_add(0x18));
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x5AF023; continue; }
                pc = 0x5AF019;
                continue;
            }
            0x5AF019 => {
                eax = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5AF023 => {
                fl_a = eax; fl_b = 2;
                if fl_a != fl_b { pc = 0x5AF0AE; continue; }
                pc = 0x5AF02C;
                continue;
            }
            0x5AF02C => {
                ecx = (self.m.r8(edi.wrapping_add(0x30)) as u32);
                edx = self.m.r32(esi.wrapping_add(0x14));
                eax = self.m.r32(esi.wrapping_add(8));
                self.m.w8(edx.wrapping_add(eax.wrapping_mul(1)), ((ecx & 0xFF)) as u8);
                let addo = ebp;
                { let v = (self.m.r32(esi.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = addo;
                ecx = (self.m.r8(edi.wrapping_add(0x31)) as u32);
                eax = self.m.r32(esi.wrapping_add(0x14));
                edx = self.m.r32(esi.wrapping_add(8));
                self.m.w8(eax.wrapping_add(edx.wrapping_mul(1)), ((ecx & 0xFF)) as u8);
                let addo = ebp;
                { let v = (self.m.r32(esi.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = addo;
                ecx = (self.m.r8(edi.wrapping_add(0x32)) as u32);
                eax = self.m.r32(esi.wrapping_add(0x14));
                edx = self.m.r32(esi.wrapping_add(8));
                self.m.w8(eax.wrapping_add(edx.wrapping_mul(1)), ((ecx & 0xFF)) as u8);
                let addo = ebp;
                { let v = (self.m.r32(esi.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = addo;
                ecx = (self.m.r8(edi.wrapping_add(0x33)) as u32);
                eax = self.m.r32(esi.wrapping_add(0x14));
                edx = self.m.r32(esi.wrapping_add(8));
                self.m.w8(eax.wrapping_add(edx.wrapping_mul(1)), ((ecx & 0xFF)) as u8);
                let addo = ebp;
                { let v = (self.m.r32(esi.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = addo;
                ecx = (self.m.r8(edi.wrapping_add(8)) as u32);
                eax = self.m.r32(esi.wrapping_add(0x14));
                edx = self.m.r32(esi.wrapping_add(8));
                self.m.w8(eax.wrapping_add(edx.wrapping_mul(1)), ((ecx & 0xFF)) as u8);
                let addo = ebp;
                { let v = (self.m.r32(esi.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = addo;
                ecx = (self.m.r8(edi.wrapping_add(9)) as u32);
                eax = self.m.r32(esi.wrapping_add(0x14));
                edx = self.m.r32(esi.wrapping_add(8));
                self.m.w8(eax.wrapping_add(edx.wrapping_mul(1)), ((ecx & 0xFF)) as u8);
                let addo = ebp;
                { let v = (self.m.r32(esi.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = addo;
                ecx = (self.m.r8(edi.wrapping_add(0xA)) as u32);
                eax = self.m.r32(esi.wrapping_add(0x14));
                edx = self.m.r32(esi.wrapping_add(8));
                self.m.w8(eax.wrapping_add(edx.wrapping_mul(1)), ((ecx & 0xFF)) as u8);
                let addo = ebp;
                { let v = (self.m.r32(esi.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = addo;
                ecx = (self.m.r8(edi.wrapping_add(0xB)) as u32);
                eax = self.m.r32(esi.wrapping_add(0x14));
                edx = self.m.r32(esi.wrapping_add(8));
                self.m.w8(eax.wrapping_add(edx.wrapping_mul(1)), ((ecx & 0xFF)) as u8);
                let addo = ebp;
                { let v = (self.m.r32(esi.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = addo;
                pc = 0x5AF0C2;
                continue;
            }
            0x5AF0AE => {
                ecx = (self.m.r16(edi.wrapping_add(0x32)) as u32);
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AF0B9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ae8c0(&mut r) { self.gen_bt.push(0x5AF0B9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AE940, 0x5AF0B9);
                ecx = (self.m.r16(edi.wrapping_add(0x30)) as u32);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AF0C2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ae8c0(&mut r) { self.gen_bt.push(0x5AF0C2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AE940, 0x5AF0C2);
                pc = 0x5AF0C2;
                continue;
            }
            0x5AF0C2 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AF0C7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ae8f0(&mut r) { self.gen_bt.push(0x5AF0C7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AE940, 0x5AF0C7);
                eax = self.m.r32(esi.wrapping_add(0x18));
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5AF0D3; continue; }
                pc = 0x5AF0CE;
                continue;
            }
            0x5AF0CE => {
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                self.m.w32(esi.wrapping_add(0x18), (eax));
                pc = 0x5AF0D3;
                continue;
            }
            0x5AF0D3 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = eax;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5AF0E3 => {
                fl_a = self.m.r32(edi.wrapping_add(0x10)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5AEB84; continue; }
                pc = 0x5AF0ED;
                continue;
            }
            0x5AF0ED => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0x28), (0xFFFFFFFF));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5AF0FE => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(edi.wrapping_add(0x18), (0x679660));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0xFFFFFFFE;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5AF111 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0xFFFFFFFE;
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

    /// WA 0x5af120 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5af120(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5AF120, 0);
        let mut pc = 0x5AF120u32;
        loop {
            match pc {
            0x5AF120 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AF127);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ae7d0(&mut r) { self.gen_bt.push(0x5AF127); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AF120, 0x5AF127);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5AF131; continue; }
                pc = 0x5AF12B;
                continue;
            }
            0x5AF12B => {
                eax = 0xFFFFFFFE;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5AF131 => {
                eax = self.m.r32(esi.wrapping_add(0x1C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(eax.wrapping_add(4));
                eax = self.m.r32(eax.wrapping_add(8));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5AF149; continue; }
                pc = 0x5AF13F;
                continue;
            }
            0x5AF13F => {
                ecx = self.m.r32(esi.wrapping_add(0x24));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x28));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AF149);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5AF149); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AF120, 0x5AF149);
                pc = 0x5AF149;
                continue;
            }
            0x5AF149 => {
                edx = self.m.r32(esi.wrapping_add(0x1C));
                eax = self.m.r32(edx.wrapping_add(0x44));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5AF15D; continue; }
                pc = 0x5AF153;
                continue;
            }
            0x5AF153 => {
                ecx = self.m.r32(esi.wrapping_add(0x24));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x28));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AF15D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5AF15D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AF120, 0x5AF15D);
                pc = 0x5AF15D;
                continue;
            }
            0x5AF15D => {
                edx = self.m.r32(esi.wrapping_add(0x1C));
                eax = self.m.r32(edx.wrapping_add(0x40));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5AF171; continue; }
                pc = 0x5AF167;
                continue;
            }
            0x5AF167 => {
                ecx = self.m.r32(esi.wrapping_add(0x24));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x28));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AF171);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5AF171); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AF120, 0x5AF171);
                pc = 0x5AF171;
                continue;
            }
            0x5AF171 => {
                edx = self.m.r32(esi.wrapping_add(0x1C));
                eax = self.m.r32(edx.wrapping_add(0x38));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5AF185; continue; }
                pc = 0x5AF17B;
                continue;
            }
            0x5AF17B => {
                ecx = self.m.r32(esi.wrapping_add(0x24));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x28));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AF185);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5AF185); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AF120, 0x5AF185);
                pc = 0x5AF185;
                continue;
            }
            0x5AF185 => {
                edx = self.m.r32(esi.wrapping_add(0x1C));
                eax = self.m.r32(esi.wrapping_add(0x28));
                ecx = self.m.r32(esi.wrapping_add(0x24));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AF192);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5AF192); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AF120, 0x5AF192);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi; fl_b = 0x71;
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                self.m.w32(esi.wrapping_add(0x1C), (0));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                eax = eax & 0xFFFFFFFD;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5af1b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5af1b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5AF1B0, 0);
        let mut pc = 0x5AF1B0u32;
        loop {
            match pc {
            0x5AF1B0 => {
                eax = self.m.r32(esi.wrapping_add(4));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                fl_a = edi; fl_b = ecx;
                if fl_a <= fl_b { pc = 0x5AF1C1; continue; }
                pc = 0x5AF1BF;
                continue;
            }
            0x5AF1BF => {
                edi = ecx;
                pc = 0x5AF1C1;
                continue;
            }
            0x5AF1C1 => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x5AF1CC; continue; }
                pc = 0x5AF1C5;
                continue;
            }
            0x5AF1C5 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5AF1CC => {
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                self.m.w32(esi.wrapping_add(4), (eax));
                eax = self.m.r32(esi);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AF1DB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5AF1DB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AF1B0, 0x5AF1DB);
                ecx = self.m.r32(esi.wrapping_add(0x1C));
                eax = self.m.r32(ecx.wrapping_add(0x18));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = 1;
                if fl_a != fl_b { pc = 0x5AF203; continue; }
                pc = 0x5AF1E9;
                continue;
            }
            0x5AF1E9 => {
                ecx = self.m.r32(esi.wrapping_add(0x30));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AF1F4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b0640(&mut r) { self.gen_bt.push(0x5AF1F4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AF1B0, 0x5AF1F4);
                let addo = edi;
                { let v = (self.m.r32(esi).wrapping_add(edi)); self.m.w32(esi, v); }
                fl_a = self.m.r32(esi); fl_b = addo;
                let addo = edi;
                { let v = (self.m.r32(esi.wrapping_add(8)).wrapping_add(edi)); self.m.w32(esi.wrapping_add(8), v); }
                fl_a = self.m.r32(esi.wrapping_add(8)); fl_b = addo;
                self.m.w32(esi.wrapping_add(0x30), (eax));
                eax = edi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5AF203 => {
                fl_a = eax; fl_b = 2;
                if fl_a != fl_b { pc = 0x5AF22B; continue; }
                pc = 0x5AF208;
                continue;
            }
            0x5AF208 => {
                fl_a = ebx & ebx; fl_b = 0;
                eax = self.m.r32(esi.wrapping_add(0x30));
                if fl_a != 0 { pc = 0x5AF220; continue; }
                pc = 0x5AF20F;
                continue;
            }
            0x5AF20F => {
                let addo = edi;
                { let v = (self.m.r32(esi).wrapping_add(edi)); self.m.w32(esi, v); }
                fl_a = self.m.r32(esi); fl_b = addo;
                eax = 0;
                fl_a = 0; fl_b = 0;
                let addo = edi;
                { let v = (self.m.r32(esi.wrapping_add(8)).wrapping_add(edi)); self.m.w32(esi.wrapping_add(8), v); }
                fl_a = self.m.r32(esi.wrapping_add(8)); fl_b = addo;
                self.m.w32(esi.wrapping_add(0x30), (eax));
                eax = edi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5AF220 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AF228);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ae2f0(&mut r) { self.gen_bt.push(0x5AF228); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AF1B0, 0x5AF228);
                self.m.w32(esi.wrapping_add(0x30), (eax));
                pc = 0x5AF22B;
                continue;
            }
            0x5AF22B => {
                let addo = edi;
                { let v = (self.m.r32(esi).wrapping_add(edi)); self.m.w32(esi, v); }
                fl_a = self.m.r32(esi); fl_b = addo;
                let addo = edi;
                { let v = (self.m.r32(esi.wrapping_add(8)).wrapping_add(edi)); self.m.w32(esi.wrapping_add(8), v); }
                fl_a = self.m.r32(esi.wrapping_add(8)); fl_b = addo;
                eax = edi;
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

    /// WA 0x5af240 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5af240(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5AF240, 0);
        let mut pc = 0x5AF240u32;
        loop {
            match pc {
            0x5AF240 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(esi.wrapping_add(0x4C));
                edx = self.m.r32(esi.wrapping_add(0x44));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x3C), (eax));
                edi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w16(edx.wrapping_add(ecx.wrapping_mul(2)).wrapping_sub(2), ((edi & 0xFFFF)) as u16);
                eax = self.m.r32(esi.wrapping_add(0x4C));
                edx = self.m.r32(esi.wrapping_add(0x44));
                ecx = eax.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(2);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AF268);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5AF268); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AF240, 0x5AF268);
                eax = self.m.r32(esi.wrapping_add(0x84));
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                ecx = (self.m.r16(eax.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x6460B2)) as u32);
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x80), (ecx));
                edx = (self.m.r16(eax.wrapping_add(0x6460B0)) as u32);
                self.m.w32(esi.wrapping_add(0x8C), (edx));
                ecx = (self.m.r16(eax.wrapping_add(0x6460B4)) as u32);
                self.m.w32(esi.wrapping_add(0x90), (ecx));
                edx = (self.m.r16(eax.wrapping_add(0x6460B6)) as u32);
                eax = 2;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x6C), (edi));
                self.m.w32(esi.wrapping_add(0x5C), (edi));
                self.m.w32(esi.wrapping_add(0x74), (edi));
                self.m.w32(esi.wrapping_add(0x16B4), (edi));
                self.m.w32(esi.wrapping_add(0x68), (edi));
                self.m.w32(esi.wrapping_add(0x48), (edi));
                self.m.w32(esi.wrapping_add(0x7C), (edx));
                self.m.w32(esi.wrapping_add(0x78), (eax));
                self.m.w32(esi.wrapping_add(0x60), (eax));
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

    /// WA 0x5af450 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5af450(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5AF450, 0);
        let mut pc = 0x5AF450u32;
        loop {
            match pc {
            0x5AF450 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                ebp = self.m.r32(edi.wrapping_add(0x2C));
                pc = 0x5AF460;
                continue;
            }
            0x5AF460 => {
                ebx = self.m.r32(edi.wrapping_add(0x3C));
                fl_a = ebx; fl_b = self.m.r32(edi.wrapping_add(0x74));
                ebx = ebx.wrapping_sub(self.m.r32(edi.wrapping_add(0x74)));
                eax = self.m.r32(edi.wrapping_add(0x6C));
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                edx = ecx.wrapping_add(ebp.wrapping_mul(1)).wrapping_sub(0x106);
                fl_a = ebx; fl_b = eax;
                ebx = ebx.wrapping_sub(eax);
                fl_a = eax; fl_b = edx;
                if fl_a < fl_b { pc = 0x5AF49E; continue; }
                pc = 0x5AF479;
                continue;
            }
            0x5AF479 => {
                eax = self.m.r32(edi.wrapping_add(0x38));
                ecx = ebp;
                fl_a = ecx; fl_b = ebx;
                ecx = ecx.wrapping_sub(ebx);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = eax.wrapping_add(ebp.wrapping_mul(1));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AF48B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5AF48B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AF450, 0x5AF48B);
                fl_a = self.m.r32(edi.wrapping_add(0x70)); fl_b = ebp;
                { let v = (self.m.r32(edi.wrapping_add(0x70)).wrapping_sub(ebp)); self.m.w32(edi.wrapping_add(0x70), v); }
                fl_a = self.m.r32(edi.wrapping_add(0x6C)); fl_b = ebp;
                { let v = (self.m.r32(edi.wrapping_add(0x6C)).wrapping_sub(ebp)); self.m.w32(edi.wrapping_add(0x6C), v); }
                fl_a = self.m.r32(edi.wrapping_add(0x5C)); fl_b = ebp;
                { let v = (self.m.r32(edi.wrapping_add(0x5C)).wrapping_sub(ebp)); self.m.w32(edi.wrapping_add(0x5C), v); }
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AF49C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ae590(&mut r) { self.gen_bt.push(0x5AF49C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AF450, 0x5AF49C);
                let addo = ebp;
                ebx = ebx.wrapping_add(ebp);
                fl_a = ebx; fl_b = addo;
                pc = 0x5AF49E;
                continue;
            }
            0x5AF49E => {
                esi = self.m.r32(edi);
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5AF55D; continue; }
                pc = 0x5AF4AA;
                continue;
            }
            0x5AF4AA => {
                eax = self.m.r32(edi.wrapping_add(0x74));
                let addo = self.m.r32(edi.wrapping_add(0x6C));
                eax = eax.wrapping_add(self.m.r32(edi.wrapping_add(0x6C)));
                fl_a = eax; fl_b = addo;
                ecx = ebx;
                let addo = self.m.r32(edi.wrapping_add(0x38));
                eax = eax.wrapping_add(self.m.r32(edi.wrapping_add(0x38)));
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AF4BB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5af1b0(&mut r) { self.gen_bt.push(0x5AF4BB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AF450, 0x5AF4BB);
                let addo = eax;
                { let v = (self.m.r32(edi.wrapping_add(0x74)).wrapping_add(eax)); self.m.w32(edi.wrapping_add(0x74), v); }
                fl_a = self.m.r32(edi.wrapping_add(0x74)); fl_b = addo;
                eax = self.m.r32(edi.wrapping_add(0x74));
                esi = self.m.r32(edi.wrapping_add(0x16B4));
                ecx = esi.wrapping_add(eax.wrapping_mul(1));
                fl_a = ecx; fl_b = 3;
                if fl_a < fl_b { pc = 0x5AF548; continue; }
                pc = 0x5AF4CF;
                continue;
            }
            0x5AF4CF => {
                edx = self.m.r32(edi.wrapping_add(0x6C));
                eax = self.m.r32(edi.wrapping_add(0x38));
                ecx = self.m.r32(edi.wrapping_add(0x58));
                fl_a = edx; fl_b = esi;
                edx = edx.wrapping_sub(esi);
                ebx = eax.wrapping_add(edx.wrapping_mul(1));
                eax = (self.m.r8(ebx) as u32);
                self.m.w32(edi.wrapping_add(0x48), (eax));
                eax = eax.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = eax; fl_b = 0;
                ecx = (self.m.r8(ebx.wrapping_add(1)) as u32);
                eax = eax ^ ecx;
                fl_a = eax; fl_b = 0;
                eax = eax & self.m.r32(edi.wrapping_add(0x54));
                fl_a = eax; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(edi.wrapping_add(0x48), (eax));
                if fl_a == 0 { pc = 0x5AF548; continue; }
                pc = 0x5AF4F5;
                continue;
            }
            0x5AF4F5 => {
                esi = self.m.r32(edi.wrapping_add(0x48));
                ecx = self.m.r32(edi.wrapping_add(0x58));
                eax = self.m.r32(edi.wrapping_add(0x38));
                eax = (self.m.r8(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(2)) as u32);
                ebx = self.m.r32(edi.wrapping_add(0x40));
                esi = esi.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = esi; fl_b = 0;
                ecx = self.m.r32(edi.wrapping_add(0x44));
                eax = eax ^ esi;
                fl_a = eax; fl_b = 0;
                eax = eax & self.m.r32(edi.wrapping_add(0x54));
                fl_a = eax; fl_b = 0;
                esi = self.m.r32(edi.wrapping_add(0x34));
                self.m.w32(edi.wrapping_add(0x48), (eax));
                eax = (eax & !0xFFFF) | (((self.m.r16(ecx.wrapping_add(eax.wrapping_mul(2))) as u32)) & 0xFFFF);
                esi = esi & edx;
                fl_a = esi; fl_b = 0;
                self.m.w16(ebx.wrapping_add(esi.wrapping_mul(2)), ((eax & 0xFFFF)) as u16);
                ecx = self.m.r32(edi.wrapping_add(0x48));
                eax = self.m.r32(edi.wrapping_add(0x44));
                self.m.w16(eax.wrapping_add(ecx.wrapping_mul(2)), ((edx & 0xFFFF)) as u16);
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(edi.wrapping_add(0x16B4)).wrapping_add(0xFFFFFFFF)); self.m.w32(edi.wrapping_add(0x16B4), v); }
                fl_a = self.m.r32(edi.wrapping_add(0x16B4)); fl_b = addo;
                eax = self.m.r32(edi.wrapping_add(0x16B4));
                ecx = self.m.r32(edi.wrapping_add(0x74));
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = ecx; fl_b = 3;
                if fl_a < fl_b { pc = 0x5AF548; continue; }
                pc = 0x5AF544;
                continue;
            }
            0x5AF544 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5AF4F5; continue; }
                pc = 0x5AF548;
                continue;
            }
            0x5AF548 => {
                fl_a = self.m.r32(edi.wrapping_add(0x74)); fl_b = 0x106;
                if fl_a >= fl_b { pc = 0x5AF55D; continue; }
                pc = 0x5AF551;
                continue;
            }
            0x5AF551 => {
                edx = self.m.r32(edi);
                fl_a = self.m.r32(edx.wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5AF460; continue; }
                pc = 0x5AF55D;
                continue;
            }
            0x5AF55D => {
                eax = self.m.r32(edi.wrapping_add(0x16C0));
                ecx = self.m.r32(edi.wrapping_add(0x3C));
                fl_a = eax; fl_b = ecx;
                if fl_a >= fl_b { pc = 0x5AF5D4; continue; }
                pc = 0x5AF56A;
                continue;
            }
            0x5AF56A => {
                esi = self.m.r32(edi.wrapping_add(0x74));
                let addo = self.m.r32(edi.wrapping_add(0x6C));
                esi = esi.wrapping_add(self.m.r32(edi.wrapping_add(0x6C)));
                fl_a = esi; fl_b = addo;
                fl_a = eax; fl_b = esi;
                if fl_a >= fl_b { pc = 0x5AF5A3; continue; }
                pc = 0x5AF574;
                continue;
            }
            0x5AF574 => {
                fl_a = ecx; fl_b = esi;
                ecx = ecx.wrapping_sub(esi);
                ebx = ecx;
                fl_a = ebx; fl_b = 0x102;
                if fl_a <= fl_b { pc = 0x5AF585; continue; }
                pc = 0x5AF580;
                continue;
            }
            0x5AF580 => {
                ebx = 0x102;
                pc = 0x5AF585;
                continue;
            }
            0x5AF585 => {
                eax = self.m.r32(edi.wrapping_add(0x38));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AF593);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5AF593); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AF450, 0x5AF593);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                let addo = esi;
                ebx = ebx.wrapping_add(esi);
                fl_a = ebx; fl_b = addo;
                self.m.w32(edi.wrapping_add(0x16C0), (ebx));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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
            0x5AF5A3 => {
                edx = esi.wrapping_add(0x102);
                fl_a = eax; fl_b = edx;
                if fl_a >= fl_b { pc = 0x5AF5D4; continue; }
                pc = 0x5AF5AD;
                continue;
            }
            0x5AF5AD => {
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                let addo = 0x102;
                esi = esi.wrapping_add(0x102);
                fl_a = esi; fl_b = addo;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_a = esi; fl_b = ecx;
                if fl_a <= fl_b { pc = 0x5AF5BD; continue; }
                pc = 0x5AF5BB;
                continue;
            }
            0x5AF5BB => {
                esi = ecx;
                pc = 0x5AF5BD;
                continue;
            }
            0x5AF5BD => {
                ecx = self.m.r32(edi.wrapping_add(0x38));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AF5CB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5AF5CB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AF450, 0x5AF5CB);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                let addo = esi;
                { let v = (self.m.r32(edi.wrapping_add(0x16C0)).wrapping_add(esi)); self.m.w32(edi.wrapping_add(0x16C0), v); }
                fl_a = self.m.r32(edi.wrapping_add(0x16C0)); fl_b = addo;
                pc = 0x5AF5D4;
                continue;
            }
            0x5AF5D4 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x5af5e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5af5e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5AF5E0, 0);
        let mut pc = 0x5AF5E0u32;
        loop {
            match pc {
            0x5AF5E0 => {
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x24));
                eax = self.m.r32(edi.wrapping_add(0xC));
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                let addo = 0xFFFFFFFB;
                eax = eax.wrapping_add(0xFFFFFFFB);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = ecx;
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                if fl_a > fl_b { pc = 0x5AF600; continue; }
                pc = 0x5AF5FC;
                continue;
            }
            0x5AF5FC => {
                self.m.w32(esp.wrapping_add(0x14), (eax));
                pc = 0x5AF600;
                continue;
            }
            0x5AF600 => {
                eax = self.m.r32(edi);
                esi = self.m.r32(eax.wrapping_add(4));
                self.m.w32(esp.wrapping_add(0x24), (0));
                self.m.w32(esp.wrapping_add(0x1C), (esi));
                pc = 0x5AF611;
                continue;
            }
            0x5AF611 => {
                eax = self.m.r32(edi.wrapping_add(0x16BC));
                edx = self.m.r32(edi);
                ecx = self.m.r32(edx.wrapping_add(0x10));
                let addo = 0x2A;
                eax = eax.wrapping_add(0x2A);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = ecx; fl_b = eax;
                ebx = 0xFFFF;
                if fl_a < fl_b { pc = 0x5AF78E; continue; }
                pc = 0x5AF62F;
                continue;
            }
            0x5AF62F => {
                ebp = self.m.r32(edi.wrapping_add(0x6C));
                fl_a = ebp; fl_b = self.m.r32(edi.wrapping_add(0x5C));
                ebp = ebp.wrapping_sub(self.m.r32(edi.wrapping_add(0x5C)));
                edx = self.m.r32(edx.wrapping_add(4));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = edx.wrapping_add(ebp.wrapping_mul(1));
                fl_a = eax; fl_b = ebx;
                if fl_a >= fl_b { pc = 0x5AF643; continue; }
                pc = 0x5AF641;
                continue;
            }
            0x5AF641 => {
                ebx = eax;
                pc = 0x5AF643;
                continue;
            }
            0x5AF643 => {
                fl_a = ebx; fl_b = ecx;
                if fl_a <= fl_b { pc = 0x5AF649; continue; }
                pc = 0x5AF647;
                continue;
            }
            0x5AF647 => {
                ebx = ecx;
                pc = 0x5AF649;
                continue;
            }
            0x5AF649 => {
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x14));
                if fl_a >= fl_b { pc = 0x5AF671; continue; }
                pc = 0x5AF64F;
                continue;
            }
            0x5AF64F => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a != 0 { pc = 0x5AF65E; continue; }
                pc = 0x5AF653;
                continue;
            }
            0x5AF653 => {
                fl_a = self.m.r32(esp.wrapping_add(0x28)); fl_b = 4;
                if fl_a != fl_b { pc = 0x5AF78E; continue; }
                pc = 0x5AF65E;
                continue;
            }
            0x5AF65E => {
                fl_a = self.m.r32(esp.wrapping_add(0x28)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5AF78E; continue; }
                pc = 0x5AF669;
                continue;
            }
            0x5AF669 => {
                fl_a = ebx; fl_b = eax;
                if fl_a != fl_b { pc = 0x5AF78E; continue; }
                pc = 0x5AF671;
                continue;
            }
            0x5AF671 => {
                fl_a = self.m.r32(esp.wrapping_add(0x28)); fl_b = 4;
                if fl_a != fl_b { pc = 0x5AF684; continue; }
                pc = 0x5AF678;
                continue;
            }
            0x5AF678 => {
                fl_a = ebx; fl_b = eax;
                self.m.w32(esp.wrapping_add(0x24), (1));
                if fl_a == fl_b { pc = 0x5AF68C; continue; }
                pc = 0x5AF684;
                continue;
            }
            0x5AF684 => {
                self.m.w32(esp.wrapping_add(0x24), (0));
                pc = 0x5AF68C;
                continue;
            }
            0x5AF68C => {
                eax = self.m.r32(esp.wrapping_add(0x24));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AF69B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b2180(&mut r) { self.gen_bt.push(0x5AF69B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AF5E0, 0x5AF69B);
                eax = self.m.r32(edi.wrapping_add(8));
                ecx = self.m.r32(edi.wrapping_add(0x14));
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(4), ((ebx & 0xFF)) as u8);
                eax = self.m.r32(edi.wrapping_add(8));
                ecx = self.m.r32(edi.wrapping_add(0x14));
                edx = ebx;
                fl_c = (edx >> (8 - 1)) & 1;
                edx = (edx >> (8 & 31));
                fl_a = edx; fl_b = 0;
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(3), ((edx & 0xFF)) as u8);
                eax = self.m.r32(edi.wrapping_add(8));
                ecx = self.m.r32(edi.wrapping_add(0x14));
                edx = (edx & !0xFF) | (((ebx & 0xFF)) & 0xFF);
                edx = (edx & !0xFF) | ((!(edx & 0xFF)) & 0xFF);
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(2), ((edx & 0xFF)) as u8);
                eax = self.m.r32(edi.wrapping_add(8));
                ecx = self.m.r32(edi.wrapping_add(0x14));
                edx = ebx;
                edx = !edx;
                fl_c = (edx >> (8 - 1)) & 1;
                edx = (edx >> (8 & 31));
                fl_a = edx; fl_b = 0;
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(1), ((edx & 0xFF)) as u8);
                esi = self.m.r32(edi);
                eax = self.m.r32(esi.wrapping_add(0x1C));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AF6E1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b28e0(&mut r) { self.gen_bt.push(0x5AF6E1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AF5E0, 0x5AF6E1);
                ecx = self.m.r32(esi.wrapping_add(0x10));
                edx = eax;
                eax = self.m.r32(edx.wrapping_add(0x14));
                fl_a = eax; fl_b = ecx;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                if fl_a <= fl_b { pc = 0x5AF6F7; continue; }
                pc = 0x5AF6F1;
                continue;
            }
            0x5AF6F1 => {
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                eax = ecx;
                pc = 0x5AF6F7;
                continue;
            }
            0x5AF6F7 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5AF72B; continue; }
                pc = 0x5AF6FB;
                continue;
            }
            0x5AF6FB => {
                edx = self.m.r32(edx.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0xC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AF709);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5AF709); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AF5E0, 0x5AF709);
                eax = self.m.r32(esp.wrapping_add(0x1C));
                ecx = self.m.r32(esp.wrapping_add(0x24));
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                let addo = eax;
                { let v = (self.m.r32(ecx.wrapping_add(0x10)).wrapping_add(eax)); self.m.w32(ecx.wrapping_add(0x10), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x10)); fl_b = addo;
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x14)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(0x10)); fl_b = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x10)).wrapping_sub(eax)); self.m.w32(esi.wrapping_add(0x10), v); }
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = self.m.r32(ecx.wrapping_add(0x14)); fl_b = eax;
                { let v = (self.m.r32(ecx.wrapping_add(0x14)).wrapping_sub(eax)); self.m.w32(ecx.wrapping_add(0x14), v); }
                if fl_a != fl_b { pc = 0x5AF72B; continue; }
                pc = 0x5AF725;
                continue;
            }
            0x5AF725 => {
                edx = self.m.r32(ecx.wrapping_add(8));
                self.m.w32(ecx.wrapping_add(0x10), (edx));
                pc = 0x5AF72B;
                continue;
            }
            0x5AF72B => {
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x5AF75F; continue; }
                pc = 0x5AF72F;
                continue;
            }
            0x5AF72F => {
                fl_a = ebp; fl_b = ebx;
                if fl_a <= fl_b { pc = 0x5AF735; continue; }
                pc = 0x5AF733;
                continue;
            }
            0x5AF733 => {
                ebp = ebx;
                pc = 0x5AF735;
                continue;
            }
            0x5AF735 => {
                eax = self.m.r32(edi.wrapping_add(0x38));
                let addo = self.m.r32(edi.wrapping_add(0x5C));
                eax = eax.wrapping_add(self.m.r32(edi.wrapping_add(0x5C)));
                fl_a = eax; fl_b = addo;
                ecx = self.m.r32(edi);
                edx = self.m.r32(ecx.wrapping_add(0xC));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AF748);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5AF748); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AF5E0, 0x5AF748);
                eax = self.m.r32(edi);
                let addo = ebp;
                { let v = (self.m.r32(eax.wrapping_add(0xC)).wrapping_add(ebp)); self.m.w32(eax.wrapping_add(0xC), v); }
                fl_a = self.m.r32(eax.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(edi);
                fl_a = self.m.r32(eax.wrapping_add(0x10)); fl_b = ebp;
                { let v = (self.m.r32(eax.wrapping_add(0x10)).wrapping_sub(ebp)); self.m.w32(eax.wrapping_add(0x10), v); }
                eax = self.m.r32(edi);
                let addo = ebp;
                { let v = (self.m.r32(eax.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(eax.wrapping_add(0x14), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = addo;
                let addo = ebp;
                { let v = (self.m.r32(edi.wrapping_add(0x5C)).wrapping_add(ebp)); self.m.w32(edi.wrapping_add(0x5C), v); }
                fl_a = self.m.r32(edi.wrapping_add(0x5C)); fl_b = addo;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = ebx; fl_b = ebp;
                ebx = ebx.wrapping_sub(ebp);
                pc = 0x5AF75F;
                continue;
            }
            0x5AF75F => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x5AF77F; continue; }
                pc = 0x5AF763;
                continue;
            }
            0x5AF763 => {
                esi = self.m.r32(edi);
                eax = self.m.r32(esi.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AF770);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5af1b0(&mut r) { self.gen_bt.push(0x5AF770); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AF5E0, 0x5AF770);
                eax = self.m.r32(edi);
                let addo = ebx;
                { let v = (self.m.r32(eax.wrapping_add(0xC)).wrapping_add(ebx)); self.m.w32(eax.wrapping_add(0xC), v); }
                fl_a = self.m.r32(eax.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(edi);
                fl_a = self.m.r32(eax.wrapping_add(0x10)); fl_b = ebx;
                { let v = (self.m.r32(eax.wrapping_add(0x10)).wrapping_sub(ebx)); self.m.w32(eax.wrapping_add(0x10), v); }
                eax = self.m.r32(edi);
                let addo = ebx;
                { let v = (self.m.r32(eax.wrapping_add(0x14)).wrapping_add(ebx)); self.m.w32(eax.wrapping_add(0x14), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = addo;
                pc = 0x5AF77F;
                continue;
            }
            0x5AF77F => {
                fl_a = self.m.r32(esp.wrapping_add(0x24)); fl_b = 0;
                esi = self.m.r32(esp.wrapping_add(0x1C));
                if fl_a == fl_b { pc = 0x5AF611; continue; }
                pc = 0x5AF78E;
                continue;
            }
            0x5AF78E => {
                eax = self.m.r32(edi);
                fl_a = esi; fl_b = self.m.r32(eax.wrapping_add(4));
                esi = esi.wrapping_sub(self.m.r32(eax.wrapping_add(4)));
                if fl_a == fl_b { pc = 0x5AF833; continue; }
                pc = 0x5AF799;
                continue;
            }
            0x5AF799 => {
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = esi; fl_b = ecx;
                if fl_a < fl_b { pc = 0x5AF7C4; continue; }
                pc = 0x5AF7A0;
                continue;
            }
            0x5AF7A0 => {
                self.m.w32(edi.wrapping_add(0x16B0), (2));
                edx = self.m.r32(eax);
                eax = self.m.r32(edi.wrapping_add(0x38));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = edx; fl_b = ecx;
                edx = edx.wrapping_sub(ecx);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AF7B9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5AF7B9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AF5E0, 0x5AF7B9);
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(edi.wrapping_add(0x6C), (ecx));
                pc = 0x5AF814;
                continue;
            }
            0x5AF7C4 => {
                eax = self.m.r32(edi.wrapping_add(0x6C));
                edx = self.m.r32(edi.wrapping_add(0x3C));
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                fl_a = edx; fl_b = esi;
                if fl_a > fl_b { pc = 0x5AF7FA; continue; }
                pc = 0x5AF7D0;
                continue;
            }
            0x5AF7D0 => {
                edx = self.m.r32(edi.wrapping_add(0x38));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(0x6C), (eax));
                eax = edx.wrapping_add(ecx.wrapping_mul(1));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AF7E3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5AF7E3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AF5E0, 0x5AF7E3);
                eax = self.m.r32(edi.wrapping_add(0x16B0));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = 2;
                if fl_a >= fl_b { pc = 0x5AF7FA; continue; }
                pc = 0x5AF7F1;
                continue;
            }
            0x5AF7F1 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                self.m.w32(edi.wrapping_add(0x16B0), (eax));
                pc = 0x5AF7FA;
                continue;
            }
            0x5AF7FA => {
                ecx = self.m.r32(edi);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edi.wrapping_add(0x38));
                let addo = self.m.r32(edi.wrapping_add(0x6C));
                eax = eax.wrapping_add(self.m.r32(edi.wrapping_add(0x6C)));
                fl_a = eax; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = edx; fl_b = esi;
                edx = edx.wrapping_sub(esi);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AF80E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5AF80E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AF5E0, 0x5AF80E);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                let addo = esi;
                { let v = (self.m.r32(edi.wrapping_add(0x6C)).wrapping_add(esi)); self.m.w32(edi.wrapping_add(0x6C), v); }
                fl_a = self.m.r32(edi.wrapping_add(0x6C)); fl_b = addo;
                pc = 0x5AF814;
                continue;
            }
            0x5AF814 => {
                ecx = self.m.r32(edi.wrapping_add(0x6C));
                eax = self.m.r32(edi.wrapping_add(0x2C));
                self.m.w32(edi.wrapping_add(0x5C), (ecx));
                ecx = self.m.r32(edi.wrapping_add(0x16B4));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_a = esi; fl_b = eax;
                if fl_a > fl_b { pc = 0x5AF82B; continue; }
                pc = 0x5AF829;
                continue;
            }
            0x5AF829 => {
                eax = esi;
                pc = 0x5AF82B;
                continue;
            }
            0x5AF82B => {
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                self.m.w32(edi.wrapping_add(0x16B4), (ecx));
                pc = 0x5AF833;
                continue;
            }
            0x5AF833 => {
                eax = self.m.r32(edi.wrapping_add(0x6C));
                fl_a = self.m.r32(edi.wrapping_add(0x16C0)); fl_b = eax;
                if fl_a >= fl_b { pc = 0x5AF844; continue; }
                pc = 0x5AF83E;
                continue;
            }
            0x5AF83E => {
                self.m.w32(edi.wrapping_add(0x16C0), (eax));
                pc = 0x5AF844;
                continue;
            }
            0x5AF844 => {
                fl_a = self.m.r32(esp.wrapping_add(0x24)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5AF85A; continue; }
                pc = 0x5AF84B;
                continue;
            }
            0x5AF84B => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 3;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5AF85A => {
                ecx = self.m.r32(esp.wrapping_add(0x28));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5AF883; continue; }
                pc = 0x5AF862;
                continue;
            }
            0x5AF862 => {
                fl_a = ecx; fl_b = 4;
                if fl_a == fl_b { pc = 0x5AF883; continue; }
                pc = 0x5AF867;
                continue;
            }
            0x5AF867 => {
                edx = self.m.r32(edi);
                fl_a = self.m.r32(edx.wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5AF883; continue; }
                pc = 0x5AF86F;
                continue;
            }
            0x5AF86F => {
                fl_a = eax; fl_b = self.m.r32(edi.wrapping_add(0x5C));
                if fl_a != fl_b { pc = 0x5AF883; continue; }
                pc = 0x5AF874;
                continue;
            }
            0x5AF874 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5AF883 => {
                ebx = self.m.r32(edi.wrapping_add(0x3C));
                ecx = self.m.r32(edi);
                fl_a = ebx; fl_b = eax;
                ebx = ebx.wrapping_sub(eax);
                fl_a = ebx; fl_b = 1;
                ebx = ebx.wrapping_sub(1);
                fl_a = self.m.r32(ecx.wrapping_add(4)); fl_b = ebx;
                if fl_a <= fl_b { pc = 0x5AF8CD; continue; }
                pc = 0x5AF892;
                continue;
            }
            0x5AF892 => {
                ecx = self.m.r32(edi.wrapping_add(0x5C));
                edx = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = ecx; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5AF8CD; continue; }
                pc = 0x5AF89C;
                continue;
            }
            0x5AF89C => {
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                self.m.w32(edi.wrapping_add(0x5C), (ecx));
                ecx = self.m.r32(edi.wrapping_add(0x38));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(0x6C), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AF8B3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5AF8B3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AF5E0, 0x5AF8B3);
                eax = self.m.r32(edi.wrapping_add(0x16B0));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = 2;
                if fl_a >= fl_b { pc = 0x5AF8CA; continue; }
                pc = 0x5AF8C1;
                continue;
            }
            0x5AF8C1 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                self.m.w32(edi.wrapping_add(0x16B0), (eax));
                pc = 0x5AF8CA;
                continue;
            }
            0x5AF8CA => {
                let addo = self.m.r32(edi.wrapping_add(0x2C));
                ebx = ebx.wrapping_add(self.m.r32(edi.wrapping_add(0x2C)));
                fl_a = ebx; fl_b = addo;
                pc = 0x5AF8CD;
                continue;
            }
            0x5AF8CD => {
                edx = self.m.r32(edi);
                eax = self.m.r32(edx.wrapping_add(4));
                fl_a = ebx; fl_b = eax;
                if fl_a <= fl_b { pc = 0x5AF8D8; continue; }
                pc = 0x5AF8D6;
                continue;
            }
            0x5AF8D6 => {
                ebx = eax;
                pc = 0x5AF8D8;
                continue;
            }
            0x5AF8D8 => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x5AF8EF; continue; }
                pc = 0x5AF8DC;
                continue;
            }
            0x5AF8DC => {
                eax = self.m.r32(edi.wrapping_add(0x38));
                let addo = self.m.r32(edi.wrapping_add(0x6C));
                eax = eax.wrapping_add(self.m.r32(edi.wrapping_add(0x6C)));
                fl_a = eax; fl_b = addo;
                ecx = ebx;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AF8EC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5af1b0(&mut r) { self.gen_bt.push(0x5AF8EC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AF5E0, 0x5AF8EC);
                let addo = ebx;
                { let v = (self.m.r32(edi.wrapping_add(0x6C)).wrapping_add(ebx)); self.m.w32(edi.wrapping_add(0x6C), v); }
                fl_a = self.m.r32(edi.wrapping_add(0x6C)); fl_b = addo;
                pc = 0x5AF8EF;
                continue;
            }
            0x5AF8EF => {
                edx = self.m.r32(edi.wrapping_add(0x6C));
                fl_a = self.m.r32(edi.wrapping_add(0x16C0)); fl_b = edx;
                if fl_a >= fl_b { pc = 0x5AF900; continue; }
                pc = 0x5AF8FA;
                continue;
            }
            0x5AF8FA => {
                self.m.w32(edi.wrapping_add(0x16C0), (edx));
                pc = 0x5AF900;
                continue;
            }
            0x5AF900 => {
                eax = self.m.r32(edi.wrapping_add(0x16BC));
                ecx = self.m.r32(edi.wrapping_add(0xC));
                let addo = 0x2A;
                eax = eax.wrapping_add(0x2A);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_a = ecx; fl_b = 0xFFFF;
                if fl_a <= fl_b { pc = 0x5AF91E; continue; }
                pc = 0x5AF919;
                continue;
            }
            0x5AF919 => {
                ecx = 0xFFFF;
                pc = 0x5AF91E;
                continue;
            }
            0x5AF91E => {
                ebp = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = ecx; fl_b = ebp;
                if fl_a > fl_b { pc = 0x5AF927; continue; }
                pc = 0x5AF925;
                continue;
            }
            0x5AF925 => {
                ebp = ecx;
                pc = 0x5AF927;
                continue;
            }
            0x5AF927 => {
                esi = self.m.r32(edi.wrapping_add(0x5C));
                fl_a = edx; fl_b = esi;
                edx = edx.wrapping_sub(esi);
                eax = edx;
                fl_a = eax; fl_b = ebp;
                if fl_a >= fl_b { pc = 0x5AF952; continue; }
                pc = 0x5AF932;
                continue;
            }
            0x5AF932 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5AF93D; continue; }
                pc = 0x5AF936;
                continue;
            }
            0x5AF936 => {
                fl_a = self.m.r32(esp.wrapping_add(0x28)); fl_b = 4;
                if fl_a != fl_b { pc = 0x5AF999; continue; }
                pc = 0x5AF93D;
                continue;
            }
            0x5AF93D => {
                fl_a = self.m.r32(esp.wrapping_add(0x28)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5AF999; continue; }
                pc = 0x5AF944;
                continue;
            }
            0x5AF944 => {
                edx = self.m.r32(edi);
                fl_a = self.m.r32(edx.wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5AF999; continue; }
                pc = 0x5AF94C;
                continue;
            }
            0x5AF94C => {
                fl_a = eax; fl_b = ecx;
                if fl_a > fl_b { pc = 0x5AF999; continue; }
                pc = 0x5AF950;
                continue;
            }
            0x5AF950 => {
                pc = 0x5AF958;
                continue;
            }
            0x5AF952 => {
                fl_a = eax; fl_b = ecx;
                ebx = ecx;
                if fl_a > fl_b { pc = 0x5AF95A; continue; }
                pc = 0x5AF958;
                continue;
            }
            0x5AF958 => {
                ebx = eax;
                pc = 0x5AF95A;
                continue;
            }
            0x5AF95A => {
                fl_a = self.m.r32(esp.wrapping_add(0x28)); fl_b = 4;
                if fl_a != fl_b { pc = 0x5AF975; continue; }
                pc = 0x5AF961;
                continue;
            }
            0x5AF961 => {
                ecx = self.m.r32(edi);
                fl_a = self.m.r32(ecx.wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5AF975; continue; }
                pc = 0x5AF969;
                continue;
            }
            0x5AF969 => {
                fl_a = ebx; fl_b = eax;
                self.m.w32(esp.wrapping_add(0x24), (1));
                if fl_a == fl_b { pc = 0x5AF97D; continue; }
                pc = 0x5AF975;
                continue;
            }
            0x5AF975 => {
                self.m.w32(esp.wrapping_add(0x24), (0));
                pc = 0x5AF97D;
                continue;
            }
            0x5AF97D => {
                edx = self.m.r32(edi.wrapping_add(0x38));
                eax = self.m.r32(esp.wrapping_add(0x24));
                let addo = esi;
                edx = edx.wrapping_add(esi);
                fl_a = edx; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AF98F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b2180(&mut r) { self.gen_bt.push(0x5AF98F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AF5E0, 0x5AF98F);
                let addo = ebx;
                { let v = (self.m.r32(edi.wrapping_add(0x5C)).wrapping_add(ebx)); self.m.w32(edi.wrapping_add(0x5C), v); }
                fl_a = self.m.r32(edi.wrapping_add(0x5C)); fl_b = addo;
                edi = self.m.r32(edi);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5AF999);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ae8f0(&mut r) { self.gen_bt.push(0x5AF999); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5AF5E0, 0x5AF999);
                pc = 0x5AF999;
                continue;
            }
            0x5AF999 => {
                eax = self.m.r32(esp.wrapping_add(0x24));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = eax & 2;
                fl_a = eax; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

}
