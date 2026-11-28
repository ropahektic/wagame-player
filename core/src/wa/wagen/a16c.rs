//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x5b01b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5b01b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5B01B0, 0);
        let mut pc = 0x5B01B0u32;
        loop {
            match pc {
            0x5B01B0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5B01B3;
                continue;
            }
            0x5B01B3 => {
                ebx = self.m.r32(esi.wrapping_add(0x74));
                fl_a = ebx; fl_b = 0x102;
                if fl_a > fl_b { pc = 0x5B01E3; continue; }
                pc = 0x5B01BE;
                continue;
            }
            0x5B01BE => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5B01C5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5af450(&mut r) { self.gen_bt.push(0x5B01C5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5B01B0, 0x5B01C5);
                ebx = self.m.r32(esi.wrapping_add(0x74));
                fl_a = ebx; fl_b = 0x102;
                if fl_a > fl_b { pc = 0x5B01DB; continue; }
                pc = 0x5B01D0;
                continue;
            }
            0x5B01D0 => {
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5B03EF; continue; }
                pc = 0x5B01DB;
                continue;
            }
            0x5B01DB => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x5B03F7; continue; }
                pc = 0x5B01E3;
                continue;
            }
            0x5B01E3 => {
                fl_a = ebx; fl_b = 3;
                self.m.w32(esi.wrapping_add(0x60), (0));
                if fl_a < fl_b { pc = 0x5B029F; continue; }
                pc = 0x5B01F3;
                continue;
            }
            0x5B01F3 => {
                eax = self.m.r32(esi.wrapping_add(0x6C));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5B029F; continue; }
                pc = 0x5B01FE;
                continue;
            }
            0x5B01FE => {
                ecx = self.m.r32(esi.wrapping_add(0x38));
                edx = ecx.wrapping_add(eax.wrapping_mul(1));
                ecx = (self.m.r8(edx.wrapping_sub(1)) as u32);
                eax = edx.wrapping_sub(1);
                edi = 1;
                ebp = (self.m.r8(eax.wrapping_add(edi.wrapping_mul(1))) as u32);
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = ebp;
                if fl_a != fl_b { pc = 0x5B02A4; continue; }
                pc = 0x5B021E;
                continue;
            }
            0x5B021E => {
                ebp = (self.m.r8(eax.wrapping_add(edi.wrapping_mul(1))) as u32);
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = ebp;
                if fl_a != fl_b { pc = 0x5B02A4; continue; }
                pc = 0x5B0228;
                continue;
            }
            0x5B0228 => {
                ebp = (self.m.r8(eax.wrapping_add(edi.wrapping_mul(1))) as u32);
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = ebp;
                if fl_a != fl_b { pc = 0x5B02A4; continue; }
                pc = 0x5B0232;
                continue;
            }
            0x5B0232 => {
                let addo = 0x102;
                edx = edx.wrapping_add(0x102);
                fl_a = edx; fl_b = addo;
                pc = 0x5B0238;
                continue;
            }
            0x5B0238 => {
                ebp = (self.m.r8(eax.wrapping_add(edi.wrapping_mul(1))) as u32);
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = ebp;
                if fl_a != fl_b { pc = 0x5B028C; continue; }
                pc = 0x5B0242;
                continue;
            }
            0x5B0242 => {
                ebp = (self.m.r8(eax.wrapping_add(edi.wrapping_mul(1))) as u32);
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = ebp;
                if fl_a != fl_b { pc = 0x5B028C; continue; }
                pc = 0x5B024C;
                continue;
            }
            0x5B024C => {
                ebp = (self.m.r8(eax.wrapping_add(edi.wrapping_mul(1))) as u32);
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = ebp;
                if fl_a != fl_b { pc = 0x5B028C; continue; }
                pc = 0x5B0256;
                continue;
            }
            0x5B0256 => {
                ebp = (self.m.r8(eax.wrapping_add(edi.wrapping_mul(1))) as u32);
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = ebp;
                if fl_a != fl_b { pc = 0x5B028C; continue; }
                pc = 0x5B0260;
                continue;
            }
            0x5B0260 => {
                ebp = (self.m.r8(eax.wrapping_add(edi.wrapping_mul(1))) as u32);
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = ebp;
                if fl_a != fl_b { pc = 0x5B028C; continue; }
                pc = 0x5B026A;
                continue;
            }
            0x5B026A => {
                ebp = (self.m.r8(eax.wrapping_add(edi.wrapping_mul(1))) as u32);
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = ebp;
                if fl_a != fl_b { pc = 0x5B028C; continue; }
                pc = 0x5B0274;
                continue;
            }
            0x5B0274 => {
                ebp = (self.m.r8(eax.wrapping_add(edi.wrapping_mul(1))) as u32);
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = ebp;
                if fl_a != fl_b { pc = 0x5B028C; continue; }
                pc = 0x5B027E;
                continue;
            }
            0x5B027E => {
                ebp = (self.m.r8(eax.wrapping_add(edi.wrapping_mul(1))) as u32);
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = ebp;
                if fl_a != fl_b { pc = 0x5B028C; continue; }
                pc = 0x5B0288;
                continue;
            }
            0x5B0288 => {
                fl_a = eax; fl_b = edx;
                if fl_a < fl_b { pc = 0x5B0238; continue; }
                pc = 0x5B028C;
                continue;
            }
            0x5B028C => {
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = 0x102;
                eax = eax.wrapping_add(0x102);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = ebx;
                self.m.w32(esi.wrapping_add(0x60), (eax));
                if fl_a <= fl_b { pc = 0x5B02A4; continue; }
                pc = 0x5B029A;
                continue;
            }
            0x5B029A => {
                self.m.w32(esi.wrapping_add(0x60), (ebx));
                pc = 0x5B02A4;
                continue;
            }
            0x5B029F => {
                edi = 1;
                pc = 0x5B02A4;
                continue;
            }
            0x5B02A4 => {
                fl_a = self.m.r32(esi.wrapping_add(0x60)); fl_b = 3;
                edx = self.m.r32(esi.wrapping_add(0x16A0));
                if fl_a < fl_b { pc = 0x5B031B; continue; }
                pc = 0x5B02B0;
                continue;
            }
            0x5B02B0 => {
                eax = (eax & !0xFF) | (((self.m.r8(esi.wrapping_add(0x60)) as u32)) & 0xFF);
                ecx = self.m.r32(esi.wrapping_add(0x16A4));
                self.m.w16(ecx.wrapping_add(edx.wrapping_mul(2)), ((edi & 0xFFFF)) as u16);
                ecx = self.m.r32(esi.wrapping_add(0x16A0));
                edx = self.m.r32(esi.wrapping_add(0x1698));
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((3) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF).wrapping_sub(3)) & 0xFF);
                self.m.w8(edx.wrapping_add(ecx.wrapping_mul(1)), ((eax & 0xFF)) as u8);
                let addo = edi;
                { let v = (self.m.r32(esi.wrapping_add(0x16A0)).wrapping_add(edi)); self.m.w32(esi.wrapping_add(0x16A0), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x16A0)); fl_b = addo;
                edx = (eax & 0xFF);
                eax = (self.m.r8(edx.wrapping_add(0x645CF8)) as u32);
                let addo = (((edi & 0xFFFF)) & 0xFFFF);
                { let v = ((self.m.r16(esi.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x498)) as u32).wrapping_add((edi & 0xFFFF))) as u16; self.m.w16(esi.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x498), v); }
                fl_a = (((self.m.r16(esi.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x498)) as u32)) & 0xFFFF); fl_b = addo;
                let addo = (((edi & 0xFFFF)) & 0xFFFF);
                { let v = ((self.m.r16(esi.wrapping_add(0x988)) as u32).wrapping_add((edi & 0xFFFF))) as u16; self.m.w16(esi.wrapping_add(0x988), v); }
                fl_a = (((self.m.r16(esi.wrapping_add(0x988)) as u32)) & 0xFFFF); fl_b = addo;
                ecx = self.m.r32(esi.wrapping_add(0x169C));
                eax = esi.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x498);
                eax = self.m.r32(esi.wrapping_add(0x60));
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x16A0)); fl_b = ecx;
                self.m.w32(esi.wrapping_add(0x60), (0));
                edx = (edx & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                fl_a = self.m.r32(esi.wrapping_add(0x74)); fl_b = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x74)).wrapping_sub(eax)); self.m.w32(esi.wrapping_add(0x74), v); }
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x6C)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x6C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x6C)); fl_b = addo;
                ecx = edx;
                pc = 0x5B0371;
                continue;
            }
            0x5B031B => {
                ecx = self.m.r32(esi.wrapping_add(0x6C));
                eax = self.m.r32(esi.wrapping_add(0x38));
                eax = (eax & !0xFF) | (((self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                ecx = self.m.r32(esi.wrapping_add(0x16A4));
                self.m.w16(ecx.wrapping_add(edx.wrapping_mul(2)), (0) as u16);
                ecx = self.m.r32(esi.wrapping_add(0x16A0));
                edx = self.m.r32(esi.wrapping_add(0x1698));
                self.m.w8(edx.wrapping_add(ecx.wrapping_mul(1)), ((eax & 0xFF)) as u8);
                let addo = edi;
                { let v = (self.m.r32(esi.wrapping_add(0x16A0)).wrapping_add(edi)); self.m.w32(esi.wrapping_add(0x16A0), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x16A0)); fl_b = addo;
                edx = (eax & 0xFF);
                let addo = (((edi & 0xFFFF)) & 0xFFFF);
                { let v = ((self.m.r16(esi.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x94)) as u32).wrapping_add((edi & 0xFFFF))) as u16; self.m.w16(esi.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x94), v); }
                fl_a = (((self.m.r16(esi.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x94)) as u32)) & 0xFFFF); fl_b = addo;
                eax = esi.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x94);
                eax = self.m.r32(esi.wrapping_add(0x169C));
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x16A0)); fl_b = eax;
                ecx = (ecx & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(esi.wrapping_add(0x74)).wrapping_add(0xFFFFFFFF)); self.m.w32(esi.wrapping_add(0x74), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x74)); fl_b = addo;
                let addo = edi;
                { let v = (self.m.r32(esi.wrapping_add(0x6C)).wrapping_add(edi)); self.m.w32(esi.wrapping_add(0x6C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x6C)); fl_b = addo;
                pc = 0x5B0371;
                continue;
            }
            0x5B0371 => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5B01B3; continue; }
                pc = 0x5B0379;
                continue;
            }
            0x5B0379 => {
                ecx = self.m.r32(esi.wrapping_add(0x5C));
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x5B0387; continue; }
                pc = 0x5B0380;
                continue;
            }
            0x5B0380 => {
                eax = self.m.r32(esi.wrapping_add(0x38));
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                pc = 0x5B0389;
                continue;
            }
            0x5B0387 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5B0389;
                continue;
            }
            0x5B0389 => {
                edx = self.m.r32(esi.wrapping_add(0x6C));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = edx; fl_b = ecx;
                edx = edx.wrapping_sub(ecx);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5B0399);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b2260(&mut r) { self.gen_bt.push(0x5B0399); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5B01B0, 0x5B0399);
                eax = self.m.r32(esi.wrapping_add(0x6C));
                edi = self.m.r32(esi);
                self.m.w32(esi.wrapping_add(0x5C), (eax));
                ebp = self.m.r32(edi.wrapping_add(0x1C));
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5B03AB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b28e0(&mut r) { self.gen_bt.push(0x5B03AB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5B01B0, 0x5B03AB);
                ebx = self.m.r32(ebp.wrapping_add(0x14));
                eax = self.m.r32(edi.wrapping_add(0x10));
                fl_a = ebx; fl_b = eax;
                if fl_a <= fl_b { pc = 0x5B03B7; continue; }
                pc = 0x5B03B5;
                continue;
            }
            0x5B03B5 => {
                ebx = eax;
                pc = 0x5B03B7;
                continue;
            }
            0x5B03B7 => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x5B03E3; continue; }
                pc = 0x5B03BB;
                continue;
            }
            0x5B03BB => {
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                edx = self.m.r32(edi.wrapping_add(0xC));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5B03C9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5B03C9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5B01B0, 0x5B03C9);
                let addo = ebx;
                { let v = (self.m.r32(edi.wrapping_add(0xC)).wrapping_add(ebx)); self.m.w32(edi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(edi.wrapping_add(0xC)); fl_b = addo;
                let addo = ebx;
                { let v = (self.m.r32(ebp.wrapping_add(0x10)).wrapping_add(ebx)); self.m.w32(ebp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = addo;
                let addo = ebx;
                { let v = (self.m.r32(edi.wrapping_add(0x14)).wrapping_add(ebx)); self.m.w32(edi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(edi.wrapping_add(0x14)); fl_b = addo;
                fl_a = self.m.r32(edi.wrapping_add(0x10)); fl_b = ebx;
                { let v = (self.m.r32(edi.wrapping_add(0x10)).wrapping_sub(ebx)); self.m.w32(edi.wrapping_add(0x10), v); }
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = self.m.r32(ebp.wrapping_add(0x14)); fl_b = ebx;
                { let v = (self.m.r32(ebp.wrapping_add(0x14)).wrapping_sub(ebx)); self.m.w32(ebp.wrapping_add(0x14), v); }
                if fl_a != fl_b { pc = 0x5B03E3; continue; }
                pc = 0x5B03DD;
                continue;
            }
            0x5B03DD => {
                eax = self.m.r32(ebp.wrapping_add(8));
                self.m.w32(ebp.wrapping_add(0x10), (eax));
                pc = 0x5B03E3;
                continue;
            }
            0x5B03E3 => {
                ecx = self.m.r32(esi);
                fl_a = self.m.r32(ecx.wrapping_add(0x10)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5B01B3; continue; }
                pc = 0x5B03EF;
                continue;
            }
            0x5B03EF => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5B03F7 => {
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 4;
                self.m.w32(esi.wrapping_add(0x16B4), (0));
                if fl_a != fl_b { pc = 0x5B0448; continue; }
                pc = 0x5B0408;
                continue;
            }
            0x5B0408 => {
                ecx = self.m.r32(esi.wrapping_add(0x5C));
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x5B0416; continue; }
                pc = 0x5B040F;
                continue;
            }
            0x5B040F => {
                eax = self.m.r32(esi.wrapping_add(0x38));
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                pc = 0x5B0418;
                continue;
            }
            0x5B0416 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5B0418;
                continue;
            }
            0x5B0418 => {
                edx = self.m.r32(esi.wrapping_add(0x6C));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = edx; fl_b = ecx;
                edx = edx.wrapping_sub(ecx);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5B0428);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b2260(&mut r) { self.gen_bt.push(0x5B0428); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5B01B0, 0x5B0428);
                eax = self.m.r32(esi.wrapping_add(0x6C));
                edi = self.m.r32(esi);
                self.m.w32(esi.wrapping_add(0x5C), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5B0435);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ae8f0(&mut r) { self.gen_bt.push(0x5B0435); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5B01B0, 0x5B0435);
                ecx = self.m.r32(esi);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0x10)); fl_b = eax;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 2;
                eax = eax.wrapping_add(2);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5B0448 => {
                fl_a = self.m.r32(esi.wrapping_add(0x16A0)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5B048A; continue; }
                pc = 0x5B0451;
                continue;
            }
            0x5B0451 => {
                ecx = self.m.r32(esi.wrapping_add(0x5C));
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x5B045F; continue; }
                pc = 0x5B0458;
                continue;
            }
            0x5B0458 => {
                eax = self.m.r32(esi.wrapping_add(0x38));
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                pc = 0x5B0461;
                continue;
            }
            0x5B045F => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5B0461;
                continue;
            }
            0x5B0461 => {
                edx = self.m.r32(esi.wrapping_add(0x6C));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = edx; fl_b = ecx;
                edx = edx.wrapping_sub(ecx);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5B0471);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b2260(&mut r) { self.gen_bt.push(0x5B0471); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5B01B0, 0x5B0471);
                eax = self.m.r32(esi.wrapping_add(0x6C));
                edi = self.m.r32(esi);
                self.m.w32(esi.wrapping_add(0x5C), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5B047E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ae8f0(&mut r) { self.gen_bt.push(0x5B047E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5B01B0, 0x5B047E);
                ecx = self.m.r32(esi);
                fl_a = self.m.r32(ecx.wrapping_add(0x10)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5B03EF; continue; }
                pc = 0x5B048A;
                continue;
            }
            0x5B048A => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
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

    /// WA 0x5b04a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5b04a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5B04A0, 0);
        let mut pc = 0x5B04A0u32;
        loop {
            match pc {
            0x5B04A0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5B04A3;
                continue;
            }
            0x5B04A3 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x74)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5B04BA; continue; }
                pc = 0x5B04AA;
                continue;
            }
            0x5B04AA => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5B04B1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5af450(&mut r) { self.gen_bt.push(0x5B04B1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5B04A0, 0x5B04B1);
                fl_a = self.m.r32(esi.wrapping_add(0x74)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x5B0596; continue; }
                pc = 0x5B04BA;
                continue;
            }
            0x5B04BA => {
                eax = self.m.r32(esi.wrapping_add(0x6C));
                ecx = self.m.r32(esi.wrapping_add(0x38));
                edx = self.m.r32(esi.wrapping_add(0x16A0));
                self.m.w32(esi.wrapping_add(0x60), (ebx));
                eax = (eax & !0xFF) | (((self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                ecx = self.m.r32(esi.wrapping_add(0x16A4));
                self.m.w16(ecx.wrapping_add(edx.wrapping_mul(2)), ((ebx & 0xFFFF)) as u16);
                ecx = self.m.r32(esi.wrapping_add(0x16A0));
                edx = self.m.r32(esi.wrapping_add(0x1698));
                self.m.w8(edx.wrapping_add(ecx.wrapping_mul(1)), ((eax & 0xFF)) as u8);
                edx = (eax & 0xFF);
                ecx = 1;
                let addo = ecx;
                { let v = (self.m.r32(esi.wrapping_add(0x16A0)).wrapping_add(ecx)); self.m.w32(esi.wrapping_add(0x16A0), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x16A0)); fl_b = addo;
                let addo = (((ecx & 0xFFFF)) & 0xFFFF);
                { let v = ((self.m.r16(esi.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x94)) as u32).wrapping_add((ecx & 0xFFFF))) as u16; self.m.w16(esi.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x94), v); }
                fl_a = (((self.m.r16(esi.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x94)) as u32)) & 0xFFFF); fl_b = addo;
                let addo = ecx;
                { let v = (self.m.r32(esi.wrapping_add(0x6C)).wrapping_add(ecx)); self.m.w32(esi.wrapping_add(0x6C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x6C)); fl_b = addo;
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(esi.wrapping_add(0x74)).wrapping_add(0xFFFFFFFF)); self.m.w32(esi.wrapping_add(0x74), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x74)); fl_b = addo;
                eax = esi.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x94);
                edx = self.m.r32(esi.wrapping_add(0x169C));
                eax = self.m.r32(esi.wrapping_add(0x6C));
                fl_a = edx; fl_b = ecx;
                edx = edx.wrapping_sub(ecx);
                fl_a = self.m.r32(esi.wrapping_add(0x16A0)); fl_b = edx;
                if fl_a != fl_b { pc = 0x5B04A3; continue; }
                pc = 0x5B051C;
                continue;
            }
            0x5B051C => {
                edx = self.m.r32(esi.wrapping_add(0x5C));
                fl_a = edx; fl_b = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5B052A; continue; }
                pc = 0x5B0523;
                continue;
            }
            0x5B0523 => {
                ecx = self.m.r32(esi.wrapping_add(0x38));
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                pc = 0x5B052C;
                continue;
            }
            0x5B052A => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5B052C;
                continue;
            }
            0x5B052C => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5B0538);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b2260(&mut r) { self.gen_bt.push(0x5B0538); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5B04A0, 0x5B0538);
                eax = self.m.r32(esi.wrapping_add(0x6C));
                edi = self.m.r32(esi);
                self.m.w32(esi.wrapping_add(0x5C), (eax));
                ebx = self.m.r32(edi.wrapping_add(0x1C));
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5B054A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b28e0(&mut r) { self.gen_bt.push(0x5B054A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5B04A0, 0x5B054A);
                ebp = self.m.r32(ebx.wrapping_add(0x14));
                eax = self.m.r32(edi.wrapping_add(0x10));
                fl_a = ebp; fl_b = eax;
                if fl_a <= fl_b { pc = 0x5B0556; continue; }
                pc = 0x5B0554;
                continue;
            }
            0x5B0554 => {
                ebp = eax;
                pc = 0x5B0556;
                continue;
            }
            0x5B0556 => {
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x5B0582; continue; }
                pc = 0x5B055A;
                continue;
            }
            0x5B055A => {
                ecx = self.m.r32(ebx.wrapping_add(0x10));
                edx = self.m.r32(edi.wrapping_add(0xC));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5B0568);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5B0568); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5B04A0, 0x5B0568);
                let addo = ebp;
                { let v = (self.m.r32(edi.wrapping_add(0xC)).wrapping_add(ebp)); self.m.w32(edi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(edi.wrapping_add(0xC)); fl_b = addo;
                let addo = ebp;
                { let v = (self.m.r32(ebx.wrapping_add(0x10)).wrapping_add(ebp)); self.m.w32(ebx.wrapping_add(0x10), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x10)); fl_b = addo;
                let addo = ebp;
                { let v = (self.m.r32(edi.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(edi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(edi.wrapping_add(0x14)); fl_b = addo;
                fl_a = self.m.r32(edi.wrapping_add(0x10)); fl_b = ebp;
                { let v = (self.m.r32(edi.wrapping_add(0x10)).wrapping_sub(ebp)); self.m.w32(edi.wrapping_add(0x10), v); }
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = self.m.r32(ebx.wrapping_add(0x14)); fl_b = ebp;
                { let v = (self.m.r32(ebx.wrapping_add(0x14)).wrapping_sub(ebp)); self.m.w32(ebx.wrapping_add(0x14), v); }
                if fl_a != fl_b { pc = 0x5B0582; continue; }
                pc = 0x5B057C;
                continue;
            }
            0x5B057C => {
                eax = self.m.r32(ebx.wrapping_add(8));
                self.m.w32(ebx.wrapping_add(0x10), (eax));
                pc = 0x5B0582;
                continue;
            }
            0x5B0582 => {
                ecx = self.m.r32(esi);
                fl_a = self.m.r32(ecx.wrapping_add(0x10)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5B04A3; continue; }
                pc = 0x5B058E;
                continue;
            }
            0x5B058E => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5B0596 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5B058E; continue; }
                pc = 0x5B059E;
                continue;
            }
            0x5B059E => {
                fl_a = eax; fl_b = 4;
                self.m.w32(esi.wrapping_add(0x16B4), (ebx));
                if fl_a != fl_b { pc = 0x5B05E9; continue; }
                pc = 0x5B05A9;
                continue;
            }
            0x5B05A9 => {
                ecx = self.m.r32(esi.wrapping_add(0x5C));
                fl_a = ecx; fl_b = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5B05B7; continue; }
                pc = 0x5B05B0;
                continue;
            }
            0x5B05B0 => {
                eax = self.m.r32(esi.wrapping_add(0x38));
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                pc = 0x5B05B9;
                continue;
            }
            0x5B05B7 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5B05B9;
                continue;
            }
            0x5B05B9 => {
                edx = self.m.r32(esi.wrapping_add(0x6C));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = edx; fl_b = ecx;
                edx = edx.wrapping_sub(ecx);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5B05C9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b2260(&mut r) { self.gen_bt.push(0x5B05C9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5B04A0, 0x5B05C9);
                eax = self.m.r32(esi.wrapping_add(0x6C));
                edi = self.m.r32(esi);
                self.m.w32(esi.wrapping_add(0x5C), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5B05D6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ae8f0(&mut r) { self.gen_bt.push(0x5B05D6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5B04A0, 0x5B05D6);
                ecx = self.m.r32(esi);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0x10)); fl_b = ebx;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 2;
                eax = eax.wrapping_add(2);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5B05E9 => {
                fl_a = self.m.r32(esi.wrapping_add(0x16A0)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x5B0628; continue; }
                pc = 0x5B05F1;
                continue;
            }
            0x5B05F1 => {
                ecx = self.m.r32(esi.wrapping_add(0x5C));
                fl_a = ecx; fl_b = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5B05FF; continue; }
                pc = 0x5B05F8;
                continue;
            }
            0x5B05F8 => {
                eax = self.m.r32(esi.wrapping_add(0x38));
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                pc = 0x5B0601;
                continue;
            }
            0x5B05FF => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5B0601;
                continue;
            }
            0x5B0601 => {
                edx = self.m.r32(esi.wrapping_add(0x6C));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = edx; fl_b = ecx;
                edx = edx.wrapping_sub(ecx);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5B0610);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b2260(&mut r) { self.gen_bt.push(0x5B0610); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5B04A0, 0x5B0610);
                eax = self.m.r32(esi.wrapping_add(0x6C));
                edi = self.m.r32(esi);
                self.m.w32(esi.wrapping_add(0x5C), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5B061D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ae8f0(&mut r) { self.gen_bt.push(0x5B061D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5B04A0, 0x5B061D);
                ecx = self.m.r32(esi);
                fl_a = self.m.r32(ecx.wrapping_add(0x10)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x5B058E; continue; }
                pc = 0x5B0628;
                continue;
            }
            0x5B0628 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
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

    /// WA 0x5b0640 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5b0640(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5B0640, 0);
        let mut pc = 0x5B0640u32;
        loop {
            match pc {
            0x5B0640 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                fl_c = (edi >> (16 - 1)) & 1;
                edi = (edi >> (0x10 & 31));
                fl_a = edi; fl_b = 0;
                ecx = ecx & 0xFFFF;
                fl_a = ecx; fl_b = 0;
                fl_a = ebx; fl_b = 1;
                esi = eax;
                if fl_a != fl_b { pc = 0x5B068D; continue; }
                pc = 0x5B0659;
                continue;
            }
            0x5B0659 => {
                eax = (self.m.r8(esi) as u32);
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 0xFFF1;
                if fl_a < fl_b { pc = 0x5B066C; continue; }
                pc = 0x5B0666;
                continue;
            }
            0x5B0666 => {
                fl_a = ecx; fl_b = 0xFFF1;
                ecx = ecx.wrapping_sub(0xFFF1);
                pc = 0x5B066C;
                continue;
            }
            0x5B066C => {
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = 0xFFF1;
                if fl_a < fl_b { pc = 0x5B08A7; continue; }
                pc = 0x5B067A;
                continue;
            }
            0x5B067A => {
                fl_a = edi; fl_b = 0xFFF1;
                edi = edi.wrapping_sub(0xFFF1);
                eax = edi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5B068D => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5B069A; continue; }
                pc = 0x5B0691;
                continue;
            }
            0x5B0691 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi.wrapping_add(1);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5B069A => {
                fl_a = ebx; fl_b = 0x10;
                if fl_a >= fl_b { pc = 0x5B06E0; continue; }
                pc = 0x5B069F;
                continue;
            }
            0x5B069F => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x5B06B4; continue; }
                pc = 0x5B06A3;
                continue;
            }
            0x5B06A3 => {
                edx = (self.m.r8(esi) as u32);
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                fl_a = ebx; fl_b = 1;
                ebx = ebx.wrapping_sub(1);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a != 0 { pc = 0x5B06A3; continue; }
                pc = 0x5B06B4;
                continue;
            }
            0x5B06B4 => {
                fl_a = ecx; fl_b = 0xFFF1;
                if fl_a < fl_b { pc = 0x5B06C2; continue; }
                pc = 0x5B06BC;
                continue;
            }
            0x5B06BC => {
                fl_a = ecx; fl_b = 0xFFF1;
                ecx = ecx.wrapping_sub(0xFFF1);
                pc = 0x5B06C2;
                continue;
            }
            0x5B06C2 => {
                eax = 0x80078071;
                { let p = (eax as u64) * (edi as u64); eax = p as u32; edx = (p >> 32) as u32; fl_a = (edx != 0) as u32; fl_b = 0; }
                fl_c = (edx >> (15 - 1)) & 1;
                edx = (edx >> (0xF & 31));
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5B06E0 => {
                fl_a = ebx; fl_b = 0x15B0;
                if fl_a < fl_b { pc = 0x5B07C9; continue; }
                pc = 0x5B06EC;
                continue;
            }
            0x5B06EC => {
                eax = 0x5E6EA9AF;
                { let p = (eax as u64) * (ebx as u64); eax = p as u32; edx = (p >> 32) as u32; fl_a = (edx != 0) as u32; fl_b = 0; }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = edx;
                fl_c = (ebp >> (11 - 1)) & 1;
                ebp = (ebp >> (0xB & 31));
                fl_a = ebp; fl_b = 0;
                pc = 0x5B0700;
                continue;
            }
            0x5B0700 => {
                fl_a = ebx; fl_b = 0x15B0;
                ebx = ebx.wrapping_sub(0x15B0);
                eax = 0x15B;
                pc = 0x5B0710;
                continue;
            }
            0x5B0710 => {
                edx = (self.m.r8(esi) as u32);
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = (self.m.r8(esi.wrapping_add(1)) as u32);
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = (self.m.r8(esi.wrapping_add(2)) as u32);
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = (self.m.r8(esi.wrapping_add(3)) as u32);
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = (self.m.r8(esi.wrapping_add(4)) as u32);
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = (self.m.r8(esi.wrapping_add(5)) as u32);
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = (self.m.r8(esi.wrapping_add(6)) as u32);
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = (self.m.r8(esi.wrapping_add(7)) as u32);
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = (self.m.r8(esi.wrapping_add(8)) as u32);
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = (self.m.r8(esi.wrapping_add(9)) as u32);
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = (self.m.r8(esi.wrapping_add(0xA)) as u32);
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = (self.m.r8(esi.wrapping_add(0xB)) as u32);
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = (self.m.r8(esi.wrapping_add(0xC)) as u32);
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = (self.m.r8(esi.wrapping_add(0xD)) as u32);
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = (self.m.r8(esi.wrapping_add(0xE)) as u32);
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = (self.m.r8(esi.wrapping_add(0xF)) as u32);
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                let addo = 0x10;
                esi = esi.wrapping_add(0x10);
                fl_a = esi; fl_b = addo;
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x5B0710; continue; }
                pc = 0x5B079B;
                continue;
            }
            0x5B079B => {
                eax = 0x80078071;
                { let p = (eax as u64) * (ecx as u64); eax = p as u32; edx = (p >> 32) as u32; fl_a = (edx != 0) as u32; fl_b = 0; }
                fl_c = (edx >> (15 - 1)) & 1;
                edx = (edx >> (0xF & 31));
                fl_a = edx; fl_b = 0;
                edx = edx.wrapping_mul(0xFFFF000F);
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                eax = 0x80078071;
                { let p = (eax as u64) * (edi as u64); eax = p as u32; edx = (p >> 32) as u32; fl_a = (edx != 0) as u32; fl_b = 0; }
                fl_c = (edx >> (15 - 1)) & 1;
                edx = (edx >> (0xF & 31));
                fl_a = edx; fl_b = 0;
                edx = edx.wrapping_mul(0xFFFF000F);
                let addo = edx;
                edi = edi.wrapping_add(edx);
                fl_a = edi; fl_b = addo;
                fl_a = ebp; fl_b = 1;
                ebp = ebp.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x5B0700; continue; }
                pc = 0x5B07C8;
                continue;
            }
            0x5B07C8 => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5B07C9;
                continue;
            }
            0x5B07C9 => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x5B08A7; continue; }
                pc = 0x5B07D1;
                continue;
            }
            0x5B07D1 => {
                fl_a = ebx; fl_b = 0x10;
                if fl_a < fl_b { pc = 0x5B086E; continue; }
                pc = 0x5B07DA;
                continue;
            }
            0x5B07DA => {
                eax = ebx;
                fl_c = (eax >> (4 - 1)) & 1;
                eax = (eax >> (4 & 31));
                fl_a = eax; fl_b = 0;
                pc = 0x5B07E0;
                continue;
            }
            0x5B07E0 => {
                edx = (self.m.r8(esi) as u32);
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = (self.m.r8(esi.wrapping_add(1)) as u32);
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = (self.m.r8(esi.wrapping_add(2)) as u32);
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = (self.m.r8(esi.wrapping_add(3)) as u32);
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = (self.m.r8(esi.wrapping_add(4)) as u32);
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = (self.m.r8(esi.wrapping_add(5)) as u32);
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = (self.m.r8(esi.wrapping_add(6)) as u32);
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = (self.m.r8(esi.wrapping_add(7)) as u32);
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = (self.m.r8(esi.wrapping_add(8)) as u32);
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = (self.m.r8(esi.wrapping_add(9)) as u32);
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = (self.m.r8(esi.wrapping_add(0xA)) as u32);
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = (self.m.r8(esi.wrapping_add(0xB)) as u32);
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = (self.m.r8(esi.wrapping_add(0xC)) as u32);
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = (self.m.r8(esi.wrapping_add(0xD)) as u32);
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = (self.m.r8(esi.wrapping_add(0xE)) as u32);
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = (self.m.r8(esi.wrapping_add(0xF)) as u32);
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                fl_a = ebx; fl_b = 0x10;
                ebx = ebx.wrapping_sub(0x10);
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                let addo = 0x10;
                esi = esi.wrapping_add(0x10);
                fl_a = esi; fl_b = addo;
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x5B07E0; continue; }
                pc = 0x5B086E;
                continue;
            }
            0x5B086E => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x5B0883; continue; }
                pc = 0x5B0872;
                continue;
            }
            0x5B0872 => {
                eax = (self.m.r8(esi) as u32);
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                fl_a = ebx; fl_b = 1;
                ebx = ebx.wrapping_sub(1);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a != 0 { pc = 0x5B0872; continue; }
                pc = 0x5B0883;
                continue;
            }
            0x5B0883 => {
                eax = 0x80078071;
                { let p = (eax as u64) * (ecx as u64); eax = p as u32; edx = (p >> 32) as u32; fl_a = (edx != 0) as u32; fl_b = 0; }
                fl_c = (edx >> (15 - 1)) & 1;
                edx = (edx >> (0xF & 31));
                fl_a = edx; fl_b = 0;
                edx = edx.wrapping_mul(0xFFFF000F);
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                eax = 0x80078071;
                { let p = (eax as u64) * (edi as u64); eax = p as u32; edx = (p >> 32) as u32; fl_a = (edx != 0) as u32; fl_b = 0; }
                fl_c = (edx >> (15 - 1)) & 1;
                edx = (edx >> (0xF & 31));
                fl_a = edx; fl_b = 0;
                edx = edx.wrapping_mul(0xFFFF000F);
                let addo = edx;
                edi = edi.wrapping_add(edx);
                fl_a = edi; fl_b = addo;
                pc = 0x5B08A7;
                continue;
            }
            0x5B08A7 => {
                eax = edi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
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

    /// WA 0x5b11f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5b11f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5B11F0, 0);
        let mut pc = 0x5B11F0u32;
        loop {
            match pc {
            0x5B11F0 => {
                eax = edx.wrapping_add(0x94);
                self.m.w32(edx.wrapping_add(0xB18), (eax));
                eax = edx.wrapping_add(0xA7C);
                self.m.w32(edx.wrapping_add(0xB30), (eax));
                eax = 0;
                fl_a = 0; fl_b = 0;
                ecx = edx.wrapping_add(0x988);
                self.m.w32(edx.wrapping_add(0xB20), (0x6455EC));
                self.m.w32(edx.wrapping_add(0xB24), (ecx));
                self.m.w32(edx.wrapping_add(0xB2C), (0x645E6C));
                self.m.w32(edx.wrapping_add(0xB38), (0x645EF8));
                self.m.w16(edx.wrapping_add(0x16B8), ((eax & 0xFFFF)) as u16);
                self.m.w32(edx.wrapping_add(0x16BC), (eax));
                pc = 0x5B1250;
                continue;
            }
            0x5B1250 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edx.wrapping_add(0x94);
                ecx = 0x11E;
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5B1260;
                continue;
            }
            0x5B1260 => {
                self.m.w16(eax, ((esi & 0xFFFF)) as u16);
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x5B1260; continue; }
                pc = 0x5B126B;
                continue;
            }
            0x5B126B => {
                eax = edx.wrapping_add(0x988);
                ecx = 0x1E;
                pc = 0x5B1276;
                continue;
            }
            0x5B1276 => {
                self.m.w16(eax, ((esi & 0xFFFF)) as u16);
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x5B1276; continue; }
                pc = 0x5B1281;
                continue;
            }
            0x5B1281 => {
                eax = edx.wrapping_add(0xA7C);
                ecx = 0x13;
                pc = 0x5B1290;
                continue;
            }
            0x5B1290 => {
                self.m.w16(eax, ((esi & 0xFFFF)) as u16);
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x5B1290; continue; }
                pc = 0x5B129B;
                continue;
            }
            0x5B129B => {
                self.m.w32(edx.wrapping_add(0x16AC), (esi));
                self.m.w32(edx.wrapping_add(0x16A8), (esi));
                self.m.w32(edx.wrapping_add(0x16B0), (esi));
                self.m.w32(edx.wrapping_add(0x16A0), (esi));
                self.m.w16(edx.wrapping_add(0x494), (1) as u16);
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

    /// WA 0x5b1250 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5b1250(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5B1250, 0);
        let mut pc = 0x5B1250u32;
        loop {
            match pc {
            0x5B1250 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edx.wrapping_add(0x94);
                ecx = 0x11E;
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5B1260;
                continue;
            }
            0x5B1260 => {
                self.m.w16(eax, ((esi & 0xFFFF)) as u16);
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x5B1260; continue; }
                pc = 0x5B126B;
                continue;
            }
            0x5B126B => {
                eax = edx.wrapping_add(0x988);
                ecx = 0x1E;
                pc = 0x5B1276;
                continue;
            }
            0x5B1276 => {
                self.m.w16(eax, ((esi & 0xFFFF)) as u16);
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x5B1276; continue; }
                pc = 0x5B1281;
                continue;
            }
            0x5B1281 => {
                eax = edx.wrapping_add(0xA7C);
                ecx = 0x13;
                pc = 0x5B1290;
                continue;
            }
            0x5B1290 => {
                self.m.w16(eax, ((esi & 0xFFFF)) as u16);
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x5B1290; continue; }
                pc = 0x5B129B;
                continue;
            }
            0x5B129B => {
                self.m.w32(edx.wrapping_add(0x16AC), (esi));
                self.m.w32(edx.wrapping_add(0x16A8), (esi));
                self.m.w32(edx.wrapping_add(0x16B0), (esi));
                self.m.w32(edx.wrapping_add(0x16A0), (esi));
                self.m.w16(edx.wrapping_add(0x494), (1) as u16);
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

    /// WA 0x5b12c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5b12c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5B12C0, 0);
        let mut pc = 0x5B12C0u32;
        loop {
            match pc {
            0x5B12C0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax.wrapping_add(0x1450));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x10));
                ebp = self.m.r32(eax.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0xB5C));
                ecx = esi.wrapping_add(esi.wrapping_mul(1));
                fl_a = ecx; fl_b = edx;
                self.m.w32(esp.wrapping_add(8), (ebp));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5B137F; continue; }
                pc = 0x5B12E3;
                continue;
            }
            0x5B12E3 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5B12E4;
                continue;
            }
            0x5B12E4 => {
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5B131A; continue; }
                pc = 0x5B12E6;
                continue;
            }
            0x5B12E6 => {
                esi = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0xB60));
                ebp = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0xB5C));
                edx = (self.m.r16(edi.wrapping_add(esi.wrapping_mul(4))) as u32);
                ebx = (self.m.r16(edi.wrapping_add(ebp.wrapping_mul(4))) as u32);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = (((ebx & 0xFFFF)) & 0xFFFF);
                if fl_a < fl_b { pc = 0x5B1313; continue; }
                pc = 0x5B1301;
                continue;
            }
            0x5B1301 => {
                if fl_a != fl_b { pc = 0x5B1316; continue; }
                pc = 0x5B1303;
                continue;
            }
            0x5B1303 => {
                edx = (edx & !0xFF) | (((self.m.r8(esi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x1458)) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = (((self.m.r8(eax.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(0x1458)) as u32)) & 0xFF);
                if fl_a > fl_b { pc = 0x5B1316; continue; }
                pc = 0x5B1313;
                continue;
            }
            0x5B1313 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                pc = 0x5B1316;
                continue;
            }
            0x5B1316 => {
                ebp = self.m.r32(esp.wrapping_add(0xC));
                pc = 0x5B131A;
                continue;
            }
            0x5B131A => {
                esi = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0xB5C));
                edx = (self.m.r16(edi.wrapping_add(ebp.wrapping_mul(4))) as u32);
                ebx = (self.m.r16(edi.wrapping_add(esi.wrapping_mul(4))) as u32);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = (((ebx & 0xFFFF)) & 0xFFFF);
                if fl_a < fl_b { pc = 0x5B135B; continue; }
                pc = 0x5B132E;
                continue;
            }
            0x5B132E => {
                if fl_a != fl_b { pc = 0x5B1340; continue; }
                pc = 0x5B1330;
                continue;
            }
            0x5B1330 => {
                edx = (edx & !0xFF) | (((self.m.r8(eax.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(0x1458)) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = (((self.m.r8(esi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x1458)) as u32)) & 0xFF);
                if fl_a <= fl_b { pc = 0x5B136D; continue; }
                pc = 0x5B1340;
                continue;
            }
            0x5B1340 => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0xB5C), (esi));
                edx = self.m.r32(eax.wrapping_add(0x1450));
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5B12E4; continue; }
                pc = 0x5B135B;
                continue;
            }
            0x5B135B => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0xB5C), (ebp));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5B136D => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0xB5C), (ebp));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5B137F => {
                self.m.w32(eax.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0xB5C), (ebp));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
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

    /// WA 0x5b1390 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5b1390(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5B1390, 0);
        let mut pc = 0x5B1390u32;
        loop {
            match pc {
            0x5B1390 => {
                fl_a = esp; fl_b = 0x20;
                esp = esp.wrapping_sub(0x20);
                edx = self.m.r32(ecx.wrapping_add(4));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ecx);
                ecx = self.m.r32(ecx.wrapping_add(8));
                self.m.w32(esp.wrapping_add(0x18), (edx));
                edx = self.m.r32(ecx.wrapping_add(4));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(ecx);
                self.m.w32(esp.wrapping_add(0x24), (edx));
                edx = self.m.r32(ecx.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ecx.wrapping_add(0x10));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax.wrapping_add(0xB3C), (ecx));
                self.m.w32(eax.wrapping_add(0xB40), (ecx));
                self.m.w32(eax.wrapping_add(0xB44), (ecx));
                self.m.w32(eax.wrapping_add(0xB48), (ecx));
                self.m.w32(eax.wrapping_add(0xB4C), (ecx));
                self.m.w32(eax.wrapping_add(0xB50), (ecx));
                self.m.w32(eax.wrapping_add(0xB54), (ecx));
                self.m.w32(eax.wrapping_add(0xB58), (ecx));
                self.m.w32(esp.wrapping_add(0x24), (edx));
                edx = self.m.r32(eax.wrapping_add(0x1454));
                edx = self.m.r32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0xB5C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w16(ebx.wrapping_add(edx.wrapping_mul(4)).wrapping_add(2), ((ecx & 0xFFFF)) as u16);
                edi = self.m.r32(eax.wrapping_add(0x1454));
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = 0x23D;
                self.m.w32(esp.wrapping_add(0x1C), (esi));
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5B159F; continue; }
                pc = 0x5B1417;
                continue;
            }
            0x5B1417 => {
                ecx = eax.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0xB5C);
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                ecx = 0x23D;
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x20), (ecx));
                self.m.w32(esp.wrapping_add(0x10), (edi));
                pc = 0x5B1439;
                continue;
            }
            0x5B1435 => {
                esi = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x5B1439;
                continue;
            }
            0x5B1439 => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(edx);
                ecx = (self.m.r16(ebx.wrapping_add(edx.wrapping_mul(4)).wrapping_add(2)) as u32);
                ecx = (self.m.r16(ebx.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(2)) as u32);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5B1457; continue; }
                pc = 0x5B1450;
                continue;
            }
            0x5B1450 => {
                let addo = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x18)).wrapping_add(1)); self.m.w32(esp.wrapping_add(0x18), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = addo;
                ecx = esi;
                pc = 0x5B1457;
                continue;
            }
            0x5B1457 => {
                fl_a = edx; fl_b = self.m.r32(esp.wrapping_add(0x24));
                self.m.w16(ebx.wrapping_add(edx.wrapping_mul(4)).wrapping_add(2), ((ecx & 0xFFFF)) as u16);
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5B14AA; continue; }
                pc = 0x5B1462;
                continue;
            }
            0x5B1462 => {
                edi = self.m.r32(esp.wrapping_add(0x28));
                let addo = ((1) & 0xFFFF);
                { let v = ((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(2)).wrapping_add(0xB3C)) as u32).wrapping_add(1)) as u16; self.m.w16(eax.wrapping_add(ecx.wrapping_mul(2)).wrapping_add(0xB3C), v); }
                fl_a = (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(2)).wrapping_add(0xB3C)) as u32)) & 0xFFFF); fl_b = addo;
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5B1480; continue; }
                pc = 0x5B1475;
                continue;
            }
            0x5B1475 => {
                esi = edx;
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                edi = self.m.r32(esp.wrapping_add(0x2C));
                esi = self.m.r32(edi.wrapping_add(esi.wrapping_mul(4)));
                pc = 0x5B1480;
                continue;
            }
            0x5B1480 => {
                edi = (self.m.r16(ebx.wrapping_add(edx.wrapping_mul(4))) as u32);
                edi = (edi & 0xFFFF);
                let addo = esi;
                ecx = ecx.wrapping_add(esi);
                fl_a = ecx; fl_b = addo;
                ecx = ecx.wrapping_mul(edi);
                let addo = ecx;
                { let v = (self.m.r32(eax.wrapping_add(0x16A8)).wrapping_add(ecx)); self.m.w32(eax.wrapping_add(0x16A8), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x16A8)); fl_b = addo;
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x5B14A6; continue; }
                pc = 0x5B1496;
                continue;
            }
            0x5B1496 => {
                edx = (self.m.r16(ebp.wrapping_add(edx.wrapping_mul(4)).wrapping_add(2)) as u32);
                let addo = esi;
                edx = edx.wrapping_add(esi);
                fl_a = edx; fl_b = addo;
                edx = edx.wrapping_mul(edi);
                let addo = edx;
                { let v = (self.m.r32(eax.wrapping_add(0x16AC)).wrapping_add(edx)); self.m.w32(eax.wrapping_add(0x16AC), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x16AC)); fl_b = addo;
                pc = 0x5B14A6;
                continue;
            }
            0x5B14A6 => {
                edi = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x5B14AA;
                continue;
            }
            0x5B14AA => {
                let addo = 4;
                { let v = (self.m.r32(esp.wrapping_add(0x14)).wrapping_add(4)); self.m.w32(esp.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x20)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x20)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x20), v); }
                if fl_a != fl_b { pc = 0x5B1435; continue; }
                pc = 0x5B14BA;
                continue;
            }
            0x5B14BA => {
                ebp = self.m.r32(esp.wrapping_add(0x18));
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x5B159F; continue; }
                pc = 0x5B14C6;
                continue;
            }
            0x5B14C6 => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                edx = ecx.wrapping_sub(1);
                self.m.w32(esp.wrapping_add(0x2C), (edx));
                esi = eax.wrapping_add(ecx.wrapping_mul(2)).wrapping_add(0xB3C);
                pc = 0x5B14E0;
                continue;
            }
            0x5B14E0 => {
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                fl_a = (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(2)).wrapping_add(0xB3C)) as u32)) & 0xFFFF); fl_b = ((0) & 0xFFFF);
                edx = eax.wrapping_add(ecx.wrapping_mul(2)).wrapping_add(0xB3C);
                if fl_a != fl_b { pc = 0x5B1502; continue; }
                pc = 0x5B14F6;
                continue;
            }
            0x5B14F6 => {
                fl_a = edx; fl_b = 2;
                edx = edx.wrapping_sub(2);
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                fl_a = (((self.m.r16(edx) as u32)) & 0xFFFF); fl_b = ((0) & 0xFFFF);
                if fl_a == fl_b { pc = 0x5B14F6; continue; }
                pc = 0x5B1502;
                continue;
            }
            0x5B1502 => {
                let addo = ((0xFFFF) & 0xFFFF);
                { let v = ((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(2)).wrapping_add(0xB3C)) as u32).wrapping_add(0xFFFF)) as u16; self.m.w16(eax.wrapping_add(ecx.wrapping_mul(2)).wrapping_add(0xB3C), v); }
                fl_a = (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(2)).wrapping_add(0xB3C)) as u32)) & 0xFFFF); fl_b = addo;
                let addo = ((2) & 0xFFFF);
                { let v = ((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(2)).wrapping_add(0xB3E)) as u32).wrapping_add(2)) as u16; self.m.w16(eax.wrapping_add(ecx.wrapping_mul(2)).wrapping_add(0xB3E), v); }
                fl_a = (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(2)).wrapping_add(0xB3E)) as u32)) & 0xFFFF); fl_b = addo;
                let addo = ((0xFFFF) & 0xFFFF);
                { let v = ((self.m.r16(esi) as u32).wrapping_add(0xFFFF)) as u16; self.m.w16(esi, v); }
                fl_a = (((self.m.r16(esi) as u32)) & 0xFFFF); fl_b = addo;
                fl_a = ebp; fl_b = 2;
                ebp = ebp.wrapping_sub(2);
                fl_a = ebp & ebp; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x5B14E0; continue; }
                pc = 0x5B1521;
                continue;
            }
            0x5B1521 => {
                edx = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x5B159F; continue; }
                pc = 0x5B1529;
                continue;
            }
            0x5B1529 => {
                self.m.w32(esp.wrapping_add(0x20), (esi));
                pc = 0x5B1530;
                continue;
            }
            0x5B1530 => {
                esi = (self.m.r16(esi) as u32);
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (esi));
                if fl_a == 0 { pc = 0x5B158D; continue; }
                pc = 0x5B153B;
                continue;
            }
            0x5B153B => {
                ebp = eax.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0xB5C);
                pc = 0x5B1542;
                continue;
            }
            0x5B1542 => {
                ecx = self.m.r32(ebp.wrapping_sub(4));
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x10), v); }
                fl_a = ebp; fl_b = 4;
                ebp = ebp.wrapping_sub(4);
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x24));
                self.m.w32(esp.wrapping_add(0x2C), (ebp));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5B1585; continue; }
                pc = 0x5B1557;
                continue;
            }
            0x5B1557 => {
                edi = (self.m.r16(ebx.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(2)) as u32);
                fl_a = edi; fl_b = edx;
                esi = ebx.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(2);
                if fl_a == fl_b { pc = 0x5B157C; continue; }
                pc = 0x5B1564;
                continue;
            }
            0x5B1564 => {
                ecx = (self.m.r16(ebx.wrapping_add(ecx.wrapping_mul(4))) as u32);
                ebp = edx;
                fl_a = ebp; fl_b = edi;
                ebp = ebp.wrapping_sub(edi);
                ebp = ebp.wrapping_mul(ecx);
                let addo = ebp;
                { let v = (self.m.r32(eax.wrapping_add(0x16A8)).wrapping_add(ebp)); self.m.w32(eax.wrapping_add(0x16A8), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x16A8)); fl_b = addo;
                ebp = self.m.r32(esp.wrapping_add(0x2C));
                self.m.w16(esi, ((edx & 0xFFFF)) as u16);
                pc = 0x5B157C;
                continue;
            }
            0x5B157C => {
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x1C)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x1C), v); }
                esi = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x5B1585;
                continue;
            }
            0x5B1585 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5B1542; continue; }
                pc = 0x5B1589;
                continue;
            }
            0x5B1589 => {
                edi = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x5B158D;
                continue;
            }
            0x5B158D => {
                esi = self.m.r32(esp.wrapping_add(0x20));
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                fl_a = esi; fl_b = 2;
                esi = esi.wrapping_sub(2);
                fl_a = edx & edx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x20), (esi));
                if fl_a != 0 { pc = 0x5B1530; continue; }
                pc = 0x5B159F;
                continue;
            }
            0x5B159F => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x20;
                esp = esp.wrapping_add(0x20);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5b15b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5b15b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5B15B0, 0);
        let mut pc = 0x5B15B0u32;
        loop {
            match pc {
            0x5B15B0 => {
                fl_a = esp; fl_b = 0x20;
                esp = esp.wrapping_sub(0x20);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x28));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esp.wrapping_add(0xA);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                eax = 1;
                fl_a = edx; fl_b = esi;
                edx = edx.wrapping_sub(esi);
                pc = 0x5B15C6;
                continue;
            }
            0x5B15C6 => {
                esi = edx.wrapping_add(eax.wrapping_mul(2));
                esi = (self.m.r16(esp.wrapping_add(esi.wrapping_mul(1)).wrapping_add(8)) as u32);
                let addo = ecx;
                esi = esi.wrapping_add(ecx);
                fl_a = esi; fl_b = addo;
                let addo = esi;
                esi = esi.wrapping_add(esi);
                fl_a = esi; fl_b = addo;
                ecx = esi;
                self.m.w16(esp.wrapping_add(eax.wrapping_mul(2)).wrapping_add(8), ((ecx & 0xFFFF)) as u16);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0xF;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5B15C6; continue; }
                pc = 0x5B15E1;
                continue;
            }
            0x5B15E1 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x5B1630; continue; }
                pc = 0x5B15E7;
                continue;
            }
            0x5B15E7 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5B15F0;
                continue;
            }
            0x5B15F0 => {
                edx = (self.m.r16(edi.wrapping_add(esi.wrapping_mul(4)).wrapping_add(2)) as u32);
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x5B1628; continue; }
                pc = 0x5B15F9;
                continue;
            }
            0x5B15F9 => {
                eax = (self.m.r16(esp.wrapping_add(edx.wrapping_mul(2)).wrapping_add(0xC)) as u32);
                ecx = (eax & 0xFFFF);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                self.m.w16(esp.wrapping_add(edx.wrapping_mul(2)).wrapping_add(0xC), ((eax & 0xFFFF)) as u16);
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5B1610;
                continue;
            }
            0x5B1610 => {
                ebp = ecx;
                ebp = ebp & 1;
                fl_a = ebp; fl_b = 0;
                eax = eax | ebp;
                fl_a = eax; fl_b = 0;
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                fl_c = (ecx >> (1 - 1)) & 1;
                ecx = (ecx >> (1 & 31));
                fl_a = ecx; fl_b = 0;
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x5B1610; continue; }
                pc = 0x5B1622;
                continue;
            }
            0x5B1622 => {
                fl_c = (eax >> (1 - 1)) & 1;
                eax = (eax >> (1 & 31));
                fl_a = eax; fl_b = 0;
                self.m.w16(edi.wrapping_add(esi.wrapping_mul(4)), ((eax & 0xFFFF)) as u16);
                pc = 0x5B1628;
                continue;
            }
            0x5B1628 => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5B15F0; continue; }
                pc = 0x5B162F;
                continue;
            }
            0x5B162F => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5B1630;
                continue;
            }
            0x5B1630 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x20;
                esp = esp.wrapping_add(0x20);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5b1640 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5b1640(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5B1640, 0);
        let mut pc = 0x5B1640u32;
        loop {
            match pc {
            0x5B1640 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                eax = self.m.r32(esp.wrapping_add(0xC));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(eax);
                eax = self.m.r32(eax.wrapping_add(8));
                ecx = self.m.r32(eax.wrapping_add(0xC));
                ebp = self.m.r32(eax);
                edx = 0;
                fl_a = 0; fl_b = 0;
                ebx = ebx | 0xFFFFFFFF;
                fl_a = ebx; fl_b = 0;
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = edx;
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                self.m.w32(esi.wrapping_add(0x1450), (edx));
                self.m.w32(esi.wrapping_add(0x1454), (0x23D));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5B16AE; continue; }
                pc = 0x5B1677;
                continue;
            }
            0x5B1677 => {
                fl_a = (((self.m.r16(edi.wrapping_add(eax.wrapping_mul(4))) as u32)) & 0xFFFF); fl_b = (((edx & 0xFFFF)) & 0xFFFF);
                if fl_a == fl_b { pc = 0x5B16A0; continue; }
                pc = 0x5B167D;
                continue;
            }
            0x5B167D => {
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0x1450)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0x1450), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x1450)); fl_b = addo;
                ecx = self.m.r32(esi.wrapping_add(0x1450));
                self.m.w32(esi.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0xB5C), (eax));
                self.m.w32(esp.wrapping_add(0xC), (eax));
                self.m.w8(eax.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x1458), ((edx & 0xFF)) as u8);
                ebx = eax;
                pc = 0x5B16A5;
                continue;
            }
            0x5B16A0 => {
                self.m.w16(edi.wrapping_add(eax.wrapping_mul(4)).wrapping_add(2), ((edx & 0xFFFF)) as u16);
                pc = 0x5B16A5;
                continue;
            }
            0x5B16A5 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x10));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5B1677; continue; }
                pc = 0x5B16AE;
                continue;
            }
            0x5B16AE => {
                fl_a = self.m.r32(esi.wrapping_add(0x1450)); fl_b = 2;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5B1709; continue; }
                pc = 0x5B16B7;
                continue;
            }
            0x5B16B7 => {
                fl_a = ebx; fl_b = 2;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5B16C3; continue; }
                pc = 0x5B16BC;
                continue;
            }
            0x5B16BC => {
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                eax = ebx;
                pc = 0x5B16C5;
                continue;
            }
            0x5B16C3 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5B16C5;
                continue;
            }
            0x5B16C5 => {
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0x1450)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0x1450), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x1450)); fl_b = addo;
                ecx = self.m.r32(esi.wrapping_add(0x1450));
                self.m.w32(esi.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0xB5C), (eax));
                self.m.w16(edi.wrapping_add(eax.wrapping_mul(4)), (1) as u16);
                self.m.w8(esi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x1458), ((edx & 0xFF)) as u8);
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(esi.wrapping_add(0x16A8)).wrapping_add(0xFFFFFFFF)); self.m.w32(esi.wrapping_add(0x16A8), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x16A8)); fl_b = addo;
                fl_a = ebp; fl_b = edx;
                if fl_a == fl_b { pc = 0x5B16FC; continue; }
                pc = 0x5B16F1;
                continue;
            }
            0x5B16F1 => {
                eax = (self.m.r16(ebp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(2)) as u32);
                fl_a = self.m.r32(esi.wrapping_add(0x16AC)); fl_b = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x16AC)).wrapping_sub(eax)); self.m.w32(esi.wrapping_add(0x16AC), v); }
                pc = 0x5B16FC;
                continue;
            }
            0x5B16FC => {
                fl_a = self.m.r32(esi.wrapping_add(0x1450)); fl_b = 2;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5B16B7; continue; }
                pc = 0x5B1705;
                continue;
            }
            0x5B1705 => {
                self.m.w32(esp.wrapping_add(0xC), (ebx));
                pc = 0x5B1709;
                continue;
            }
            0x5B1709 => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                self.m.w32(ecx.wrapping_add(4), (ebx));
                eax = self.m.r32(esi.wrapping_add(0x1450));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                ebp = eax;
                fl_c = (((ebp as i32) >> (1 - 1)) as u32) & 1;
                ebp = (((ebp as i32) >> (1 & 31)) as u32);
                fl_a = ebp; fl_b = 0;
                fl_a = ebp; fl_b = 1;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5B1732; continue; }
                pc = 0x5B1722;
                continue;
            }
            0x5B1722 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5B172A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b12c0(&mut r) { self.gen_bt.push(0x5B172A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5B1640, 0x5B172A);
                fl_a = ebp; fl_b = 1;
                ebp = ebp.wrapping_sub(1);
                fl_a = ebp; fl_b = 1;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5B1722; continue; }
                pc = 0x5B1732;
                continue;
            }
            0x5B1732 => {
                ebx = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x5B1740;
                continue;
            }
            0x5B1740 => {
                eax = self.m.r32(esi.wrapping_add(0x1450));
                edx = self.m.r32(esi.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0xB5C));
                ebp = self.m.r32(esi.wrapping_add(0xB60));
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x1450), (eax));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                self.m.w32(esi.wrapping_add(0xB60), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5B176B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b12c0(&mut r) { self.gen_bt.push(0x5B176B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5B1640, 0x5B176B);
                eax = self.m.r32(esi.wrapping_add(0xB60));
                edx = edx | 0xFFFFFFFF;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                { let v = (self.m.r32(esi.wrapping_add(0x1454)).wrapping_add(edx)); self.m.w32(esi.wrapping_add(0x1454), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x1454)); fl_b = addo;
                ecx = self.m.r32(esi.wrapping_add(0x1454));
                self.m.w32(esi.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0xB5C), (ebp));
                let addo = edx;
                { let v = (self.m.r32(esi.wrapping_add(0x1454)).wrapping_add(edx)); self.m.w32(esi.wrapping_add(0x1454), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x1454)); fl_b = addo;
                ecx = self.m.r32(esi.wrapping_add(0x1454));
                self.m.w32(esi.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0xB5C), (eax));
                ecx = (ecx & !0xFFFF) | (((self.m.r16(edi.wrapping_add(eax.wrapping_mul(4))) as u32)) & 0xFFFF);
                let addo = (((self.m.r16(edi.wrapping_add(ebp.wrapping_mul(4))) as u32)) & 0xFFFF);
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF).wrapping_add((self.m.r16(edi.wrapping_add(ebp.wrapping_mul(4))) as u32))) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = addo;
                self.m.w16(edi.wrapping_add(ebx.wrapping_mul(4)), ((ecx & 0xFFFF)) as u16);
                ecx = (ecx & !0xFF) | (((self.m.r8(esi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x1458)) as u32)) & 0xFF);
                edx = (edx & !0xFF) | (((self.m.r8(esi.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(0x1458)) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = (((ecx & 0xFF)) & 0xFF);
                if fl_a < fl_b { pc = 0x5B17BD; continue; }
                pc = 0x5B17B8;
                continue;
            }
            0x5B17B8 => {
                ecx = (edx & 0xFF);
                pc = 0x5B17C0;
                continue;
            }
            0x5B17BD => {
                ecx = (ecx & 0xFF);
                pc = 0x5B17C0;
                continue;
            }
            0x5B17C0 => {
                let addo = ((1) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = addo;
                self.m.w8(esi.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x1458), ((ecx & 0xFF)) as u8);
                ecx = (ebx & 0xFFFF);
                self.m.w16(edi.wrapping_add(eax.wrapping_mul(4)).wrapping_add(2), ((ecx & 0xFFFF)) as u16);
                self.m.w16(edi.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(2), ((ecx & 0xFFFF)) as u16);
                self.m.w32(esi.wrapping_add(0xB60), (ebx));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5B17E9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b12c0(&mut r) { self.gen_bt.push(0x5B17E9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5B1640, 0x5B17E9);
                fl_a = self.m.r32(esi.wrapping_add(0x1450)); fl_b = 2;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5B1740; continue; }
                pc = 0x5B17F6;
                continue;
            }
            0x5B17F6 => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(esi.wrapping_add(0x1454)).wrapping_add(0xFFFFFFFF)); self.m.w32(esi.wrapping_add(0x1454), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x1454)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x1454));
                edx = self.m.r32(esi.wrapping_add(0xB60));
                ecx = self.m.r32(esp.wrapping_add(0x18));
                self.m.w32(esi.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0xB5C), (edx));
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5B181B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b1390(&mut r) { self.gen_bt.push(0x5B181B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5B1640, 0x5B181B);
                eax = self.m.r32(esp.wrapping_add(0xC));
                edx = esi.wrapping_add(0xB3C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5B182B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b15b0(&mut r) { self.gen_bt.push(0x5B182B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5B1640, 0x5B182B);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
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

    /// WA 0x5b1840 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5b1840(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5B1840, 0);
        let mut pc = 0x5B1840u32;
        loop {
            match pc {
            0x5B1840 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x10));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x10));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = (self.m.r16(eax.wrapping_add(2)) as u32);
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi & edi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (0xFFFFFFFF));
                ecx = edx.wrapping_add(7);
                esi = edx.wrapping_add(4);
                if fl_a != 0 { pc = 0x5B186D; continue; }
                pc = 0x5B1865;
                continue;
            }
            0x5B1865 => {
                ecx = 0x8A;
                esi = edx.wrapping_add(3);
                pc = 0x5B186D;
                continue;
            }
            0x5B186D => {
                fl_a = ebx & ebx; fl_b = 0;
                self.m.w16(eax.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(6), (0xFFFF) as u16);
                if (fl_a as i32) < 0 { pc = 0x5B191A; continue; }
                pc = 0x5B187C;
                continue;
            }
            0x5B187C => {
                let addo = 6;
                eax = eax.wrapping_add(6);
                fl_a = eax; fl_b = addo;
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x10), (ebx));
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                ebx = 1;
                pc = 0x5B1890;
                continue;
            }
            0x5B1890 => {
                eax = edi;
                edi = self.m.r32(esp.wrapping_add(0x1C));
                edi = (self.m.r16(edi) as u32);
                let addo = ebx;
                edx = edx.wrapping_add(ebx);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5B18A3; continue; }
                pc = 0x5B189F;
                continue;
            }
            0x5B189F => {
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x5B190B; continue; }
                pc = 0x5B18A3;
                continue;
            }
            0x5B18A3 => {
                fl_a = edx; fl_b = esi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5B18B1; continue; }
                pc = 0x5B18A7;
                continue;
            }
            0x5B18A7 => {
                let addo = (((edx & 0xFFFF)) & 0xFFFF);
                { let v = ((self.m.r16(ebp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0xA7C)) as u32).wrapping_add((edx & 0xFFFF))) as u16; self.m.w16(ebp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0xA7C), v); }
                fl_a = (((self.m.r16(ebp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0xA7C)) as u32)) & 0xFFFF); fl_b = addo;
                pc = 0x5B18E1;
                continue;
            }
            0x5B18B1 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5B18CC; continue; }
                pc = 0x5B18B5;
                continue;
            }
            0x5B18B5 => {
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x18));
                if fl_a == fl_b { pc = 0x5B18C3; continue; }
                pc = 0x5B18BB;
                continue;
            }
            0x5B18BB => {
                let addo = (((ebx & 0xFFFF)) & 0xFFFF);
                { let v = ((self.m.r16(ebp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0xA7C)) as u32).wrapping_add((ebx & 0xFFFF))) as u16; self.m.w16(ebp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0xA7C), v); }
                fl_a = (((self.m.r16(ebp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0xA7C)) as u32)) & 0xFFFF); fl_b = addo;
                pc = 0x5B18C3;
                continue;
            }
            0x5B18C3 => {
                let addo = (((ebx & 0xFFFF)) & 0xFFFF);
                { let v = ((self.m.r16(ebp.wrapping_add(0xABC)) as u32).wrapping_add((ebx & 0xFFFF))) as u16; self.m.w16(ebp.wrapping_add(0xABC), v); }
                fl_a = (((self.m.r16(ebp.wrapping_add(0xABC)) as u32)) & 0xFFFF); fl_b = addo;
                pc = 0x5B18E1;
                continue;
            }
            0x5B18CC => {
                fl_a = edx; fl_b = 0xA;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5B18DA; continue; }
                pc = 0x5B18D1;
                continue;
            }
            0x5B18D1 => {
                let addo = (((ebx & 0xFFFF)) & 0xFFFF);
                { let v = ((self.m.r16(ebp.wrapping_add(0xAC0)) as u32).wrapping_add((ebx & 0xFFFF))) as u16; self.m.w16(ebp.wrapping_add(0xAC0), v); }
                fl_a = (((self.m.r16(ebp.wrapping_add(0xAC0)) as u32)) & 0xFFFF); fl_b = addo;
                pc = 0x5B18E1;
                continue;
            }
            0x5B18DA => {
                let addo = (((ebx & 0xFFFF)) & 0xFFFF);
                { let v = ((self.m.r16(ebp.wrapping_add(0xAC4)) as u32).wrapping_add((ebx & 0xFFFF))) as u16; self.m.w16(ebp.wrapping_add(0xAC4), v); }
                fl_a = (((self.m.r16(ebp.wrapping_add(0xAC4)) as u32)) & 0xFFFF); fl_b = addo;
                pc = 0x5B18E1;
                continue;
            }
            0x5B18E1 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi & edi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (eax));
                if fl_a != 0 { pc = 0x5B18F5; continue; }
                pc = 0x5B18EB;
                continue;
            }
            0x5B18EB => {
                ecx = 0x8A;
                esi = edx.wrapping_add(3);
                pc = 0x5B190B;
                continue;
            }
            0x5B18F5 => {
                fl_a = eax; fl_b = edi;
                if fl_a != fl_b { pc = 0x5B1903; continue; }
                pc = 0x5B18F9;
                continue;
            }
            0x5B18F9 => {
                ecx = 6;
                esi = ecx.wrapping_sub(3);
                pc = 0x5B190B;
                continue;
            }
            0x5B1903 => {
                ecx = 7;
                esi = ecx.wrapping_sub(3);
                pc = 0x5B190B;
                continue;
            }
            0x5B190B => {
                let addo = 4;
                { let v = (self.m.r32(esp.wrapping_add(0x1C)).wrapping_add(4)); self.m.w32(esp.wrapping_add(0x1C), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = ebx;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_sub(ebx)); self.m.w32(esp.wrapping_add(0x10), v); }
                if fl_a != fl_b { pc = 0x5B1890; continue; }
                pc = 0x5B191A;
                continue;
            }
            0x5B191A => {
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
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5b1930 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5b1930(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5B1930, 0);
        let mut pc = 0x5B1930u32;
        loop {
            match pc {
            0x5B1930 => {
                fl_a = esp; fl_b = 0x14;
                esp = esp.wrapping_sub(0x14);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = (self.m.r16(edx.wrapping_add(2)) as u32);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebp & ebp; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x18), (0xFFFFFFFF));
                self.m.w32(esp.wrapping_add(0x10), (ebp));
                ecx = esi.wrapping_add(7);
                edi = esi.wrapping_add(4);
                if fl_a != 0 { pc = 0x5B195F; continue; }
                pc = 0x5B1957;
                continue;
            }
            0x5B1957 => {
                ecx = 0x8A;
                edi = ebp.wrapping_add(3);
                pc = 0x5B195F;
                continue;
            }
            0x5B195F => {
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x5B1E33; continue; }
                pc = 0x5B1967;
                continue;
            }
            0x5B1967 => {
                let addo = 6;
                edx = edx.wrapping_add(6);
                fl_a = edx; fl_b = addo;
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (edx));
                self.m.w32(esp.wrapping_add(0x1C), (ebx));
                ebp = 1;
                pc = 0x5B1980;
                continue;
            }
            0x5B1980 => {
                ebx = self.m.r32(esp.wrapping_add(0x14));
                ebx = (self.m.r16(ebx) as u32);
                edx = self.m.r32(esp.wrapping_add(0x10));
                let addo = ebp;
                esi = esi.wrapping_add(ebp);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = ecx;
                self.m.w32(esp.wrapping_add(0x20), (edx));
                self.m.w32(esp.wrapping_add(0x10), (ebx));
                self.m.w32(esp.wrapping_add(0x28), (esi));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5B19A5; continue; }
                pc = 0x5B199D;
                continue;
            }
            0x5B199D => {
                fl_a = edx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5B1E24; continue; }
                pc = 0x5B19A5;
                continue;
            }
            0x5B19A5 => {
                fl_a = esi; fl_b = edi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5B1A4F; continue; }
                pc = 0x5B19AD;
                continue;
            }
            0x5B19AD => {
                pc = 0x5B19B0;
                continue;
            }
            0x5B19B0 => {
                edi = (self.m.r16(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0xA7E)) as u32);
                ecx = self.m.r32(eax.wrapping_add(0x16BC));
                ebx = 0x10;
                fl_a = ebx; fl_b = edi;
                ebx = ebx.wrapping_sub(edi);
                fl_a = ecx; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5B1A24; continue; }
                pc = 0x5B19C9;
                continue;
            }
            0x5B19C9 => {
                esi = (self.m.r16(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0xA7C)) as u32);
                edx = esi;
                edx = edx.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = edx; fl_b = 0;
                ecx = self.m.r32(eax.wrapping_add(8));
                { let v = ((self.m.r16(eax.wrapping_add(0x16B8)) as u32) | (edx & 0xFFFF)) as u16; self.m.w16(eax.wrapping_add(0x16B8), v); }
                fl_a = (((self.m.r16(eax.wrapping_add(0x16B8)) as u32)) & 0xFFFF); fl_b = 0;
                ebx = (self.m.r8(eax.wrapping_add(0x16B8)) as u32);
                edx = self.m.r32(eax.wrapping_add(0x14));
                self.m.w8(ecx.wrapping_add(edx.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                let addo = ebp;
                { let v = (self.m.r32(eax.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(eax.wrapping_add(0x14), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = addo;
                ecx = self.m.r32(eax.wrapping_add(0x14));
                ebx = (self.m.r8(eax.wrapping_add(0x16B9)) as u32);
                edx = self.m.r32(eax.wrapping_add(8));
                self.m.w8(ecx.wrapping_add(edx.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                edx = self.m.r32(eax.wrapping_add(0x16BC));
                let addo = ebp;
                { let v = (self.m.r32(eax.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(eax.wrapping_add(0x14), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = addo;
                ecx = (ecx & !0xFF) | ((0x10) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = (((edx & 0xFF)) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_sub((edx & 0xFF))) & 0xFF);
                esi = (esi & !0xFFFF) | ((((((esi & 0xFFFF)) & 0xFFFF) >> ((ecx & 0xFF) & 31))) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = edx.wrapping_add(edi.wrapping_mul(1)).wrapping_sub(0x10);
                edx = self.m.r32(esp.wrapping_add(0x20));
                self.m.w16(eax.wrapping_add(0x16B8), ((esi & 0xFFFF)) as u16);
                esi = self.m.r32(esp.wrapping_add(0x28));
                pc = 0x5B1A38;
                continue;
            }
            0x5B1A24 => {
                ebx = (ebx & !0xFFFF) | (((self.m.r16(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0xA7C)) as u32)) & 0xFFFF);
                ebx = (ebx & !0xFFFF) | (((ebx & 0xFFFF).wrapping_shl((ecx & 0xFF) & 31)) & 0xFFFF);
                fl_a = (((ebx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                { let v = ((self.m.r16(eax.wrapping_add(0x16B8)) as u32) | (ebx & 0xFFFF)) as u16; self.m.w16(eax.wrapping_add(0x16B8), v); }
                fl_a = (((self.m.r16(eax.wrapping_add(0x16B8)) as u32)) & 0xFFFF); fl_b = 0;
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                pc = 0x5B1A38;
                continue;
            }
            0x5B1A38 => {
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                self.m.w32(eax.wrapping_add(0x16BC), (ecx));
                self.m.w32(esp.wrapping_add(0x28), (esi));
                if fl_a != fl_b { pc = 0x5B19B0; continue; }
                pc = 0x5B1A4A;
                continue;
            }
            0x5B1A4A => {
                pc = 0x5B1DF6;
                continue;
            }
            0x5B1A4F => {
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x5B1BFC; continue; }
                pc = 0x5B1A57;
                continue;
            }
            0x5B1A57 => {
                fl_a = edx; fl_b = self.m.r32(esp.wrapping_add(0x18));
                if fl_a == fl_b { pc = 0x5B1AFD; continue; }
                pc = 0x5B1A61;
                continue;
            }
            0x5B1A61 => {
                edi = (self.m.r16(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0xA7E)) as u32);
                ecx = self.m.r32(eax.wrapping_add(0x16BC));
                ebx = 0x10;
                fl_a = ebx; fl_b = edi;
                ebx = ebx.wrapping_sub(edi);
                fl_a = ecx; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x18), (edi));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5B1AD9; continue; }
                pc = 0x5B1A7E;
                continue;
            }
            0x5B1A7E => {
                esi = (self.m.r16(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0xA7C)) as u32);
                edi = esi;
                edi = edi.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = edi; fl_b = 0;
                ecx = self.m.r32(eax.wrapping_add(8));
                { let v = ((self.m.r16(eax.wrapping_add(0x16B8)) as u32) | (edi & 0xFFFF)) as u16; self.m.w16(eax.wrapping_add(0x16B8), v); }
                fl_a = (((self.m.r16(eax.wrapping_add(0x16B8)) as u32)) & 0xFFFF); fl_b = 0;
                ebx = (self.m.r8(eax.wrapping_add(0x16B8)) as u32);
                edi = self.m.r32(eax.wrapping_add(0x14));
                self.m.w8(ecx.wrapping_add(edi.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                let addo = ebp;
                { let v = (self.m.r32(eax.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(eax.wrapping_add(0x14), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = addo;
                ebx = (self.m.r8(eax.wrapping_add(0x16B9)) as u32);
                ecx = self.m.r32(eax.wrapping_add(8));
                edi = self.m.r32(eax.wrapping_add(0x14));
                self.m.w8(edi.wrapping_add(ecx.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                ebx = self.m.r32(eax.wrapping_add(0x16BC));
                let addo = ebp;
                { let v = (self.m.r32(eax.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(eax.wrapping_add(0x14), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = addo;
                ecx = (ecx & !0xFF) | ((0x10) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_sub((ebx & 0xFF))) & 0xFF);
                esi = (esi & !0xFFFF) | ((((((esi & 0xFFFF)) & 0xFFFF) >> ((ecx & 0xFF) & 31))) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = self.m.r32(esp.wrapping_add(0x18));
                ecx = ebx.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(0x10);
                self.m.w16(eax.wrapping_add(0x16B8), ((esi & 0xFFFF)) as u16);
                esi = self.m.r32(esp.wrapping_add(0x28));
                pc = 0x5B1AF1;
                continue;
            }
            0x5B1AD9 => {
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0xA7C)) as u32)) & 0xFFFF);
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF).wrapping_shl((ecx & 0xFF) & 31)) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                { let v = ((self.m.r16(eax.wrapping_add(0x16B8)) as u32) | (edi & 0xFFFF)) as u16; self.m.w16(eax.wrapping_add(0x16B8), v); }
                fl_a = (((self.m.r16(eax.wrapping_add(0x16B8)) as u32)) & 0xFFFF); fl_b = 0;
                edi = self.m.r32(esp.wrapping_add(0x18));
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                pc = 0x5B1AF1;
                continue;
            }
            0x5B1AF1 => {
                fl_a = esi; fl_b = ebp;
                esi = esi.wrapping_sub(ebp);
                self.m.w32(eax.wrapping_add(0x16BC), (ecx));
                self.m.w32(esp.wrapping_add(0x28), (esi));
                pc = 0x5B1AFD;
                continue;
            }
            0x5B1AFD => {
                edi = (self.m.r16(eax.wrapping_add(0xABE)) as u32);
                ecx = self.m.r32(eax.wrapping_add(0x16BC));
                ebx = 0x10;
                fl_a = ebx; fl_b = edi;
                ebx = ebx.wrapping_sub(edi);
                fl_a = ecx; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x18), (edi));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5B1B73; continue; }
                pc = 0x5B1B19;
                continue;
            }
            0x5B1B19 => {
                esi = (self.m.r16(eax.wrapping_add(0xABC)) as u32);
                edi = esi;
                edi = edi.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = edi; fl_b = 0;
                ecx = self.m.r32(eax.wrapping_add(8));
                { let v = ((self.m.r16(eax.wrapping_add(0x16B8)) as u32) | (edi & 0xFFFF)) as u16; self.m.w16(eax.wrapping_add(0x16B8), v); }
                fl_a = (((self.m.r16(eax.wrapping_add(0x16B8)) as u32)) & 0xFFFF); fl_b = 0;
                ebx = (self.m.r8(eax.wrapping_add(0x16B8)) as u32);
                edi = self.m.r32(eax.wrapping_add(0x14));
                self.m.w8(ecx.wrapping_add(edi.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                let addo = ebp;
                { let v = (self.m.r32(eax.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(eax.wrapping_add(0x14), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = addo;
                ebx = (self.m.r8(eax.wrapping_add(0x16B9)) as u32);
                ecx = self.m.r32(eax.wrapping_add(8));
                edi = self.m.r32(eax.wrapping_add(0x14));
                self.m.w8(edi.wrapping_add(ecx.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                ebx = self.m.r32(eax.wrapping_add(0x16BC));
                let addo = ebp;
                { let v = (self.m.r32(eax.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(eax.wrapping_add(0x14), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = addo;
                ecx = (ecx & !0xFF) | ((0x10) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_sub((ebx & 0xFF))) & 0xFF);
                esi = (esi & !0xFFFF) | ((((((esi & 0xFFFF)) & 0xFFFF) >> ((ecx & 0xFF) & 31))) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = self.m.r32(esp.wrapping_add(0x18));
                ecx = ebx.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(0x10);
                self.m.w16(eax.wrapping_add(0x16B8), ((esi & 0xFFFF)) as u16);
                esi = self.m.r32(esp.wrapping_add(0x28));
                pc = 0x5B1B8A;
                continue;
            }
            0x5B1B73 => {
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(0xABC)) as u32)) & 0xFFFF);
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF).wrapping_shl((ecx & 0xFF) & 31)) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                { let v = ((self.m.r16(eax.wrapping_add(0x16B8)) as u32) | (edi & 0xFFFF)) as u16; self.m.w16(eax.wrapping_add(0x16B8), v); }
                fl_a = (((self.m.r16(eax.wrapping_add(0x16B8)) as u32)) & 0xFFFF); fl_b = 0;
                edi = self.m.r32(esp.wrapping_add(0x18));
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                pc = 0x5B1B8A;
                continue;
            }
            0x5B1B8A => {
                let addo = 0xFFFFFFFD;
                esi = esi.wrapping_add(0xFFFFFFFD);
                fl_a = esi; fl_b = addo;
                fl_a = ecx; fl_b = 0xE;
                self.m.w32(eax.wrapping_add(0x16BC), (ecx));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5B1BEB; continue; }
                pc = 0x5B1B98;
                continue;
            }
            0x5B1B98 => {
                edi = esi;
                edi = edi.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = edi; fl_b = 0;
                ecx = self.m.r32(eax.wrapping_add(8));
                { let v = ((self.m.r16(eax.wrapping_add(0x16B8)) as u32) | (edi & 0xFFFF)) as u16; self.m.w16(eax.wrapping_add(0x16B8), v); }
                fl_a = (((self.m.r16(eax.wrapping_add(0x16B8)) as u32)) & 0xFFFF); fl_b = 0;
                ebx = (self.m.r8(eax.wrapping_add(0x16B8)) as u32);
                edi = self.m.r32(eax.wrapping_add(0x14));
                self.m.w8(ecx.wrapping_add(edi.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                let addo = ebp;
                { let v = (self.m.r32(eax.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(eax.wrapping_add(0x14), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = addo;
                ebx = (self.m.r8(eax.wrapping_add(0x16B9)) as u32);
                edi = self.m.r32(eax.wrapping_add(0x14));
                ecx = self.m.r32(eax.wrapping_add(8));
                self.m.w8(edi.wrapping_add(ecx.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                ebx = self.m.r32(eax.wrapping_add(0x16BC));
                let addo = ebp;
                { let v = (self.m.r32(eax.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(eax.wrapping_add(0x14), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = addo;
                ecx = (ecx & !0xFF) | ((0x10) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_sub((ebx & 0xFF))) & 0xFF);
                esi = (esi & !0xFFFF) | ((((((esi & 0xFFFF)) & 0xFFFF) >> ((ecx & 0xFF) & 31))) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = 0xFFFFFFF2;
                ebx = ebx.wrapping_add(0xFFFFFFF2);
                fl_a = ebx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x16BC), (ebx));
                self.m.w16(eax.wrapping_add(0x16B8), ((esi & 0xFFFF)) as u16);
                pc = 0x5B1DF6;
                continue;
            }
            0x5B1BEB => {
                esi = esi.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = esi; fl_b = 0;
                { let v = ((self.m.r16(eax.wrapping_add(0x16B8)) as u32) | (esi & 0xFFFF)) as u16; self.m.w16(eax.wrapping_add(0x16B8), v); }
                fl_a = (((self.m.r16(eax.wrapping_add(0x16B8)) as u32)) & 0xFFFF); fl_b = 0;
                let addo = 2;
                ecx = ecx.wrapping_add(2);
                fl_a = ecx; fl_b = addo;
                pc = 0x5B1DF0;
                continue;
            }
            0x5B1BFC => {
                fl_a = esi; fl_b = 0xA;
                ecx = self.m.r32(eax.wrapping_add(0x16BC));
                ebx = 0x10;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5B1D04; continue; }
                pc = 0x5B1C10;
                continue;
            }
            0x5B1C10 => {
                edi = (self.m.r16(eax.wrapping_add(0xAC2)) as u32);
                fl_a = ebx; fl_b = edi;
                ebx = ebx.wrapping_sub(edi);
                fl_a = ecx; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x18), (edi));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5B1C7B; continue; }
                pc = 0x5B1C21;
                continue;
            }
            0x5B1C21 => {
                esi = (self.m.r16(eax.wrapping_add(0xAC0)) as u32);
                edi = esi;
                edi = edi.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = edi; fl_b = 0;
                ecx = self.m.r32(eax.wrapping_add(8));
                { let v = ((self.m.r16(eax.wrapping_add(0x16B8)) as u32) | (edi & 0xFFFF)) as u16; self.m.w16(eax.wrapping_add(0x16B8), v); }
                fl_a = (((self.m.r16(eax.wrapping_add(0x16B8)) as u32)) & 0xFFFF); fl_b = 0;
                ebx = (self.m.r8(eax.wrapping_add(0x16B8)) as u32);
                edi = self.m.r32(eax.wrapping_add(0x14));
                self.m.w8(ecx.wrapping_add(edi.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                let addo = ebp;
                { let v = (self.m.r32(eax.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(eax.wrapping_add(0x14), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = addo;
                ebx = (self.m.r8(eax.wrapping_add(0x16B9)) as u32);
                ecx = self.m.r32(eax.wrapping_add(8));
                edi = self.m.r32(eax.wrapping_add(0x14));
                self.m.w8(edi.wrapping_add(ecx.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                ebx = self.m.r32(eax.wrapping_add(0x16BC));
                let addo = ebp;
                { let v = (self.m.r32(eax.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(eax.wrapping_add(0x14), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = addo;
                ecx = (ecx & !0xFF) | ((0x10) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_sub((ebx & 0xFF))) & 0xFF);
                esi = (esi & !0xFFFF) | ((((((esi & 0xFFFF)) & 0xFFFF) >> ((ecx & 0xFF) & 31))) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = self.m.r32(esp.wrapping_add(0x18));
                ecx = ebx.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(0x10);
                self.m.w16(eax.wrapping_add(0x16B8), ((esi & 0xFFFF)) as u16);
                esi = self.m.r32(esp.wrapping_add(0x28));
                pc = 0x5B1C92;
                continue;
            }
            0x5B1C7B => {
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(0xAC0)) as u32)) & 0xFFFF);
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF).wrapping_shl((ecx & 0xFF) & 31)) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                { let v = ((self.m.r16(eax.wrapping_add(0x16B8)) as u32) | (edi & 0xFFFF)) as u16; self.m.w16(eax.wrapping_add(0x16B8), v); }
                fl_a = (((self.m.r16(eax.wrapping_add(0x16B8)) as u32)) & 0xFFFF); fl_b = 0;
                edi = self.m.r32(esp.wrapping_add(0x18));
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                pc = 0x5B1C92;
                continue;
            }
            0x5B1C92 => {
                let addo = 0xFFFFFFFD;
                esi = esi.wrapping_add(0xFFFFFFFD);
                fl_a = esi; fl_b = addo;
                fl_a = ecx; fl_b = 0xD;
                self.m.w32(eax.wrapping_add(0x16BC), (ecx));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5B1CF3; continue; }
                pc = 0x5B1CA0;
                continue;
            }
            0x5B1CA0 => {
                edi = esi;
                edi = edi.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = edi; fl_b = 0;
                ecx = self.m.r32(eax.wrapping_add(8));
                { let v = ((self.m.r16(eax.wrapping_add(0x16B8)) as u32) | (edi & 0xFFFF)) as u16; self.m.w16(eax.wrapping_add(0x16B8), v); }
                fl_a = (((self.m.r16(eax.wrapping_add(0x16B8)) as u32)) & 0xFFFF); fl_b = 0;
                ebx = (self.m.r8(eax.wrapping_add(0x16B8)) as u32);
                edi = self.m.r32(eax.wrapping_add(0x14));
                self.m.w8(ecx.wrapping_add(edi.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                let addo = ebp;
                { let v = (self.m.r32(eax.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(eax.wrapping_add(0x14), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = addo;
                ebx = (self.m.r8(eax.wrapping_add(0x16B9)) as u32);
                edi = self.m.r32(eax.wrapping_add(0x14));
                ecx = self.m.r32(eax.wrapping_add(8));
                self.m.w8(edi.wrapping_add(ecx.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                ebx = self.m.r32(eax.wrapping_add(0x16BC));
                let addo = ebp;
                { let v = (self.m.r32(eax.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(eax.wrapping_add(0x14), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = addo;
                ecx = (ecx & !0xFF) | ((0x10) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_sub((ebx & 0xFF))) & 0xFF);
                esi = (esi & !0xFFFF) | ((((((esi & 0xFFFF)) & 0xFFFF) >> ((ecx & 0xFF) & 31))) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = 0xFFFFFFF3;
                ebx = ebx.wrapping_add(0xFFFFFFF3);
                fl_a = ebx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x16BC), (ebx));
                self.m.w16(eax.wrapping_add(0x16B8), ((esi & 0xFFFF)) as u16);
                pc = 0x5B1DF6;
                continue;
            }
            0x5B1CF3 => {
                esi = esi.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = esi; fl_b = 0;
                { let v = ((self.m.r16(eax.wrapping_add(0x16B8)) as u32) | (esi & 0xFFFF)) as u16; self.m.w16(eax.wrapping_add(0x16B8), v); }
                fl_a = (((self.m.r16(eax.wrapping_add(0x16B8)) as u32)) & 0xFFFF); fl_b = 0;
                let addo = 3;
                ecx = ecx.wrapping_add(3);
                fl_a = ecx; fl_b = addo;
                pc = 0x5B1DF0;
                continue;
            }
            0x5B1D04 => {
                edi = (self.m.r16(eax.wrapping_add(0xAC6)) as u32);
                fl_a = ebx; fl_b = edi;
                ebx = ebx.wrapping_sub(edi);
                fl_a = ecx; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x18), (edi));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5B1D6F; continue; }
                pc = 0x5B1D15;
                continue;
            }
            0x5B1D15 => {
                esi = (self.m.r16(eax.wrapping_add(0xAC4)) as u32);
                edi = esi;
                edi = edi.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = edi; fl_b = 0;
                ecx = self.m.r32(eax.wrapping_add(8));
                { let v = ((self.m.r16(eax.wrapping_add(0x16B8)) as u32) | (edi & 0xFFFF)) as u16; self.m.w16(eax.wrapping_add(0x16B8), v); }
                fl_a = (((self.m.r16(eax.wrapping_add(0x16B8)) as u32)) & 0xFFFF); fl_b = 0;
                ebx = (self.m.r8(eax.wrapping_add(0x16B8)) as u32);
                edi = self.m.r32(eax.wrapping_add(0x14));
                self.m.w8(ecx.wrapping_add(edi.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                let addo = ebp;
                { let v = (self.m.r32(eax.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(eax.wrapping_add(0x14), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = addo;
                ebx = (self.m.r8(eax.wrapping_add(0x16B9)) as u32);
                ecx = self.m.r32(eax.wrapping_add(8));
                edi = self.m.r32(eax.wrapping_add(0x14));
                self.m.w8(edi.wrapping_add(ecx.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                ebx = self.m.r32(eax.wrapping_add(0x16BC));
                let addo = ebp;
                { let v = (self.m.r32(eax.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(eax.wrapping_add(0x14), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = addo;
                ecx = (ecx & !0xFF) | ((0x10) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_sub((ebx & 0xFF))) & 0xFF);
                esi = (esi & !0xFFFF) | ((((((esi & 0xFFFF)) & 0xFFFF) >> ((ecx & 0xFF) & 31))) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = self.m.r32(esp.wrapping_add(0x18));
                ecx = ebx.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(0x10);
                self.m.w16(eax.wrapping_add(0x16B8), ((esi & 0xFFFF)) as u16);
                esi = self.m.r32(esp.wrapping_add(0x28));
                pc = 0x5B1D86;
                continue;
            }
            0x5B1D6F => {
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(0xAC4)) as u32)) & 0xFFFF);
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF).wrapping_shl((ecx & 0xFF) & 31)) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                { let v = ((self.m.r16(eax.wrapping_add(0x16B8)) as u32) | (edi & 0xFFFF)) as u16; self.m.w16(eax.wrapping_add(0x16B8), v); }
                fl_a = (((self.m.r16(eax.wrapping_add(0x16B8)) as u32)) & 0xFFFF); fl_b = 0;
                edi = self.m.r32(esp.wrapping_add(0x18));
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                pc = 0x5B1D86;
                continue;
            }
            0x5B1D86 => {
                let addo = 0xFFFFFFF5;
                esi = esi.wrapping_add(0xFFFFFFF5);
                fl_a = esi; fl_b = addo;
                fl_a = ecx; fl_b = 9;
                self.m.w32(eax.wrapping_add(0x16BC), (ecx));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5B1DE4; continue; }
                pc = 0x5B1D94;
                continue;
            }
            0x5B1D94 => {
                edi = esi;
                edi = edi.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = edi; fl_b = 0;
                ecx = self.m.r32(eax.wrapping_add(8));
                { let v = ((self.m.r16(eax.wrapping_add(0x16B8)) as u32) | (edi & 0xFFFF)) as u16; self.m.w16(eax.wrapping_add(0x16B8), v); }
                fl_a = (((self.m.r16(eax.wrapping_add(0x16B8)) as u32)) & 0xFFFF); fl_b = 0;
                ebx = (self.m.r8(eax.wrapping_add(0x16B8)) as u32);
                edi = self.m.r32(eax.wrapping_add(0x14));
                self.m.w8(ecx.wrapping_add(edi.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                let addo = ebp;
                { let v = (self.m.r32(eax.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(eax.wrapping_add(0x14), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = addo;
                ebx = (self.m.r8(eax.wrapping_add(0x16B9)) as u32);
                edi = self.m.r32(eax.wrapping_add(0x14));
                ecx = self.m.r32(eax.wrapping_add(8));
                self.m.w8(edi.wrapping_add(ecx.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                ebx = self.m.r32(eax.wrapping_add(0x16BC));
                let addo = ebp;
                { let v = (self.m.r32(eax.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(eax.wrapping_add(0x14), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = addo;
                ecx = (ecx & !0xFF) | ((0x10) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_sub((ebx & 0xFF))) & 0xFF);
                esi = (esi & !0xFFFF) | ((((((esi & 0xFFFF)) & 0xFFFF) >> ((ecx & 0xFF) & 31))) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = 0xFFFFFFF7;
                ebx = ebx.wrapping_add(0xFFFFFFF7);
                fl_a = ebx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x16BC), (ebx));
                self.m.w16(eax.wrapping_add(0x16B8), ((esi & 0xFFFF)) as u16);
                pc = 0x5B1DF6;
                continue;
            }
            0x5B1DE4 => {
                esi = esi.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = esi; fl_b = 0;
                { let v = ((self.m.r16(eax.wrapping_add(0x16B8)) as u32) | (esi & 0xFFFF)) as u16; self.m.w16(eax.wrapping_add(0x16B8), v); }
                fl_a = (((self.m.r16(eax.wrapping_add(0x16B8)) as u32)) & 0xFFFF); fl_b = 0;
                let addo = 7;
                ecx = ecx.wrapping_add(7);
                fl_a = ecx; fl_b = addo;
                pc = 0x5B1DF0;
                continue;
            }
            0x5B1DF0 => {
                self.m.w32(eax.wrapping_add(0x16BC), (ecx));
                pc = 0x5B1DF6;
                continue;
            }
            0x5B1DF6 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (edx));
                if fl_a != 0 { pc = 0x5B1E0E; continue; }
                pc = 0x5B1E04;
                continue;
            }
            0x5B1E04 => {
                ecx = 0x8A;
                edi = esi.wrapping_add(3);
                pc = 0x5B1E24;
                continue;
            }
            0x5B1E0E => {
                fl_a = edx; fl_b = ecx;
                if fl_a != fl_b { pc = 0x5B1E1C; continue; }
                pc = 0x5B1E12;
                continue;
            }
            0x5B1E12 => {
                ecx = 6;
                edi = ecx.wrapping_sub(3);
                pc = 0x5B1E24;
                continue;
            }
            0x5B1E1C => {
                ecx = 7;
                edi = ecx.wrapping_sub(3);
                pc = 0x5B1E24;
                continue;
            }
            0x5B1E24 => {
                let addo = 4;
                { let v = (self.m.r32(esp.wrapping_add(0x14)).wrapping_add(4)); self.m.w32(esp.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = ebp;
                { let v = (self.m.r32(esp.wrapping_add(0x1C)).wrapping_sub(ebp)); self.m.w32(esp.wrapping_add(0x1C), v); }
                if fl_a != fl_b { pc = 0x5B1980; continue; }
                pc = 0x5B1E33;
                continue;
            }
            0x5B1E33 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5b1e40 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5b1e40(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5B1E40, 0);
        let mut pc = 0x5B1E40u32;
        loop {
            match pc {
            0x5B1E40 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi.wrapping_add(0xB1C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(0x94);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5B1E56);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b1840(&mut r) { self.gen_bt.push(0x5B1E56); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5B1E40, 0x5B1E56);
                ecx = self.m.r32(esi.wrapping_add(0xB28));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(0x988);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5B1E69);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b1840(&mut r) { self.gen_bt.push(0x5B1E69); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5B1E40, 0x5B1E69);
                edx = esi.wrapping_add(0xB30);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5B1E75);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b1640(&mut r) { self.gen_bt.push(0x5B1E75); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5B1E40, 0x5B1E75);
                eax = 0x12;
                pc = 0x5B1E80;
                continue;
            }
            0x5B1E80 => {
                ecx = (self.m.r8(eax.wrapping_add(0x645514)) as u32);
                fl_a = (((self.m.r16(esi.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0xA7E)) as u32)) & 0xFFFF); fl_b = ((0) & 0xFFFF);
                if fl_a != fl_b { pc = 0x5B1EFD; continue; }
                pc = 0x5B1E92;
                continue;
            }
            0x5B1E92 => {
                edx = (self.m.r8(eax.wrapping_add(0x645513)) as u32);
                fl_a = (((self.m.r16(esi.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0xA7E)) as u32)) & 0xFFFF); fl_b = ((0) & 0xFFFF);
                if fl_a != fl_b { pc = 0x5B1EDC; continue; }
                pc = 0x5B1EA4;
                continue;
            }
            0x5B1EA4 => {
                ecx = (self.m.r8(eax.wrapping_add(0x645512)) as u32);
                fl_a = (((self.m.r16(esi.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0xA7E)) as u32)) & 0xFFFF); fl_b = ((0) & 0xFFFF);
                if fl_a != fl_b { pc = 0x5B1EEB; continue; }
                pc = 0x5B1EB6;
                continue;
            }
            0x5B1EB6 => {
                edx = (self.m.r8(eax.wrapping_add(0x645511)) as u32);
                fl_a = (((self.m.r16(esi.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0xA7E)) as u32)) & 0xFFFF); fl_b = ((0) & 0xFFFF);
                if fl_a != fl_b { pc = 0x5B1EFA; continue; }
                pc = 0x5B1EC8;
                continue;
            }
            0x5B1EC8 => {
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                fl_a = eax; fl_b = 3;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5B1E80; continue; }
                pc = 0x5B1ED0;
                continue;
            }
            0x5B1ED0 => {
                ecx = eax.wrapping_add(eax.wrapping_mul(2)).wrapping_add(0x11);
                let addo = ecx;
                { let v = (self.m.r32(esi.wrapping_add(0x16A8)).wrapping_add(ecx)); self.m.w32(esi.wrapping_add(0x16A8), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x16A8)); fl_b = addo;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5B1EDC => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                ecx = eax.wrapping_add(eax.wrapping_mul(2)).wrapping_add(0x11);
                let addo = ecx;
                { let v = (self.m.r32(esi.wrapping_add(0x16A8)).wrapping_add(ecx)); self.m.w32(esi.wrapping_add(0x16A8), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x16A8)); fl_b = addo;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5B1EEB => {
                fl_a = eax; fl_b = 2;
                eax = eax.wrapping_sub(2);
                ecx = eax.wrapping_add(eax.wrapping_mul(2)).wrapping_add(0x11);
                let addo = ecx;
                { let v = (self.m.r32(esi.wrapping_add(0x16A8)).wrapping_add(ecx)); self.m.w32(esi.wrapping_add(0x16A8), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x16A8)); fl_b = addo;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5B1EFA => {
                fl_a = eax; fl_b = 3;
                eax = eax.wrapping_sub(3);
                pc = 0x5B1EFD;
                continue;
            }
            0x5B1EFD => {
                ecx = eax.wrapping_add(eax.wrapping_mul(2)).wrapping_add(0x11);
                let addo = ecx;
                { let v = (self.m.r32(esi.wrapping_add(0x16A8)).wrapping_add(ecx)); self.m.w32(esi.wrapping_add(0x16A8), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x16A8)); fl_b = addo;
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

    /// WA 0x5b1f10 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5b1f10(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5B1F10, 0);
        let mut pc = 0x5B1F10u32;
        loop {
            match pc {
            0x5B1F10 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax.wrapping_add(0x16BC));
                fl_a = ecx; fl_b = 0xB;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x14));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = 1;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5B1F87; continue; }
                pc = 0x5B1F29;
                continue;
            }
            0x5B1F29 => {
                esi = self.m.r32(esp.wrapping_add(0x18));
                let addo = 0xFFFFFEFF;
                esi = esi.wrapping_add(0xFFFFFEFF);
                fl_a = esi; fl_b = addo;
                edx = esi;
                edx = edx.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = edx; fl_b = 0;
                ecx = self.m.r32(eax.wrapping_add(0x14));
                { let v = ((self.m.r16(eax.wrapping_add(0x16B8)) as u32) | (edx & 0xFFFF)) as u16; self.m.w16(eax.wrapping_add(0x16B8), v); }
                fl_a = (((self.m.r16(eax.wrapping_add(0x16B8)) as u32)) & 0xFFFF); fl_b = 0;
                ebx = (self.m.r8(eax.wrapping_add(0x16B8)) as u32);
                edx = self.m.r32(eax.wrapping_add(8));
                self.m.w8(ecx.wrapping_add(edx.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                let addo = ebp;
                { let v = (self.m.r32(eax.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(eax.wrapping_add(0x14), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = addo;
                ebx = (self.m.r8(eax.wrapping_add(0x16B9)) as u32);
                ecx = self.m.r32(eax.wrapping_add(0x14));
                edx = self.m.r32(eax.wrapping_add(8));
                self.m.w8(ecx.wrapping_add(edx.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                edx = self.m.r32(eax.wrapping_add(0x16BC));
                let addo = ebp;
                { let v = (self.m.r32(eax.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(eax.wrapping_add(0x14), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = addo;
                ebx = self.m.r32(esp.wrapping_add(0x20));
                ecx = (ecx & !0xFF) | ((0x10) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = (((edx & 0xFF)) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_sub((edx & 0xFF))) & 0xFF);
                esi = (esi & !0xFFFF) | ((((((esi & 0xFFFF)) & 0xFFFF) >> ((ecx & 0xFF) & 31))) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = 0xFFFFFFF5;
                edx = edx.wrapping_add(0xFFFFFFF5);
                fl_a = edx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x16BC), (edx));
                self.m.w16(eax.wrapping_add(0x16B8), ((esi & 0xFFFF)) as u16);
                pc = 0x5B1FA3;
                continue;
            }
            0x5B1F87 => {
                edx = self.m.r32(esp.wrapping_add(0x18));
                let addo = 0xFFFFFEFF;
                edx = edx.wrapping_add(0xFFFFFEFF);
                fl_a = edx; fl_b = addo;
                edx = edx.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = edx; fl_b = 0;
                { let v = ((self.m.r16(eax.wrapping_add(0x16B8)) as u32) | (edx & 0xFFFF)) as u16; self.m.w16(eax.wrapping_add(0x16B8), v); }
                fl_a = (((self.m.r16(eax.wrapping_add(0x16B8)) as u32)) & 0xFFFF); fl_b = 0;
                let addo = 5;
                ecx = ecx.wrapping_add(5);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x16BC), (ecx));
                pc = 0x5B1FA3;
                continue;
            }
            0x5B1FA3 => {
                ecx = self.m.r32(eax.wrapping_add(0x16BC));
                fl_a = ecx; fl_b = 0xB;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5B200D; continue; }
                pc = 0x5B1FAE;
                continue;
            }
            0x5B1FAE => {
                esi = self.m.r32(esp.wrapping_add(0x1C));
                let addo = 0xFFFFFFFF;
                esi = esi.wrapping_add(0xFFFFFFFF);
                fl_a = esi; fl_b = addo;
                edx = esi;
                edx = edx.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = edx; fl_b = 0;
                ecx = self.m.r32(eax.wrapping_add(0x14));
                self.m.w32(esp.wrapping_add(0x10), (ebx));
                { let v = ((self.m.r16(eax.wrapping_add(0x16B8)) as u32) | (edx & 0xFFFF)) as u16; self.m.w16(eax.wrapping_add(0x16B8), v); }
                fl_a = (((self.m.r16(eax.wrapping_add(0x16B8)) as u32)) & 0xFFFF); fl_b = 0;
                ebx = (self.m.r8(eax.wrapping_add(0x16B8)) as u32);
                edx = self.m.r32(eax.wrapping_add(8));
                self.m.w8(ecx.wrapping_add(edx.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                let addo = ebp;
                { let v = (self.m.r32(eax.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(eax.wrapping_add(0x14), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = addo;
                ebx = (self.m.r8(eax.wrapping_add(0x16B9)) as u32);
                ecx = self.m.r32(eax.wrapping_add(0x14));
                edx = self.m.r32(eax.wrapping_add(8));
                self.m.w8(ecx.wrapping_add(edx.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                edx = self.m.r32(eax.wrapping_add(0x16BC));
                let addo = ebp;
                { let v = (self.m.r32(eax.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(eax.wrapping_add(0x14), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = addo;
                ebx = self.m.r32(esp.wrapping_add(0x10));
                ecx = (ecx & !0xFF) | ((0x10) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = (((edx & 0xFF)) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_sub((edx & 0xFF))) & 0xFF);
                esi = (esi & !0xFFFF) | ((((((esi & 0xFFFF)) & 0xFFFF) >> ((ecx & 0xFF) & 31))) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = 0xFFFFFFF5;
                edx = edx.wrapping_add(0xFFFFFFF5);
                fl_a = edx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x16BC), (edx));
                self.m.w16(eax.wrapping_add(0x16B8), ((esi & 0xFFFF)) as u16);
                pc = 0x5B2026;
                continue;
            }
            0x5B200D => {
                edx = self.m.r32(esp.wrapping_add(0x1C));
                let addo = 0xFFFFFFFF;
                edx = edx.wrapping_add(0xFFFFFFFF);
                fl_a = edx; fl_b = addo;
                edx = edx.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = edx; fl_b = 0;
                { let v = ((self.m.r16(eax.wrapping_add(0x16B8)) as u32) | (edx & 0xFFFF)) as u16; self.m.w16(eax.wrapping_add(0x16B8), v); }
                fl_a = (((self.m.r16(eax.wrapping_add(0x16B8)) as u32)) & 0xFFFF); fl_b = 0;
                let addo = 5;
                ecx = ecx.wrapping_add(5);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x16BC), (ecx));
                pc = 0x5B2026;
                continue;
            }
            0x5B2026 => {
                ecx = self.m.r32(eax.wrapping_add(0x16BC));
                fl_a = ecx; fl_b = 0xC;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5B208C; continue; }
                pc = 0x5B2031;
                continue;
            }
            0x5B2031 => {
                esi = ebx.wrapping_sub(4);
                edx = esi;
                edx = edx.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = edx; fl_b = 0;
                ecx = self.m.r32(eax.wrapping_add(0x14));
                self.m.w32(esp.wrapping_add(0x10), (ebx));
                { let v = ((self.m.r16(eax.wrapping_add(0x16B8)) as u32) | (edx & 0xFFFF)) as u16; self.m.w16(eax.wrapping_add(0x16B8), v); }
                fl_a = (((self.m.r16(eax.wrapping_add(0x16B8)) as u32)) & 0xFFFF); fl_b = 0;
                ebx = (self.m.r8(eax.wrapping_add(0x16B8)) as u32);
                edx = self.m.r32(eax.wrapping_add(8));
                self.m.w8(ecx.wrapping_add(edx.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                let addo = ebp;
                { let v = (self.m.r32(eax.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(eax.wrapping_add(0x14), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = addo;
                ebx = (self.m.r8(eax.wrapping_add(0x16B9)) as u32);
                ecx = self.m.r32(eax.wrapping_add(0x14));
                edx = self.m.r32(eax.wrapping_add(8));
                self.m.w8(ecx.wrapping_add(edx.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                edx = self.m.r32(eax.wrapping_add(0x16BC));
                let addo = ebp;
                { let v = (self.m.r32(eax.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(eax.wrapping_add(0x14), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = addo;
                ebx = self.m.r32(esp.wrapping_add(0x10));
                ecx = (ecx & !0xFF) | ((0x10) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = (((edx & 0xFF)) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_sub((edx & 0xFF))) & 0xFF);
                esi = (esi & !0xFFFF) | ((((((esi & 0xFFFF)) & 0xFFFF) >> ((ecx & 0xFF) & 31))) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = 0xFFFFFFF4;
                edx = edx.wrapping_add(0xFFFFFFF4);
                fl_a = edx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x16BC), (edx));
                self.m.w16(eax.wrapping_add(0x16B8), ((esi & 0xFFFF)) as u16);
                pc = 0x5B20A1;
                continue;
            }
            0x5B208C => {
                edx = ebx.wrapping_sub(4);
                edx = edx.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = edx; fl_b = 0;
                { let v = ((self.m.r16(eax.wrapping_add(0x16B8)) as u32) | (edx & 0xFFFF)) as u16; self.m.w16(eax.wrapping_add(0x16B8), v); }
                fl_a = (((self.m.r16(eax.wrapping_add(0x16B8)) as u32)) & 0xFFFF); fl_b = 0;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x16BC), (ecx));
                pc = 0x5B20A1;
                continue;
            }
            0x5B20A1 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5B2143; continue; }
                pc = 0x5B20AB;
                continue;
            }
            0x5B20AB => {
                pc = 0x5B20B0;
                continue;
            }
            0x5B20B0 => {
                ecx = self.m.r32(eax.wrapping_add(0x16BC));
                fl_a = ecx; fl_b = 0xD;
                edx = (self.m.r8(edi.wrapping_add(0x645514)) as u32);
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5B211E; continue; }
                pc = 0x5B20C2;
                continue;
            }
            0x5B20C2 => {
                esi = (self.m.r16(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0xA7E)) as u32);
                edx = esi;
                edx = edx.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = edx; fl_b = 0;
                ecx = self.m.r32(eax.wrapping_add(0x14));
                { let v = ((self.m.r16(eax.wrapping_add(0x16B8)) as u32) | (edx & 0xFFFF)) as u16; self.m.w16(eax.wrapping_add(0x16B8), v); }
                fl_a = (((self.m.r16(eax.wrapping_add(0x16B8)) as u32)) & 0xFFFF); fl_b = 0;
                ebx = (self.m.r8(eax.wrapping_add(0x16B8)) as u32);
                edx = self.m.r32(eax.wrapping_add(8));
                self.m.w8(ecx.wrapping_add(edx.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                let addo = ebp;
                { let v = (self.m.r32(eax.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(eax.wrapping_add(0x14), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = addo;
                ebx = (self.m.r8(eax.wrapping_add(0x16B9)) as u32);
                ecx = self.m.r32(eax.wrapping_add(0x14));
                edx = self.m.r32(eax.wrapping_add(8));
                self.m.w8(ecx.wrapping_add(edx.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                edx = self.m.r32(eax.wrapping_add(0x16BC));
                let addo = ebp;
                { let v = (self.m.r32(eax.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(eax.wrapping_add(0x14), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = addo;
                ebx = self.m.r32(esp.wrapping_add(0x20));
                ecx = (ecx & !0xFF) | ((0x10) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = (((edx & 0xFF)) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_sub((edx & 0xFF))) & 0xFF);
                esi = (esi & !0xFFFF) | ((((((esi & 0xFFFF)) & 0xFFFF) >> ((ecx & 0xFF) & 31))) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = 0xFFFFFFF3;
                edx = edx.wrapping_add(0xFFFFFFF3);
                fl_a = edx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x16BC), (edx));
                self.m.w16(eax.wrapping_add(0x16B8), ((esi & 0xFFFF)) as u16);
                pc = 0x5B2139;
                continue;
            }
            0x5B211E => {
                edx = (edx & !0xFFFF) | (((self.m.r16(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0xA7E)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF).wrapping_shl((ecx & 0xFF) & 31)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                { let v = ((self.m.r16(eax.wrapping_add(0x16B8)) as u32) | (edx & 0xFFFF)) as u16; self.m.w16(eax.wrapping_add(0x16B8), v); }
                fl_a = (((self.m.r16(eax.wrapping_add(0x16B8)) as u32)) & 0xFFFF); fl_b = 0;
                let addo = 3;
                ecx = ecx.wrapping_add(3);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x16BC), (ecx));
                pc = 0x5B2139;
                continue;
            }
            0x5B2139 => {
                let addo = ebp;
                edi = edi.wrapping_add(ebp);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5B20B0; continue; }
                pc = 0x5B2143;
                continue;
            }
            0x5B2143 => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                let addo = 0xFFFFFFFF;
                ecx = ecx.wrapping_add(0xFFFFFFFF);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = eax.wrapping_add(0x94);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5B2156);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b1930(&mut r) { self.gen_bt.push(0x5B2156); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5B1F10, 0x5B2156);
                edx = self.m.r32(esp.wrapping_add(0x1C));
                let addo = 0xFFFFFFFF;
                edx = edx.wrapping_add(0xFFFFFFFF);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = eax.wrapping_add(0x988);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5B2169);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b1930(&mut r) { self.gen_bt.push(0x5B2169); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5B1F10, 0x5B2169);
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
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5b2180 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5b2180(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5B2180, 0);
        let mut pc = 0x5B2180u32;
        loop {
            match pc {
            0x5B2180 => {
                ecx = self.m.r32(esi.wrapping_add(0x16BC));
                fl_a = ecx; fl_b = 0xD;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0xC));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                ebp = 1;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5B21E5; continue; }
                pc = 0x5B2199;
                continue;
            }
            0x5B2199 => {
                edx = self.m.r32(esi.wrapping_add(0x14));
                eax = eax.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = eax; fl_b = 0;
                ecx = self.m.r32(esi.wrapping_add(8));
                { let v = ((self.m.r16(esi.wrapping_add(0x16B8)) as u32) | (eax & 0xFFFF)) as u16; self.m.w16(esi.wrapping_add(0x16B8), v); }
                fl_a = (((self.m.r16(esi.wrapping_add(0x16B8)) as u32)) & 0xFFFF); fl_b = 0;
                eax = (eax & !0xFF) | (((self.m.r8(esi.wrapping_add(0x16B8)) as u32)) & 0xFF);
                self.m.w8(ecx.wrapping_add(edx.wrapping_mul(1)), ((eax & 0xFF)) as u8);
                let addo = ebp;
                { let v = (self.m.r32(esi.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x14));
                ecx = self.m.r32(esi.wrapping_add(8));
                edx = (edx & !0xFF) | (((self.m.r8(esi.wrapping_add(0x16B9)) as u32)) & 0xFF);
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)), ((edx & 0xFF)) as u8);
                eax = self.m.r32(esi.wrapping_add(0x16BC));
                let addo = ebp;
                { let v = (self.m.r32(esi.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = addo;
                ecx = (ecx & !0xFF) | ((0x10) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = (((eax & 0xFF)) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_sub((eax & 0xFF))) & 0xFF);
                edi = (edi & !0xFFFF) | ((((((edi & 0xFFFF)) & 0xFFFF) >> ((ecx & 0xFF) & 31))) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = 0xFFFFFFF3;
                eax = eax.wrapping_add(0xFFFFFFF3);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x16BC), (eax));
                self.m.w16(esi.wrapping_add(0x16B8), ((edi & 0xFFFF)) as u16);
                pc = 0x5B21F7;
                continue;
            }
            0x5B21E5 => {
                edi = edi.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = edi; fl_b = 0;
                { let v = ((self.m.r16(esi.wrapping_add(0x16B8)) as u32) | (edi & 0xFFFF)) as u16; self.m.w16(esi.wrapping_add(0x16B8), v); }
                fl_a = (((self.m.r16(esi.wrapping_add(0x16B8)) as u32)) & 0xFFFF); fl_b = 0;
                let addo = 3;
                ecx = ecx.wrapping_add(3);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x16BC), (ecx));
                pc = 0x5B21F7;
                continue;
            }
            0x5B21F7 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5B21FE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b2960(&mut r) { self.gen_bt.push(0x5B21FE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5B2180, 0x5B21FE);
                ecx = self.m.r32(esi.wrapping_add(0x14));
                eax = self.m.r32(esi.wrapping_add(8));
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                let addo = ebp;
                { let v = (self.m.r32(esi.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x14));
                edx = self.m.r32(esi.wrapping_add(8));
                self.m.w8(eax.wrapping_add(edx.wrapping_mul(1)), (((ebx >> 8) & 0xFF)) as u8);
                let addo = ebp;
                { let v = (self.m.r32(esi.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x14));
                edx = self.m.r32(esi.wrapping_add(8));
                ecx = (ecx & !0xFF) | (((ebx & 0xFF)) & 0xFF);
                ecx = (ecx & !0xFF) | ((!(ecx & 0xFF)) & 0xFF);
                self.m.w8(eax.wrapping_add(edx.wrapping_mul(1)), ((ecx & 0xFF)) as u8);
                let addo = ebp;
                { let v = (self.m.r32(esi.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x14));
                edx = self.m.r32(esi.wrapping_add(8));
                ecx = ebx;
                ecx = !ecx;
                self.m.w8(eax.wrapping_add(edx.wrapping_mul(1)), (((ecx >> 8) & 0xFF)) as u8);
                let addo = ebp;
                { let v = (self.m.r32(esi.wrapping_add(0x14)).wrapping_add(ebp)); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x14));
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(esi.wrapping_add(8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5B224A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5B224A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5B2180, 0x5B224A);
                let addo = ebx;
                { let v = (self.m.r32(esi.wrapping_add(0x14)).wrapping_add(ebx)); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = addo;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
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

    /// WA 0x5b2260 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5b2260(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5B2260, 0);
        let mut pc = 0x5B2260u32;
        loop {
            match pc {
            0x5B2260 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0xC));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x14));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                fl_a = self.m.r32(esi.wrapping_add(0x84)); fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x1C), (0));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5B22D0; continue; }
                pc = 0x5B227F;
                continue;
            }
            0x5B227F => {
                edi = self.m.r32(esi);
                fl_a = self.m.r32(edi.wrapping_add(0x2C)); fl_b = 2;
                if fl_a != fl_b { pc = 0x5B228F; continue; }
                pc = 0x5B2287;
                continue;
            }
            0x5B2287 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5B228C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b2870(&mut r) { self.gen_bt.push(0x5B228C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5B2260, 0x5B228C);
                self.m.w32(edi.wrapping_add(0x2C), (eax));
                pc = 0x5B228F;
                continue;
            }
            0x5B228F => {
                eax = esi.wrapping_add(0xB18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5B229B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b1640(&mut r) { self.gen_bt.push(0x5B229B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5B2260, 0x5B229B);
                ecx = esi.wrapping_add(0xB24);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5B22A7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b1640(&mut r) { self.gen_bt.push(0x5B22A7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5B2260, 0x5B22A7);
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5B22AE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b1e40(&mut r) { self.gen_bt.push(0x5B22AE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5B2260, 0x5B22AE);
                edx = self.m.r32(esi.wrapping_add(0x16A8));
                ecx = self.m.r32(esi.wrapping_add(0x16AC));
                let addo = 0xA;
                edx = edx.wrapping_add(0xA);
                fl_a = edx; fl_b = addo;
                let addo = 0xA;
                ecx = ecx.wrapping_add(0xA);
                fl_a = ecx; fl_b = addo;
                fl_c = (edx >> (3 - 1)) & 1;
                edx = (edx >> (3 & 31));
                fl_a = edx; fl_b = 0;
                fl_c = (ecx >> (3 - 1)) & 1;
                ecx = (ecx >> (3 & 31));
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = edx;
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                if fl_a > fl_b { pc = 0x5B22D5; continue; }
                pc = 0x5B22CE;
                continue;
            }
            0x5B22CE => {
                pc = 0x5B22D3;
                continue;
            }
            0x5B22D0 => {
                ecx = ebx.wrapping_add(5);
                pc = 0x5B22D3;
                continue;
            }
            0x5B22D3 => {
                edx = ecx;
                pc = 0x5B22D5;
                continue;
            }
            0x5B22D5 => {
                eax = ebx.wrapping_add(4);
                fl_a = eax; fl_b = edx;
                if fl_a > fl_b { pc = 0x5B22F2; continue; }
                pc = 0x5B22DC;
                continue;
            }
            0x5B22DC => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5B22F2; continue; }
                pc = 0x5B22E4;
                continue;
            }
            0x5B22E4 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5B22ED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b2180(&mut r) { self.gen_bt.push(0x5B22ED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5B2260, 0x5B22ED);
                pc = 0x5B2433;
                continue;
            }
            0x5B22F2 => {
                fl_a = self.m.r32(esi.wrapping_add(0x88)); fl_b = 4;
                if fl_a == fl_b { pc = 0x5B23AD; continue; }
                pc = 0x5B22FF;
                continue;
            }
            0x5B22FF => {
                fl_a = ecx; fl_b = edx;
                if fl_a == fl_b { pc = 0x5B23AD; continue; }
                pc = 0x5B2307;
                continue;
            }
            0x5B2307 => {
                ecx = self.m.r32(esi.wrapping_add(0x16BC));
                fl_a = ecx; fl_b = 0xD;
                edi = 1;
                edx = ebp.wrapping_add(4);
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5B236A; continue; }
                pc = 0x5B231A;
                continue;
            }
            0x5B231A => {
                eax = edx;
                eax = eax.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = eax; fl_b = 0;
                ecx = self.m.r32(esi.wrapping_add(0x14));
                { let v = ((self.m.r16(esi.wrapping_add(0x16B8)) as u32) | (eax & 0xFFFF)) as u16; self.m.w16(esi.wrapping_add(0x16B8), v); }
                fl_a = (((self.m.r16(esi.wrapping_add(0x16B8)) as u32)) & 0xFFFF); fl_b = 0;
                ebx = (self.m.r8(esi.wrapping_add(0x16B8)) as u32);
                eax = self.m.r32(esi.wrapping_add(8));
                self.m.w8(ecx.wrapping_add(eax.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                let addo = edi;
                { let v = (self.m.r32(esi.wrapping_add(0x14)).wrapping_add(edi)); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = addo;
                ebx = (self.m.r8(esi.wrapping_add(0x16B9)) as u32);
                ecx = self.m.r32(esi.wrapping_add(0x14));
                eax = self.m.r32(esi.wrapping_add(8));
                self.m.w8(ecx.wrapping_add(eax.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                ebx = self.m.r32(esi.wrapping_add(0x16BC));
                let addo = edi;
                { let v = (self.m.r32(esi.wrapping_add(0x14)).wrapping_add(edi)); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = addo;
                ecx = (ecx & !0xFF) | ((0x10) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_sub((ebx & 0xFF))) & 0xFF);
                edx = (edx & !0xFFFF) | ((((((edx & 0xFFFF)) & 0xFFFF) >> ((ecx & 0xFF) & 31))) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = 0xFFFFFFF3;
                ebx = ebx.wrapping_add(0xFFFFFFF3);
                fl_a = ebx; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x16BC), (ebx));
                self.m.w16(esi.wrapping_add(0x16B8), ((edx & 0xFFFF)) as u16);
                pc = 0x5B237C;
                continue;
            }
            0x5B236A => {
                edx = edx.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = edx; fl_b = 0;
                { let v = ((self.m.r16(esi.wrapping_add(0x16B8)) as u32) | (edx & 0xFFFF)) as u16; self.m.w16(esi.wrapping_add(0x16B8), v); }
                fl_a = (((self.m.r16(esi.wrapping_add(0x16B8)) as u32)) & 0xFFFF); fl_b = 0;
                let addo = 3;
                ecx = ecx.wrapping_add(3);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x16BC), (ecx));
                pc = 0x5B237C;
                continue;
            }
            0x5B237C => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                ecx = self.m.r32(esi.wrapping_add(0xB28));
                edx = self.m.r32(esi.wrapping_add(0xB1C));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = edi;
                edx = edx.wrapping_add(edi);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5B239D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b1f10(&mut r) { self.gen_bt.push(0x5B239D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5B2260, 0x5B239D);
                eax = esi.wrapping_add(0x988);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi.wrapping_add(0x94);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5B242C;
                continue;
            }
            0x5B23AD => {
                ecx = self.m.r32(esi.wrapping_add(0x16BC));
                fl_a = ecx; fl_b = 0xD;
                eax = ebp.wrapping_add(2);
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5B2410; continue; }
                pc = 0x5B23BB;
                continue;
            }
            0x5B23BB => {
                edx = eax;
                edx = edx.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = edx; fl_b = 0;
                ecx = self.m.r32(esi.wrapping_add(0x14));
                edi = 1;
                { let v = ((self.m.r16(esi.wrapping_add(0x16B8)) as u32) | (edx & 0xFFFF)) as u16; self.m.w16(esi.wrapping_add(0x16B8), v); }
                fl_a = (((self.m.r16(esi.wrapping_add(0x16B8)) as u32)) & 0xFFFF); fl_b = 0;
                ebx = (self.m.r8(esi.wrapping_add(0x16B8)) as u32);
                edx = self.m.r32(esi.wrapping_add(8));
                self.m.w8(ecx.wrapping_add(edx.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                let addo = edi;
                { let v = (self.m.r32(esi.wrapping_add(0x14)).wrapping_add(edi)); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = addo;
                ebx = (self.m.r8(esi.wrapping_add(0x16B9)) as u32);
                ecx = self.m.r32(esi.wrapping_add(0x14));
                edx = self.m.r32(esi.wrapping_add(8));
                self.m.w8(ecx.wrapping_add(edx.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                edx = self.m.r32(esi.wrapping_add(0x16BC));
                let addo = edi;
                { let v = (self.m.r32(esi.wrapping_add(0x14)).wrapping_add(edi)); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = addo;
                ecx = (ecx & !0xFF) | ((0x10) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = (((edx & 0xFF)) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_sub((edx & 0xFF))) & 0xFF);
                eax = (eax & !0xFFFF) | ((((((eax & 0xFFFF)) & 0xFFFF) >> ((ecx & 0xFF) & 31))) & 0xFFFF);
                fl_a = (((eax & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = 0xFFFFFFF3;
                edx = edx.wrapping_add(0xFFFFFFF3);
                fl_a = edx; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x16BC), (edx));
                self.m.w16(esi.wrapping_add(0x16B8), ((eax & 0xFFFF)) as u16);
                pc = 0x5B2422;
                continue;
            }
            0x5B2410 => {
                eax = eax.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = eax; fl_b = 0;
                { let v = ((self.m.r16(esi.wrapping_add(0x16B8)) as u32) | (eax & 0xFFFF)) as u16; self.m.w16(esi.wrapping_add(0x16B8), v); }
                fl_a = (((self.m.r16(esi.wrapping_add(0x16B8)) as u32)) & 0xFFFF); fl_b = 0;
                let addo = 3;
                ecx = ecx.wrapping_add(3);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x16BC), (ecx));
                pc = 0x5B2422;
                continue;
            }
            0x5B2422 => {
                { let v = 0x645A80; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x645600; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5B242C;
                continue;
            }
            0x5B242C => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5B2433);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b2450(&mut r) { self.gen_bt.push(0x5B2433); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5B2260, 0x5B2433);
                pc = 0x5B2433;
                continue;
            }
            0x5B2433 => {
                edx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5B243A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b1250(&mut r) { self.gen_bt.push(0x5B243A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5B2260, 0x5B243A);
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x5B2445; continue; }
                pc = 0x5B243E;
                continue;
            }
            0x5B243E => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5B2445);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b2960(&mut r) { self.gen_bt.push(0x5B2445); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5B2260, 0x5B2445);
                pc = 0x5B2445;
                continue;
            }
            0x5B2445 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x5b2450 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5b2450(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5B2450, 0);
        let mut pc = 0x5B2450u32;
        loop {
            match pc {
            0x5B2450 => {
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0x16A0)); fl_b = ecx;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ecx.wrapping_add(1);
                if fl_a == fl_b { pc = 0x5B27C3; continue; }
                pc = 0x5B2468;
                continue;
            }
            0x5B2468 => {
                pc = 0x5B2474;
                continue;
            }
            0x5B2470 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x5B2474;
                continue;
            }
            0x5B2474 => {
                edx = self.m.r32(eax.wrapping_add(0x16A4));
                ebp = (self.m.r16(edx.wrapping_add(ecx.wrapping_mul(2))) as u32);
                edx = self.m.r32(eax.wrapping_add(0x1698));
                esi = (self.m.r8(ecx.wrapping_add(edx.wrapping_mul(1))) as u32);
                let addo = ebx;
                ecx = ecx.wrapping_add(ebx);
                fl_a = ecx; fl_b = addo;
                fl_a = ebp & ebp; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                if fl_a != 0 { pc = 0x5B2527; continue; }
                pc = 0x5B2496;
                continue;
            }
            0x5B2496 => {
                edx = self.m.r32(esp.wrapping_add(0x20));
                edi = (self.m.r16(edx.wrapping_add(esi.wrapping_mul(4)).wrapping_add(2)) as u32);
                ecx = self.m.r32(eax.wrapping_add(0x16BC));
                ebp = 0x10;
                fl_a = ebp; fl_b = edi;
                ebp = ebp.wrapping_sub(edi);
                fl_a = ecx; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5B2512; continue; }
                pc = 0x5B24B0;
                continue;
            }
            0x5B24B0 => {
                esi = (self.m.r16(edx.wrapping_add(esi.wrapping_mul(4))) as u32);
                edx = esi;
                edx = edx.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = edx; fl_b = 0;
                ecx = self.m.r32(eax.wrapping_add(8));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                { let v = ((self.m.r16(eax.wrapping_add(0x16B8)) as u32) | (edx & 0xFFFF)) as u16; self.m.w16(eax.wrapping_add(0x16B8), v); }
                fl_a = (((self.m.r16(eax.wrapping_add(0x16B8)) as u32)) & 0xFFFF); fl_b = 0;
                edx = self.m.r32(eax.wrapping_add(0x14));
                eax = (self.m.r8(eax.wrapping_add(0x16B8)) as u32);
                self.m.w8(ecx.wrapping_add(edx.wrapping_mul(1)), ((eax & 0xFF)) as u8);
                eax = self.m.r32(esp.wrapping_add(0x10));
                let addo = ebx;
                { let v = (self.m.r32(eax.wrapping_add(0x14)).wrapping_add(ebx)); self.m.w32(eax.wrapping_add(0x14), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = addo;
                ecx = self.m.r32(eax.wrapping_add(0x14));
                edx = self.m.r32(eax.wrapping_add(8));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                eax = (self.m.r8(eax.wrapping_add(0x16B9)) as u32);
                self.m.w8(ecx.wrapping_add(edx.wrapping_mul(1)), ((eax & 0xFF)) as u8);
                eax = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(eax.wrapping_add(0x16BC));
                let addo = ebx;
                { let v = (self.m.r32(eax.wrapping_add(0x14)).wrapping_add(ebx)); self.m.w32(eax.wrapping_add(0x14), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = addo;
                ecx = (ecx & !0xFF) | ((0x10) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = (((edx & 0xFF)) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_sub((edx & 0xFF))) & 0xFF);
                esi = (esi & !0xFFFF) | ((((((esi & 0xFFFF)) & 0xFFFF) >> ((ecx & 0xFF) & 31))) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = edx.wrapping_add(edi.wrapping_mul(1)).wrapping_sub(0x10);
                self.m.w16(eax.wrapping_add(0x16B8), ((esi & 0xFFFF)) as u16);
                pc = 0x5B27AD;
                continue;
            }
            0x5B2512 => {
                edx = (edx & !0xFFFF) | (((self.m.r16(edx.wrapping_add(esi.wrapping_mul(4))) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF).wrapping_shl((ecx & 0xFF) & 31)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                { let v = ((self.m.r16(eax.wrapping_add(0x16B8)) as u32) | (edx & 0xFFFF)) as u16; self.m.w16(eax.wrapping_add(0x16B8), v); }
                fl_a = (((self.m.r16(eax.wrapping_add(0x16B8)) as u32)) & 0xFFFF); fl_b = 0;
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                pc = 0x5B27AD;
                continue;
            }
            0x5B2527 => {
                edx = (self.m.r8(esi.wrapping_add(0x645CF8)) as u32);
                ecx = self.m.r32(esp.wrapping_add(0x20));
                edi = (self.m.r16(ecx.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x406)) as u32);
                ecx = self.m.r32(eax.wrapping_add(0x16BC));
                ebx = 0x10;
                fl_a = ebx; fl_b = edi;
                ebx = ebx.wrapping_sub(edi);
                fl_a = ecx; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x10), (edi));
                edi = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(esp.wrapping_add(0x18), (edx));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5B25BE; continue; }
                pc = 0x5B2557;
                continue;
            }
            0x5B2557 => {
                edi = (self.m.r16(edi.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x404)) as u32);
                edx = edi;
                edx = edx.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = edx; fl_b = 0;
                ecx = self.m.r32(eax.wrapping_add(8));
                { let v = ((self.m.r16(eax.wrapping_add(0x16B8)) as u32) | (edx & 0xFFFF)) as u16; self.m.w16(eax.wrapping_add(0x16B8), v); }
                fl_a = (((self.m.r16(eax.wrapping_add(0x16B8)) as u32)) & 0xFFFF); fl_b = 0;
                ebx = (self.m.r8(eax.wrapping_add(0x16B8)) as u32);
                edx = self.m.r32(eax.wrapping_add(0x14));
                self.m.w8(ecx.wrapping_add(edx.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                let addo = 1;
                { let v = (self.m.r32(eax.wrapping_add(0x14)).wrapping_add(1)); self.m.w32(eax.wrapping_add(0x14), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = addo;
                ebx = (self.m.r8(eax.wrapping_add(0x16B9)) as u32);
                ecx = self.m.r32(eax.wrapping_add(0x14));
                edx = self.m.r32(eax.wrapping_add(8));
                self.m.w8(ecx.wrapping_add(edx.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                edx = self.m.r32(eax.wrapping_add(0x16BC));
                ecx = (ecx & !0xFF) | ((0x10) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = (((edx & 0xFF)) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_sub((edx & 0xFF))) & 0xFF);
                ebx = 1;
                let addo = ebx;
                { let v = (self.m.r32(eax.wrapping_add(0x14)).wrapping_add(ebx)); self.m.w32(eax.wrapping_add(0x14), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = addo;
                edi = (edi & !0xFFFF) | ((((((edi & 0xFFFF)) & 0xFFFF) >> ((ecx & 0xFF) & 31))) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edx = edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(0x10);
                self.m.w32(eax.wrapping_add(0x16BC), (edx));
                edx = self.m.r32(esp.wrapping_add(0x18));
                self.m.w16(eax.wrapping_add(0x16B8), ((edi & 0xFFFF)) as u16);
                pc = 0x5B25E1;
                continue;
            }
            0x5B25BE => {
                edi = (edi & !0xFFFF) | (((self.m.r16(edi.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x404)) as u32)) & 0xFFFF);
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF).wrapping_shl((ecx & 0xFF) & 31)) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ebx = 1;
                { let v = ((self.m.r16(eax.wrapping_add(0x16B8)) as u32) | (edi & 0xFFFF)) as u16; self.m.w16(eax.wrapping_add(0x16B8), v); }
                fl_a = (((self.m.r16(eax.wrapping_add(0x16B8)) as u32)) & 0xFFFF); fl_b = 0;
                edi = self.m.r32(esp.wrapping_add(0x10));
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x16BC), (ecx));
                pc = 0x5B25E1;
                continue;
            }
            0x5B25E1 => {
                edi = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x6454A0));
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x5B2666; continue; }
                pc = 0x5B25EC;
                continue;
            }
            0x5B25EC => {
                fl_a = esi; fl_b = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x645DF8));
                esi = esi.wrapping_sub(self.m.r32(edx.wrapping_mul(4).wrapping_add(0x645DF8)));
                ecx = self.m.r32(eax.wrapping_add(0x16BC));
                edx = 0x10;
                fl_a = edx; fl_b = edi;
                edx = edx.wrapping_sub(edi);
                fl_a = ecx; fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5B2655; continue; }
                pc = 0x5B2604;
                continue;
            }
            0x5B2604 => {
                edx = esi;
                edx = edx.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = edx; fl_b = 0;
                ecx = self.m.r32(eax.wrapping_add(8));
                { let v = ((self.m.r16(eax.wrapping_add(0x16B8)) as u32) | (edx & 0xFFFF)) as u16; self.m.w16(eax.wrapping_add(0x16B8), v); }
                fl_a = (((self.m.r16(eax.wrapping_add(0x16B8)) as u32)) & 0xFFFF); fl_b = 0;
                ebx = (self.m.r8(eax.wrapping_add(0x16B8)) as u32);
                edx = self.m.r32(eax.wrapping_add(0x14));
                self.m.w8(ecx.wrapping_add(edx.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                let addo = 1;
                { let v = (self.m.r32(eax.wrapping_add(0x14)).wrapping_add(1)); self.m.w32(eax.wrapping_add(0x14), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = addo;
                ebx = (self.m.r8(eax.wrapping_add(0x16B9)) as u32);
                ecx = self.m.r32(eax.wrapping_add(0x14));
                edx = self.m.r32(eax.wrapping_add(8));
                self.m.w8(ecx.wrapping_add(edx.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                edx = self.m.r32(eax.wrapping_add(0x16BC));
                ecx = (ecx & !0xFF) | ((0x10) & 0xFF);
                ebx = 1;
                let addo = ebx;
                { let v = (self.m.r32(eax.wrapping_add(0x14)).wrapping_add(ebx)); self.m.w32(eax.wrapping_add(0x14), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = addo;
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = (((edx & 0xFF)) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_sub((edx & 0xFF))) & 0xFF);
                esi = (esi & !0xFFFF) | ((((((esi & 0xFFFF)) & 0xFFFF) >> ((ecx & 0xFF) & 31))) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = edx.wrapping_add(edi.wrapping_mul(1)).wrapping_sub(0x10);
                self.m.w16(eax.wrapping_add(0x16B8), ((esi & 0xFFFF)) as u16);
                pc = 0x5B2660;
                continue;
            }
            0x5B2655 => {
                esi = esi.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = esi; fl_b = 0;
                { let v = ((self.m.r16(eax.wrapping_add(0x16B8)) as u32) | (esi & 0xFFFF)) as u16; self.m.w16(eax.wrapping_add(0x16B8), v); }
                fl_a = (((self.m.r16(eax.wrapping_add(0x16B8)) as u32)) & 0xFFFF); fl_b = 0;
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                pc = 0x5B2660;
                continue;
            }
            0x5B2660 => {
                self.m.w32(eax.wrapping_add(0x16BC), (ecx));
                pc = 0x5B2666;
                continue;
            }
            0x5B2666 => {
                fl_a = ebp; fl_b = ebx;
                ebp = ebp.wrapping_sub(ebx);
                fl_a = ebp; fl_b = 0x100;
                if fl_a >= fl_b { pc = 0x5B2679; continue; }
                pc = 0x5B2670;
                continue;
            }
            0x5B2670 => {
                edi = (self.m.r8(ebp.wrapping_add(0x645AF8)) as u32);
                pc = 0x5B2685;
                continue;
            }
            0x5B2679 => {
                edx = ebp;
                fl_c = (edx >> (7 - 1)) & 1;
                edx = (edx >> (7 & 31));
                fl_a = edx; fl_b = 0;
                edi = (self.m.r8(edx.wrapping_add(0x645BF8)) as u32);
                pc = 0x5B2685;
                continue;
            }
            0x5B2685 => {
                ecx = self.m.r32(esp.wrapping_add(0x24));
                edx = (self.m.r16(ecx.wrapping_add(edi.wrapping_mul(4)).wrapping_add(2)) as u32);
                ecx = self.m.r32(eax.wrapping_add(0x16BC));
                esi = 0x10;
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                fl_a = ecx; fl_b = esi;
                self.m.w32(esp.wrapping_add(0x18), (edx));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5B2706; continue; }
                pc = 0x5B26A3;
                continue;
            }
            0x5B26A3 => {
                edx = self.m.r32(esp.wrapping_add(0x24));
                esi = (self.m.r16(edx.wrapping_add(edi.wrapping_mul(4))) as u32);
                edx = esi;
                edx = edx.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = edx; fl_b = 0;
                ecx = self.m.r32(eax.wrapping_add(8));
                { let v = ((self.m.r16(eax.wrapping_add(0x16B8)) as u32) | (edx & 0xFFFF)) as u16; self.m.w16(eax.wrapping_add(0x16B8), v); }
                fl_a = (((self.m.r16(eax.wrapping_add(0x16B8)) as u32)) & 0xFFFF); fl_b = 0;
                ebx = (self.m.r8(eax.wrapping_add(0x16B8)) as u32);
                edx = self.m.r32(eax.wrapping_add(0x14));
                self.m.w8(ecx.wrapping_add(edx.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                let addo = 1;
                { let v = (self.m.r32(eax.wrapping_add(0x14)).wrapping_add(1)); self.m.w32(eax.wrapping_add(0x14), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = addo;
                ebx = (self.m.r8(eax.wrapping_add(0x16B9)) as u32);
                ecx = self.m.r32(eax.wrapping_add(0x14));
                edx = self.m.r32(eax.wrapping_add(8));
                self.m.w8(ecx.wrapping_add(edx.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                edx = self.m.r32(eax.wrapping_add(0x16BC));
                ecx = (ecx & !0xFF) | ((0x10) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = (((edx & 0xFF)) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_sub((edx & 0xFF))) & 0xFF);
                ebx = 1;
                let addo = ebx;
                { let v = (self.m.r32(eax.wrapping_add(0x14)).wrapping_add(ebx)); self.m.w32(eax.wrapping_add(0x14), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = addo;
                esi = (esi & !0xFFFF) | ((((((esi & 0xFFFF)) & 0xFFFF) >> ((ecx & 0xFF) & 31))) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = self.m.r32(esp.wrapping_add(0x18));
                edx = edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(0x10);
                self.m.w32(eax.wrapping_add(0x16BC), (edx));
                self.m.w16(eax.wrapping_add(0x16B8), ((esi & 0xFFFF)) as u16);
                pc = 0x5B2720;
                continue;
            }
            0x5B2706 => {
                esi = self.m.r32(esp.wrapping_add(0x24));
                esi = (esi & !0xFFFF) | (((self.m.r16(esi.wrapping_add(edi.wrapping_mul(4))) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF).wrapping_shl((ecx & 0xFF) & 31)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                { let v = ((self.m.r16(eax.wrapping_add(0x16B8)) as u32) | (esi & 0xFFFF)) as u16; self.m.w16(eax.wrapping_add(0x16B8), v); }
                fl_a = (((self.m.r16(eax.wrapping_add(0x16B8)) as u32)) & 0xFFFF); fl_b = 0;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x16BC), (ecx));
                pc = 0x5B2720;
                continue;
            }
            0x5B2720 => {
                esi = self.m.r32(edi.wrapping_mul(4).wrapping_add(0x645528));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5B27B3; continue; }
                pc = 0x5B272F;
                continue;
            }
            0x5B272F => {
                ecx = self.m.r32(eax.wrapping_add(0x16BC));
                fl_a = ebp; fl_b = self.m.r32(edi.wrapping_mul(4).wrapping_add(0x645E80));
                ebp = ebp.wrapping_sub(self.m.r32(edi.wrapping_mul(4).wrapping_add(0x645E80)));
                edx = 0x10;
                fl_a = edx; fl_b = esi;
                edx = edx.wrapping_sub(esi);
                fl_a = ecx; fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5B27A2; continue; }
                pc = 0x5B2747;
                continue;
            }
            0x5B2747 => {
                edx = ebp;
                edx = edx.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = edx; fl_b = 0;
                ecx = self.m.r32(eax.wrapping_add(8));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                { let v = ((self.m.r16(eax.wrapping_add(0x16B8)) as u32) | (edx & 0xFFFF)) as u16; self.m.w16(eax.wrapping_add(0x16B8), v); }
                fl_a = (((self.m.r16(eax.wrapping_add(0x16B8)) as u32)) & 0xFFFF); fl_b = 0;
                edx = self.m.r32(eax.wrapping_add(0x14));
                eax = (self.m.r8(eax.wrapping_add(0x16B8)) as u32);
                self.m.w8(ecx.wrapping_add(edx.wrapping_mul(1)), ((eax & 0xFF)) as u8);
                eax = self.m.r32(esp.wrapping_add(0x18));
                let addo = ebx;
                { let v = (self.m.r32(eax.wrapping_add(0x14)).wrapping_add(ebx)); self.m.w32(eax.wrapping_add(0x14), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = addo;
                ecx = self.m.r32(eax.wrapping_add(0x14));
                edx = self.m.r32(eax.wrapping_add(8));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                eax = (self.m.r8(eax.wrapping_add(0x16B9)) as u32);
                self.m.w8(ecx.wrapping_add(edx.wrapping_mul(1)), ((eax & 0xFF)) as u8);
                eax = self.m.r32(esp.wrapping_add(0x18));
                edx = self.m.r32(eax.wrapping_add(0x16BC));
                let addo = ebx;
                { let v = (self.m.r32(eax.wrapping_add(0x14)).wrapping_add(ebx)); self.m.w32(eax.wrapping_add(0x14), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = addo;
                ecx = (ecx & !0xFF) | ((0x10) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = (((edx & 0xFF)) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_sub((edx & 0xFF))) & 0xFF);
                ebp = (ebp & !0xFFFF) | ((((((ebp & 0xFFFF)) & 0xFFFF) >> ((ecx & 0xFF) & 31))) & 0xFFFF);
                fl_a = (((ebp & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = edx.wrapping_add(esi.wrapping_mul(1)).wrapping_sub(0x10);
                self.m.w16(eax.wrapping_add(0x16B8), ((ebp & 0xFFFF)) as u16);
                pc = 0x5B27AD;
                continue;
            }
            0x5B27A2 => {
                ebp = ebp.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = ebp; fl_b = 0;
                { let v = ((self.m.r16(eax.wrapping_add(0x16B8)) as u32) | (ebp & 0xFFFF)) as u16; self.m.w16(eax.wrapping_add(0x16B8), v); }
                fl_a = (((self.m.r16(eax.wrapping_add(0x16B8)) as u32)) & 0xFFFF); fl_b = 0;
                let addo = esi;
                ecx = ecx.wrapping_add(esi);
                fl_a = ecx; fl_b = addo;
                pc = 0x5B27AD;
                continue;
            }
            0x5B27AD => {
                self.m.w32(eax.wrapping_add(0x16BC), (ecx));
                pc = 0x5B27B3;
                continue;
            }
            0x5B27B3 => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                fl_a = edx; fl_b = self.m.r32(eax.wrapping_add(0x16A0));
                if fl_a < fl_b { pc = 0x5B2470; continue; }
                pc = 0x5B27C3;
                continue;
            }
            0x5B27C3 => {
                edx = self.m.r32(esp.wrapping_add(0x20));
                edi = (self.m.r16(edx.wrapping_add(0x402)) as u32);
                ecx = self.m.r32(eax.wrapping_add(0x16BC));
                esi = 0x10;
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                fl_a = ecx; fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5B2845; continue; }
                pc = 0x5B27DF;
                continue;
            }
            0x5B27DF => {
                esi = (self.m.r16(edx.wrapping_add(0x400)) as u32);
                edx = esi;
                edx = edx.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = edx; fl_b = 0;
                ecx = self.m.r32(eax.wrapping_add(8));
                self.m.w32(esp.wrapping_add(0x20), (eax));
                { let v = ((self.m.r16(eax.wrapping_add(0x16B8)) as u32) | (edx & 0xFFFF)) as u16; self.m.w16(eax.wrapping_add(0x16B8), v); }
                fl_a = (((self.m.r16(eax.wrapping_add(0x16B8)) as u32)) & 0xFFFF); fl_b = 0;
                edx = self.m.r32(eax.wrapping_add(0x14));
                eax = (eax & !0xFF) | (((self.m.r8(eax.wrapping_add(0x16B8)) as u32)) & 0xFF);
                self.m.w8(ecx.wrapping_add(edx.wrapping_mul(1)), ((eax & 0xFF)) as u8);
                eax = self.m.r32(esp.wrapping_add(0x20));
                let addo = ebx;
                { let v = (self.m.r32(eax.wrapping_add(0x14)).wrapping_add(ebx)); self.m.w32(eax.wrapping_add(0x14), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = addo;
                ebp = self.m.r32(eax.wrapping_add(0x14));
                ecx = self.m.r32(eax.wrapping_add(8));
                edx = (edx & !0xFF) | (((self.m.r8(eax.wrapping_add(0x16B9)) as u32)) & 0xFF);
                self.m.w8(ecx.wrapping_add(ebp.wrapping_mul(1)), ((edx & 0xFF)) as u8);
                edx = self.m.r32(eax.wrapping_add(0x16BC));
                let addo = ebx;
                { let v = (self.m.r32(eax.wrapping_add(0x14)).wrapping_add(ebx)); self.m.w32(eax.wrapping_add(0x14), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = addo;
                ecx = (ecx & !0xFF) | ((0x10) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = (((edx & 0xFF)) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_sub((edx & 0xFF))) & 0xFF);
                esi = (esi & !0xFFFF) | ((((((esi & 0xFFFF)) & 0xFFFF) >> ((ecx & 0xFF) & 31))) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = edx.wrapping_add(edi.wrapping_mul(1)).wrapping_sub(0x10);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax.wrapping_add(0x16BC), (ecx));
                self.m.w16(eax.wrapping_add(0x16B8), ((esi & 0xFFFF)) as u16);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5B2845 => {
                edx = (edx & !0xFFFF) | (((self.m.r16(edx.wrapping_add(0x400)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF).wrapping_shl((ecx & 0xFF) & 31)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                { let v = ((self.m.r16(eax.wrapping_add(0x16B8)) as u32) | (edx & 0xFFFF)) as u16; self.m.w16(eax.wrapping_add(0x16B8), v); }
                fl_a = (((self.m.r16(eax.wrapping_add(0x16B8)) as u32)) & 0xFFFF); fl_b = 0;
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax.wrapping_add(0x16BC), (ecx));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5b2870 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5b2870(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5B2870, 0);
        let mut pc = 0x5B2870u32;
        loop {
            match pc {
            0x5B2870 => {
                edx = 0xF3FFC07F;
                eax = 0;
                fl_a = 0; fl_b = 0;
                ecx = esi.wrapping_add(0x94);
                pc = 0x5B2880;
                continue;
            }
            0x5B2880 => {
                fl_a = (((edx & 0xFF) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5B288B; continue; }
                pc = 0x5B2885;
                continue;
            }
            0x5B2885 => {
                fl_a = (((self.m.r16(ecx) as u32)) & 0xFFFF); fl_b = ((0) & 0xFFFF);
                if fl_a != fl_b { pc = 0x5B28D4; continue; }
                pc = 0x5B288B;
                continue;
            }
            0x5B288B => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                fl_c = (edx >> (1 - 1)) & 1;
                edx = (edx >> (1 & 31));
                fl_a = edx; fl_b = 0;
                fl_a = eax; fl_b = 0x1F;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5B2880; continue; }
                pc = 0x5B2898;
                continue;
            }
            0x5B2898 => {
                fl_a = (((self.m.r16(esi.wrapping_add(0xB8)) as u32)) & 0xFFFF); fl_b = ((0) & 0xFFFF);
                if fl_a != fl_b { pc = 0x5B28D7; continue; }
                pc = 0x5B28A2;
                continue;
            }
            0x5B28A2 => {
                fl_a = (((self.m.r16(esi.wrapping_add(0xBC)) as u32)) & 0xFFFF); fl_b = ((0) & 0xFFFF);
                if fl_a != fl_b { pc = 0x5B28D7; continue; }
                pc = 0x5B28AC;
                continue;
            }
            0x5B28AC => {
                fl_a = (((self.m.r16(esi.wrapping_add(0xC8)) as u32)) & 0xFFFF); fl_b = ((0) & 0xFFFF);
                if fl_a != fl_b { pc = 0x5B28D7; continue; }
                pc = 0x5B28B6;
                continue;
            }
            0x5B28B6 => {
                eax = 0x20;
                ecx = esi.wrapping_add(0x114);
                pc = 0x5B28C1;
                continue;
            }
            0x5B28C1 => {
                fl_a = (((self.m.r16(ecx) as u32)) & 0xFFFF); fl_b = ((0) & 0xFFFF);
                if fl_a != fl_b { pc = 0x5B28D7; continue; }
                pc = 0x5B28C7;
                continue;
            }
            0x5B28C7 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = 0x100;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5B28C1; continue; }
                pc = 0x5B28D4;
                continue;
            }
            0x5B28D4 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5B28D7 => {
                eax = 1;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5b28e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5b28e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5B28E0, 0);
        let mut pc = 0x5B28E0u32;
        loop {
            match pc {
            0x5B28E0 => {
                ecx = self.m.r32(eax.wrapping_add(0x16BC));
                fl_a = ecx; fl_b = 0x10;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x5B2925; continue; }
                pc = 0x5B28EC;
                continue;
            }
            0x5B28EC => {
                ebx = (self.m.r8(eax.wrapping_add(0x16B8)) as u32);
                edx = self.m.r32(eax.wrapping_add(0x14));
                ecx = self.m.r32(eax.wrapping_add(8));
                self.m.w8(ecx.wrapping_add(edx.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                let addo = 1;
                { let v = (self.m.r32(eax.wrapping_add(0x14)).wrapping_add(1)); self.m.w32(eax.wrapping_add(0x14), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = addo;
                ebx = (self.m.r8(eax.wrapping_add(0x16B9)) as u32);
                ecx = self.m.r32(eax.wrapping_add(0x14));
                edx = self.m.r32(eax.wrapping_add(8));
                self.m.w8(ecx.wrapping_add(edx.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                let addo = 1;
                { let v = (self.m.r32(eax.wrapping_add(0x14)).wrapping_add(1)); self.m.w32(eax.wrapping_add(0x14), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = addo;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax.wrapping_add(0x16BC), (ecx));
                self.m.w16(eax.wrapping_add(0x16B8), ((ecx & 0xFFFF)) as u16);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5B2925 => {
                fl_a = ecx; fl_b = 8;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5B2953; continue; }
                pc = 0x5B292A;
                continue;
            }
            0x5B292A => {
                ecx = self.m.r32(eax.wrapping_add(8));
                edx = self.m.r32(eax.wrapping_add(0x14));
                ebx = (ebx & !0xFF) | (((self.m.r8(eax.wrapping_add(0x16B8)) as u32)) & 0xFF);
                self.m.w8(ecx.wrapping_add(edx.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                ecx = (ecx & !0xFFFF) | (((self.m.r8(eax.wrapping_add(0x16B9)) as u32)) & 0xFFFF);
                let addo = 1;
                { let v = (self.m.r32(eax.wrapping_add(0x14)).wrapping_add(1)); self.m.w32(eax.wrapping_add(0x14), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = addo;
                let addo = 0xFFFFFFF8;
                { let v = (self.m.r32(eax.wrapping_add(0x16BC)).wrapping_add(0xFFFFFFF8)); self.m.w32(eax.wrapping_add(0x16BC), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x16BC)); fl_b = addo;
                self.m.w16(eax.wrapping_add(0x16B8), ((ecx & 0xFFFF)) as u16);
                pc = 0x5B2953;
                continue;
            }
            0x5B2953 => {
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

    /// WA 0x5b2960 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5b2960(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5B2960, 0);
        let mut pc = 0x5B2960u32;
        loop {
            match pc {
            0x5B2960 => {
                edx = self.m.r32(eax.wrapping_add(0x16BC));
                fl_a = edx; fl_b = 8;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5B29AA; continue; }
                pc = 0x5B296D;
                continue;
            }
            0x5B296D => {
                ebx = (self.m.r8(eax.wrapping_add(0x16B8)) as u32);
                edx = self.m.r32(eax.wrapping_add(0x14));
                ecx = self.m.r32(eax.wrapping_add(8));
                self.m.w8(ecx.wrapping_add(edx.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                ebx = (self.m.r8(eax.wrapping_add(0x16B9)) as u32);
                edx = self.m.r32(eax.wrapping_add(8));
                esi = 1;
                let addo = esi;
                { let v = (self.m.r32(eax.wrapping_add(0x14)).wrapping_add(esi)); self.m.w32(eax.wrapping_add(0x14), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = addo;
                ecx = self.m.r32(eax.wrapping_add(0x14));
                self.m.w8(ecx.wrapping_add(edx.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                let addo = esi;
                { let v = (self.m.r32(eax.wrapping_add(0x14)).wrapping_add(esi)); self.m.w32(eax.wrapping_add(0x14), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = addo;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w16(eax.wrapping_add(0x16B8), ((ecx & 0xFFFF)) as u16);
                self.m.w32(eax.wrapping_add(0x16BC), (ecx));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5B29AA => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx; fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5B29C3; continue; }
                pc = 0x5B29B0;
                continue;
            }
            0x5B29B0 => {
                esi = self.m.r32(eax.wrapping_add(0x14));
                edx = self.m.r32(eax.wrapping_add(8));
                ebx = (ebx & !0xFF) | (((self.m.r8(eax.wrapping_add(0x16B8)) as u32)) & 0xFF);
                self.m.w8(edx.wrapping_add(esi.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                let addo = 1;
                { let v = (self.m.r32(eax.wrapping_add(0x14)).wrapping_add(1)); self.m.w32(eax.wrapping_add(0x14), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = addo;
                pc = 0x5B29C3;
                continue;
            }
            0x5B29C3 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w16(eax.wrapping_add(0x16B8), ((ecx & 0xFFFF)) as u16);
                self.m.w32(eax.wrapping_add(0x16BC), (ecx));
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

    /// WA 0x5b29e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5b29e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5B29E0, 0);
        let mut pc = 0x5B29E0u32;
        loop {
            match pc {
            0x5B29E0 => {
                { let t = esp; for v in [eax, ecx, edx, ebx, t, ebp, esi, edi] { esp = esp.wrapping_sub(4); self.m.w32(esp, v); } }
                edi = self.m.r32(esp.wrapping_add(0x24));
                esi = self.m.r32(esp.wrapping_add(0x28));
                edx = self.m.r32(esp.wrapping_add(0x2C));
                eax = 0;
                fl_a = 0; fl_b = 0;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5B29F1;
                continue;
            }
            0x5B29F1 => {
                eax = (eax & !0xFF) | (((self.m.r8(esi) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if (fl_a as u8 as i8) < 0 { pc = 0x5B2A00; continue; }
                pc = 0x5B29F7;
                continue;
            }
            0x5B29F7 => {
                ebx = (ebx & !0xFF) | (((self.m.r8(eax.wrapping_add(edx.wrapping_mul(1))) as u32)) & 0xFF);
                self.m.w8(edi, ((ebx & 0xFF)) as u8);
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = 0;
                pc = 0x5B29F1;
                continue;
            }
            0x5B2A00 => {
                ecx = (ecx & !0xFF00) | ((((eax & 0xFF)) & 0xFF) << 8);
                ecx = (ecx & !0xFF) | (((self.m.r8(esi.wrapping_add(1)) as u32)) & 0xFF);
                ecx = ecx & 0x7FF;
                fl_a = ecx; fl_b = 0;
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                fl_c = (eax >> (3 - 1)) & 1;
                eax = (eax >> (3 & 31));
                fl_a = eax; fl_b = 0;
                eax = eax & 0xF;
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5B2A30; continue; }
                pc = 0x5B2A15;
                continue;
            }
            0x5B2A15 => {
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                ebx = (ebx & !0xFF) | (((self.m.r8(ecx.wrapping_add(edi.wrapping_mul(1))) as u32)) & 0xFF);
                self.m.w8(edi, ((ebx & 0xFF)) as u8);
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = 0;
                ebx = (ebx & !0xFF) | (((self.m.r8(ecx.wrapping_add(edi.wrapping_mul(1))) as u32)) & 0xFF);
                self.m.w8(edi, ((ebx & 0xFF)) as u8);
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = 0;
                pc = 0x5B2A22;
                continue;
            }
            0x5B2A22 => {
                ebx = (ebx & !0xFF) | (((self.m.r8(ecx.wrapping_add(edi.wrapping_mul(1))) as u32)) & 0xFF);
                self.m.w8(edi, ((ebx & 0xFF)) as u8);
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = 0;
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5B2A22; continue; }
                pc = 0x5B2A2B;
                continue;
            }
            0x5B2A2B => {
                let addo = 2;
                esi = esi.wrapping_add(2);
                fl_a = esi; fl_b = addo;
                pc = 0x5B29F1;
                continue;
            }
            0x5B2A30 => {
                if ecx == 0 { pc = 0x5B2A46; continue; }
                pc = 0x5B2A32;
                continue;
            }
            0x5B2A32 => {
                eax = (eax & !0xFF) | (((self.m.r8(esi.wrapping_add(2)) as u32)) & 0xFF);
                let addo = 0x12;
                eax = eax.wrapping_add(0x12);
                fl_a = eax; fl_b = addo;
                pc = 0x5B2A38;
                continue;
            }
            0x5B2A38 => {
                ebx = (ebx & !0xFF) | (((self.m.r8(ecx.wrapping_add(edi.wrapping_mul(1))) as u32)) & 0xFF);
                self.m.w8(edi, ((ebx & 0xFF)) as u8);
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = 0;
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5B2A38; continue; }
                pc = 0x5B2A41;
                continue;
            }
            0x5B2A41 => {
                let addo = 3;
                esi = esi.wrapping_add(3);
                fl_a = esi; fl_b = addo;
                pc = 0x5B29F1;
                continue;
            }
            0x5B2A46 => {
                for k in 0..8 { let v = self.m.r32(esp); esp = esp.wrapping_add(4); match k { 0 => edi = v, 1 => esi = v, 2 => ebp = v, 4 => ebx = v, 5 => edx = v, 6 => ecx = v, 7 => eax = v, _ => {} } }
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5b2a4a (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5b2a4a(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5B2A4A, 0);
        let mut pc = 0x5B2A4Au32;
        loop {
            match pc {
            0x5B2A4A => {
                { let t = esp; for v in [eax, ecx, edx, ebx, t, ebp, esi, edi] { esp = esp.wrapping_sub(4); self.m.w32(esp, v); } }
                edi = self.m.r32(esp.wrapping_add(0x24));
                eax = self.m.r32(esp.wrapping_add(0x28));
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                while ecx != 0 { self.m.w32(edi, eax); edi = edi.wrapping_add(4); ecx -= 1; }
                for k in 0..8 { let v = self.m.r32(esp); esp = esp.wrapping_add(4); match k { 0 => edi = v, 1 => esi = v, 2 => ebp = v, 4 => ebx = v, 5 => edx = v, 6 => ecx = v, 7 => eax = v, _ => {} } }
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5b2a5e (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5b2a5e(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5B2A5E, 0);
        let mut pc = 0x5B2A5Eu32;
        loop {
            match pc {
            0x5B2A5E => {
                { let t = esp; for v in [eax, ecx, edx, ebx, t, ebp, esi, edi] { esp = esp.wrapping_sub(4); self.m.w32(esp, v); } }
                edi = self.m.r32(esp.wrapping_add(0x24));
                esi = self.m.r32(esp.wrapping_add(0x28));
                edx = self.m.r32(esp.wrapping_add(0x30));
                pc = 0x5B2A6B;
                continue;
            }
            0x5B2A6B => {
                eax = self.m.r32(esi);
                ebx = self.m.r32(esi.wrapping_add(4));
                self.m.w32(edi, (eax));
                self.m.w32(edi.wrapping_add(4), (ebx));
                self.m.w32(edi.wrapping_add(8), (eax));
                self.m.w32(edi.wrapping_add(0xC), (ebx));
                self.m.w32(edi.wrapping_add(0x10), (eax));
                self.m.w32(edi.wrapping_add(0x14), (ebx));
                self.m.w32(edi.wrapping_add(0x18), (eax));
                self.m.w32(edi.wrapping_add(0x1C), (ebx));
                self.m.w32(edi.wrapping_add(0x20), (eax));
                self.m.w32(edi.wrapping_add(0x24), (ebx));
                self.m.w32(edi.wrapping_add(0x28), (eax));
                self.m.w32(edi.wrapping_add(0x2C), (ebx));
                self.m.w32(edi.wrapping_add(0x30), (eax));
                self.m.w32(edi.wrapping_add(0x34), (ebx));
                self.m.w32(edi.wrapping_add(0x38), (eax));
                self.m.w32(edi.wrapping_add(0x3C), (ebx));
                let addo = 8;
                esi = esi.wrapping_add(8);
                fl_a = esi; fl_b = addo;
                let addo = self.m.r32(esp.wrapping_add(0x2C));
                edi = edi.wrapping_add(self.m.r32(esp.wrapping_add(0x2C)));
                fl_a = edi; fl_b = addo;
                edx = edx.wrapping_sub(1);
                fl_a = edx; fl_b = 0;
                if fl_a != 0 { pc = 0x5B2A6B; continue; }
                pc = 0x5B2AA9;
                continue;
            }
            0x5B2AA9 => {
                for k in 0..8 { let v = self.m.r32(esp); esp = esp.wrapping_add(4); match k { 0 => edi = v, 1 => esi = v, 2 => ebp = v, 4 => ebx = v, 5 => edx = v, 6 => ecx = v, 7 => eax = v, _ => {} } }
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5b2aad (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5b2aad(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5B2AAD, 0);
        let mut pc = 0x5B2AADu32;
        loop {
            match pc {
            0x5B2AAD => {
                { let t = esp; for v in [eax, ecx, edx, ebx, t, ebp, esi, edi] { esp = esp.wrapping_sub(4); self.m.w32(esp, v); } }
                eax = self.m.r32(esp.wrapping_add(0x24));
                edx = self.m.r32(esp.wrapping_add(0x28));
                ebx = self.m.r32(esp.wrapping_add(0x2C));
                ecx = self.m.r32(esp.wrapping_add(0x30));
                edi = eax;
                esi = edx;
                ebp = ebx;
                fl_c = (ebp >> (16 - 1)) & 1;
                ebp = (ebp >> (0x10 & 31));
                fl_a = ebp; fl_b = 0;
                let addo = ebp;
                esi = esi.wrapping_add(ebp);
                fl_a = esi; fl_b = addo;
                ebp = ebx;
                fl_c = ((ebp as u64) >> (32 - 16)) as u32 & 1;
                ebp = ebp.wrapping_shl(0x10 & 31);
                fl_a = ebp; fl_b = 0;
                ebx = ecx;
                fl_c = ((ebx as u64) >> (32 - 16)) as u32 & 1;
                ebx = ebx.wrapping_shl(0x10 & 31);
                fl_a = ebx; fl_b = 0;
                edx = ecx;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ecx = self.m.r32(esp.wrapping_add(0x34));
                pc = 0x5B2ADC;
                continue;
            }
            0x5B2ADC => {
                eax = (eax & !0xFF) | (((self.m.r8(esi) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5B2AF9; continue; }
                pc = 0x5B2AE2;
                continue;
            }
            0x5B2AE2 => {
                fl_a = (((self.m.r8(edi) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x5B2AF9; continue; }
                pc = 0x5B2AE7;
                continue;
            }
            0x5B2AE7 => {
                self.m.w8(edi, ((eax & 0xFF)) as u8);
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = 0;
                let addo = ebx;
                ebp = ebp.wrapping_add(ebx);
                fl_a = ebp; fl_b = addo;
                esi = esi.wrapping_add(edx).wrapping_add((fl_a < fl_b) as u32);
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5B2ADC; continue; }
                pc = 0x5B2AF1;
                continue;
            }
            0x5B2AF1 => {
                pc = 0x5B2B01;
                continue;
            }
            0x5B2AF3 => {
                eax = (eax & !0xFF) | (((self.m.r8(esi) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5B2AE2; continue; }
                pc = 0x5B2AF9;
                continue;
            }
            0x5B2AF9 => {
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = 0;
                let addo = ebx;
                ebp = ebp.wrapping_add(ebx);
                fl_a = ebp; fl_b = addo;
                esi = esi.wrapping_add(edx).wrapping_add((fl_a < fl_b) as u32);
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5B2AF3; continue; }
                pc = 0x5B2B01;
                continue;
            }
            0x5B2B01 => {
                for k in 0..8 { let v = self.m.r32(esp); esp = esp.wrapping_add(4); match k { 0 => edi = v, 1 => esi = v, 2 => ebp = v, 4 => ebx = v, 5 => edx = v, 6 => ecx = v, 7 => eax = v, _ => {} } }
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5b2b05 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5b2b05(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5B2B05, 0);
        let mut pc = 0x5B2B05u32;
        loop {
            match pc {
            0x5B2B05 => {
                { let t = esp; for v in [eax, ecx, edx, ebx, t, ebp, esi, edi] { esp = esp.wrapping_sub(4); self.m.w32(esp, v); } }
                eax = self.m.r32(esp.wrapping_add(0x24));
                edx = self.m.r32(esp.wrapping_add(0x28));
                ebx = self.m.r32(esp.wrapping_add(0x2C));
                ecx = self.m.r32(esp.wrapping_add(0x30));
                edi = eax;
                esi = edx;
                ebp = ebx;
                fl_c = (ebp >> (16 - 1)) & 1;
                ebp = (ebp >> (0x10 & 31));
                fl_a = ebp; fl_b = 0;
                let addo = ebp;
                esi = esi.wrapping_add(ebp);
                fl_a = esi; fl_b = addo;
                ebp = ebx;
                fl_c = ((ebp as u64) >> (32 - 16)) as u32 & 1;
                ebp = ebp.wrapping_shl(0x10 & 31);
                fl_a = ebp; fl_b = 0;
                ebx = ecx;
                fl_c = ((ebx as u64) >> (32 - 16)) as u32 & 1;
                ebx = ebx.wrapping_shl(0x10 & 31);
                fl_a = ebx; fl_b = 0;
                edx = ecx;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ecx = self.m.r32(esp.wrapping_add(0x34));
                pc = 0x5B2B34;
                continue;
            }
            0x5B2B34 => {
                eax = (eax & !0xFF) | (((self.m.r8(esi) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5B2B51; continue; }
                pc = 0x5B2B3A;
                continue;
            }
            0x5B2B3A => {
                fl_a = (((self.m.r8(edi) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5B2B51; continue; }
                pc = 0x5B2B3F;
                continue;
            }
            0x5B2B3F => {
                self.m.w8(edi, ((eax & 0xFF)) as u8);
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = 0;
                let addo = ebx;
                ebp = ebp.wrapping_add(ebx);
                fl_a = ebp; fl_b = addo;
                esi = esi.wrapping_add(edx).wrapping_add((fl_a < fl_b) as u32);
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5B2B34; continue; }
                pc = 0x5B2B49;
                continue;
            }
            0x5B2B49 => {
                pc = 0x5B2B59;
                continue;
            }
            0x5B2B4B => {
                eax = (eax & !0xFF) | (((self.m.r8(esi) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5B2B3A; continue; }
                pc = 0x5B2B51;
                continue;
            }
            0x5B2B51 => {
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = 0;
                let addo = ebx;
                ebp = ebp.wrapping_add(ebx);
                fl_a = ebp; fl_b = addo;
                esi = esi.wrapping_add(edx).wrapping_add((fl_a < fl_b) as u32);
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5B2B4B; continue; }
                pc = 0x5B2B59;
                continue;
            }
            0x5B2B59 => {
                for k in 0..8 { let v = self.m.r32(esp); esp = esp.wrapping_add(4); match k { 0 => edi = v, 1 => esi = v, 2 => ebp = v, 4 => ebx = v, 5 => edx = v, 6 => ecx = v, 7 => eax = v, _ => {} } }
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5b2b5d (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5b2b5d(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5B2B5D, 0);
        let mut pc = 0x5B2B5Du32;
        loop {
            match pc {
            0x5B2B5D => {
                { let t = esp; for v in [eax, ecx, edx, ebx, t, ebp, esi, edi] { esp = esp.wrapping_sub(4); self.m.w32(esp, v); } }
                edi = self.m.r32(esp.wrapping_add(0x24));
                esi = self.m.r32(esp.wrapping_add(0x2C));
                ecx = self.m.r32(esp.wrapping_add(0x38));
                pc = 0x5B2B6A;
                continue;
            }
            0x5B2B6A => {
                edx = self.m.r32(esp.wrapping_add(0x34));
                pc = 0x5B2B6E;
                continue;
            }
            0x5B2B6E => {
                eax = (eax & !0xFF) | (((self.m.r8(esi) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5B2B76; continue; }
                pc = 0x5B2B74;
                continue;
            }
            0x5B2B74 => {
                self.m.w8(edi, ((eax & 0xFF)) as u8);
                pc = 0x5B2B76;
                continue;
            }
            0x5B2B76 => {
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = 0;
                edx = edx.wrapping_sub(1);
                fl_a = edx; fl_b = 0;
                if fl_a != 0 { pc = 0x5B2B6E; continue; }
                pc = 0x5B2B7B;
                continue;
            }
            0x5B2B7B => {
                let addo = self.m.r32(esp.wrapping_add(0x28));
                edi = edi.wrapping_add(self.m.r32(esp.wrapping_add(0x28)));
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x34));
                edi = edi.wrapping_sub(self.m.r32(esp.wrapping_add(0x34)));
                let addo = self.m.r32(esp.wrapping_add(0x30));
                esi = esi.wrapping_add(self.m.r32(esp.wrapping_add(0x30)));
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = self.m.r32(esp.wrapping_add(0x34));
                esi = esi.wrapping_sub(self.m.r32(esp.wrapping_add(0x34)));
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5B2B6A; continue; }
                pc = 0x5B2B8E;
                continue;
            }
            0x5B2B8E => {
                for k in 0..8 { let v = self.m.r32(esp); esp = esp.wrapping_add(4); match k { 0 => edi = v, 1 => esi = v, 2 => ebp = v, 4 => ebx = v, 5 => edx = v, 6 => ecx = v, 7 => eax = v, _ => {} } }
                esp = esp.wrapping_add(0x1C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5b2b92 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5b2b92(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5B2B92, 0);
        let mut pc = 0x5B2B92u32;
        loop {
            match pc {
            0x5B2B92 => {
                { let t = esp; for v in [eax, ecx, edx, ebx, t, ebp, esi, edi] { esp = esp.wrapping_sub(4); self.m.w32(esp, v); } }
                edi = self.m.r32(esp.wrapping_add(0x24));
                esi = self.m.r32(esp.wrapping_add(0x2C));
                ecx = self.m.r32(esp.wrapping_add(0x38));
                let addo = self.m.r32(esp.wrapping_add(0x34));
                edi = edi.wrapping_add(self.m.r32(esp.wrapping_add(0x34)));
                fl_a = edi; fl_b = addo;
                pc = 0x5B2BA3;
                continue;
            }
            0x5B2BA3 => {
                edx = self.m.r32(esp.wrapping_add(0x34));
                pc = 0x5B2BA7;
                continue;
            }
            0x5B2BA7 => {
                eax = (eax & !0xFF) | (((self.m.r8(esi) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5B2BCD; continue; }
                pc = 0x5B2BAD;
                continue;
            }
            0x5B2BAD => {
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                edi = edi.wrapping_sub(1);
                fl_a = edi; fl_b = 0;
                edx = edx.wrapping_sub(1);
                fl_a = edx; fl_b = 0;
                if fl_a != 0 { pc = 0x5B2BA7; continue; }
                pc = 0x5B2BB2;
                continue;
            }
            0x5B2BB2 => {
                let addo = self.m.r32(esp.wrapping_add(0x28));
                edi = edi.wrapping_add(self.m.r32(esp.wrapping_add(0x28)));
                fl_a = edi; fl_b = addo;
                let addo = self.m.r32(esp.wrapping_add(0x34));
                edi = edi.wrapping_add(self.m.r32(esp.wrapping_add(0x34)));
                fl_a = edi; fl_b = addo;
                let addo = self.m.r32(esp.wrapping_add(0x30));
                esi = esi.wrapping_add(self.m.r32(esp.wrapping_add(0x30)));
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = self.m.r32(esp.wrapping_add(0x34));
                esi = esi.wrapping_sub(self.m.r32(esp.wrapping_add(0x34)));
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5B2BA3; continue; }
                pc = 0x5B2BC5;
                continue;
            }
            0x5B2BC5 => {
                pc = 0x5B2BE7;
                continue;
            }
            0x5B2BCD => {
                edi = edi.wrapping_sub(1);
                fl_a = edi; fl_b = 0;
                self.m.w8(edi, ((eax & 0xFF)) as u8);
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                edx = edx.wrapping_sub(1);
                fl_a = edx; fl_b = 0;
                if fl_a != 0 { pc = 0x5B2BA7; continue; }
                pc = 0x5B2BD4;
                continue;
            }
            0x5B2BD4 => {
                let addo = self.m.r32(esp.wrapping_add(0x28));
                edi = edi.wrapping_add(self.m.r32(esp.wrapping_add(0x28)));
                fl_a = edi; fl_b = addo;
                let addo = self.m.r32(esp.wrapping_add(0x34));
                edi = edi.wrapping_add(self.m.r32(esp.wrapping_add(0x34)));
                fl_a = edi; fl_b = addo;
                let addo = self.m.r32(esp.wrapping_add(0x30));
                esi = esi.wrapping_add(self.m.r32(esp.wrapping_add(0x30)));
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = self.m.r32(esp.wrapping_add(0x34));
                esi = esi.wrapping_sub(self.m.r32(esp.wrapping_add(0x34)));
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5B2BA3; continue; }
                pc = 0x5B2BE7;
                continue;
            }
            0x5B2BE7 => {
                for k in 0..8 { let v = self.m.r32(esp); esp = esp.wrapping_add(4); match k { 0 => edi = v, 1 => esi = v, 2 => ebp = v, 4 => ebx = v, 5 => edx = v, 6 => ecx = v, 7 => eax = v, _ => {} } }
                esp = esp.wrapping_add(0x1C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5b2beb (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5b2beb(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5B2BEB, 0);
        let mut pc = 0x5B2BEBu32;
        loop {
            match pc {
            0x5B2BEB => {
                { let t = esp; for v in [eax, ecx, edx, ebx, t, ebp, esi, edi] { esp = esp.wrapping_sub(4); self.m.w32(esp, v); } }
                edi = self.m.r32(esp.wrapping_add(0x24));
                esi = self.m.r32(esp.wrapping_add(0x2C));
                ecx = self.m.r32(esp.wrapping_add(0x34));
                ebx = self.m.r32(esp.wrapping_add(0x30));
                fl_c = ((ebx as u64) >> (32 - 2)) as u32 & 1;
                ebx = ebx.wrapping_shl(2 & 31);
                fl_a = ebx; fl_b = 0;
                fl_a = 0; fl_b = ebx;
                ebx = 0u32.wrapping_sub(ebx);
                let addo = self.m.r32(esp.wrapping_add(0x28));
                ebx = ebx.wrapping_add(self.m.r32(esp.wrapping_add(0x28)));
                fl_a = ebx; fl_b = addo;
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5B2C08;
                continue;
            }
            0x5B2C08 => {
                edx = self.m.r32(esp.wrapping_add(0x30));
                pc = 0x5B2C0C;
                continue;
            }
            0x5B2C0C => {
                eax = (eax & !0xFF) | (((self.m.r8(edi) as u32)) & 0xFF);
                eax = (eax & !0xFF) | (((self.m.r8(eax.wrapping_add(esi.wrapping_mul(1))) as u32)) & 0xFF);
                { self.m.w8(edi, eax as u8); edi = edi.wrapping_add(1); }
                eax = (eax & !0xFF) | (((self.m.r8(edi) as u32)) & 0xFF);
                eax = (eax & !0xFF) | (((self.m.r8(eax.wrapping_add(esi.wrapping_mul(1))) as u32)) & 0xFF);
                { self.m.w8(edi, eax as u8); edi = edi.wrapping_add(1); }
                eax = (eax & !0xFF) | (((self.m.r8(edi) as u32)) & 0xFF);
                eax = (eax & !0xFF) | (((self.m.r8(eax.wrapping_add(esi.wrapping_mul(1))) as u32)) & 0xFF);
                { self.m.w8(edi, eax as u8); edi = edi.wrapping_add(1); }
                eax = (eax & !0xFF) | (((self.m.r8(edi) as u32)) & 0xFF);
                eax = (eax & !0xFF) | (((self.m.r8(eax.wrapping_add(esi.wrapping_mul(1))) as u32)) & 0xFF);
                { self.m.w8(edi, eax as u8); edi = edi.wrapping_add(1); }
                edx = edx.wrapping_sub(1);
                fl_a = edx; fl_b = 0;
                if fl_a != 0 { pc = 0x5B2C0C; continue; }
                pc = 0x5B2C27;
                continue;
            }
            0x5B2C27 => {
                let addo = ebx;
                edi = edi.wrapping_add(ebx);
                fl_a = edi; fl_b = addo;
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5B2C08; continue; }
                pc = 0x5B2C2C;
                continue;
            }
            0x5B2C2C => {
                pc = 0x5B2C2E;
                continue;
            }
            0x5B2C2E => {
                for k in 0..8 { let v = self.m.r32(esp); esp = esp.wrapping_add(4); match k { 0 => edi = v, 1 => esi = v, 2 => ebp = v, 4 => ebx = v, 5 => edx = v, 6 => ecx = v, 7 => eax = v, _ => {} } }
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5b2c32 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5b2c32(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5B2C32, 0);
        let mut pc = 0x5B2C32u32;
        loop {
            match pc {
            0x5B2C32 => {
                { let t = esp; for v in [eax, ecx, edx, ebx, t, ebp, esi, edi] { esp = esp.wrapping_sub(4); self.m.w32(esp, v); } }
                ebp = self.m.r32(esp.wrapping_add(0x24));
                edi = self.m.r32(esp.wrapping_add(0x28));
                esi = self.m.r32(esp.wrapping_add(0x30));
                ecx = self.m.r32(esp.wrapping_add(0x3C));
                fl_a = esi; fl_b = 0x81;
                esi = esi.wrapping_sub(0x81);
                fl_a = edi; fl_b = 0x81;
                edi = edi.wrapping_sub(0x81);
                eax = self.m.r32(esp.wrapping_add(0x38));
                let addo = eax;
                esi = esi.wrapping_add(eax);
                fl_a = esi; fl_b = addo;
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                fl_c = (eax >> (2 - 1)) & 1;
                eax = (eax >> (2 & 31));
                fl_a = eax; fl_b = 0;
                edx = 0x2F;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                let addo = 0x5B324F;
                eax = eax.wrapping_add(0x5B324F);
                fl_a = eax; fl_b = addo;
                edx = eax;
                eax = 0;
                fl_a = 0; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = edx;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5b3263 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5b3263(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5B3263, 0);
        let mut pc = 0x5B3263u32;
        loop {
            match pc {
            0x5B3263 => {
                { let t = esp; for v in [eax, ecx, edx, ebx, t, ebp, esi, edi] { esp = esp.wrapping_sub(4); self.m.w32(esp, v); } }
                ebp = self.m.r32(esp.wrapping_add(0x24));
                edi = self.m.r32(esp.wrapping_add(0x28));
                esi = self.m.r32(esp.wrapping_add(0x30));
                ecx = self.m.r32(esp.wrapping_add(0x3C));
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5B3276;
                continue;
            }
            0x5B3276 => {
                edx = self.m.r32(esp.wrapping_add(0x38));
                pc = 0x5B327A;
                continue;
            }
            0x5B327A => {
                eax = (eax & !0xFF) | (((self.m.r8(esi) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5B32A0; continue; }
                pc = 0x5B3280;
                continue;
            }
            0x5B3280 => {
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = 0;
                edx = edx.wrapping_sub(1);
                fl_a = edx; fl_b = 0;
                if fl_a != 0 { pc = 0x5B327A; continue; }
                pc = 0x5B3285;
                continue;
            }
            0x5B3285 => {
                let addo = self.m.r32(esp.wrapping_add(0x2C));
                edi = edi.wrapping_add(self.m.r32(esp.wrapping_add(0x2C)));
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x38));
                edi = edi.wrapping_sub(self.m.r32(esp.wrapping_add(0x38)));
                let addo = self.m.r32(esp.wrapping_add(0x34));
                esi = esi.wrapping_add(self.m.r32(esp.wrapping_add(0x34)));
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = self.m.r32(esp.wrapping_add(0x38));
                esi = esi.wrapping_sub(self.m.r32(esp.wrapping_add(0x38)));
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5B3276; continue; }
                pc = 0x5B3298;
                continue;
            }
            0x5B3298 => {
                pc = 0x5B32BF;
                continue;
            }
            0x5B32A0 => {
                eax = (eax & !0xFF00) | ((((self.m.r8(edi) as u32)) & 0xFF) << 8);
                eax = (eax & !0xFF) | (((self.m.r8(eax.wrapping_add(ebp.wrapping_mul(1))) as u32)) & 0xFF);
                self.m.w8(edi, ((eax & 0xFF)) as u8);
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = 0;
                edx = edx.wrapping_sub(1);
                fl_a = edx; fl_b = 0;
                if fl_a != 0 { pc = 0x5B327A; continue; }
                pc = 0x5B32AC;
                continue;
            }
            0x5B32AC => {
                let addo = self.m.r32(esp.wrapping_add(0x2C));
                edi = edi.wrapping_add(self.m.r32(esp.wrapping_add(0x2C)));
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x38));
                edi = edi.wrapping_sub(self.m.r32(esp.wrapping_add(0x38)));
                let addo = self.m.r32(esp.wrapping_add(0x34));
                esi = esi.wrapping_add(self.m.r32(esp.wrapping_add(0x34)));
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = self.m.r32(esp.wrapping_add(0x38));
                esi = esi.wrapping_sub(self.m.r32(esp.wrapping_add(0x38)));
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5B3276; continue; }
                pc = 0x5B32BF;
                continue;
            }
            0x5B32BF => {
                for k in 0..8 { let v = self.m.r32(esp); esp = esp.wrapping_add(4); match k { 0 => edi = v, 1 => esi = v, 2 => ebp = v, 4 => ebx = v, 5 => edx = v, 6 => ecx = v, 7 => eax = v, _ => {} } }
                esp = esp.wrapping_add(0x20);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5b32c3 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5b32c3(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5B32C3, 0);
        let mut pc = 0x5B32C3u32;
        loop {
            match pc {
            0x5B32C3 => {
                { let t = esp; for v in [eax, ecx, edx, ebx, t, ebp, esi, edi] { esp = esp.wrapping_sub(4); self.m.w32(esp, v); } }
                ebp = self.m.r32(esp.wrapping_add(0x24));
                edi = self.m.r32(esp.wrapping_add(0x28));
                esi = self.m.r32(esp.wrapping_add(0x30));
                ecx = self.m.r32(esp.wrapping_add(0x3C));
                eax = self.m.r32(esp.wrapping_add(0x38));
                let addo = eax;
                esi = esi.wrapping_add(eax);
                fl_a = esi; fl_b = addo;
                esi = esi.wrapping_sub(1);
                fl_a = esi; fl_b = 0;
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5B32DD;
                continue;
            }
            0x5B32DD => {
                edx = self.m.r32(esp.wrapping_add(0x38));
                pc = 0x5B32E1;
                continue;
            }
            0x5B32E1 => {
                eax = (eax & !0xFF) | (((self.m.r8(esi) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5B3307; continue; }
                pc = 0x5B32E7;
                continue;
            }
            0x5B32E7 => {
                esi = esi.wrapping_sub(1);
                fl_a = esi; fl_b = 0;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = 0;
                edx = edx.wrapping_sub(1);
                fl_a = edx; fl_b = 0;
                if fl_a != 0 { pc = 0x5B32E1; continue; }
                pc = 0x5B32EC;
                continue;
            }
            0x5B32EC => {
                let addo = self.m.r32(esp.wrapping_add(0x2C));
                edi = edi.wrapping_add(self.m.r32(esp.wrapping_add(0x2C)));
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x38));
                edi = edi.wrapping_sub(self.m.r32(esp.wrapping_add(0x38)));
                let addo = self.m.r32(esp.wrapping_add(0x34));
                esi = esi.wrapping_add(self.m.r32(esp.wrapping_add(0x34)));
                fl_a = esi; fl_b = addo;
                let addo = self.m.r32(esp.wrapping_add(0x38));
                esi = esi.wrapping_add(self.m.r32(esp.wrapping_add(0x38)));
                fl_a = esi; fl_b = addo;
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5B32DD; continue; }
                pc = 0x5B32FF;
                continue;
            }
            0x5B32FF => {
                pc = 0x5B3326;
                continue;
            }
            0x5B3307 => {
                eax = (eax & !0xFF00) | ((((self.m.r8(edi) as u32)) & 0xFF) << 8);
                eax = (eax & !0xFF) | (((self.m.r8(eax.wrapping_add(ebp.wrapping_mul(1))) as u32)) & 0xFF);
                self.m.w8(edi, ((eax & 0xFF)) as u8);
                esi = esi.wrapping_sub(1);
                fl_a = esi; fl_b = 0;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = 0;
                edx = edx.wrapping_sub(1);
                fl_a = edx; fl_b = 0;
                if fl_a != 0 { pc = 0x5B32E1; continue; }
                pc = 0x5B3313;
                continue;
            }
            0x5B3313 => {
                let addo = self.m.r32(esp.wrapping_add(0x2C));
                edi = edi.wrapping_add(self.m.r32(esp.wrapping_add(0x2C)));
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x38));
                edi = edi.wrapping_sub(self.m.r32(esp.wrapping_add(0x38)));
                let addo = self.m.r32(esp.wrapping_add(0x34));
                esi = esi.wrapping_add(self.m.r32(esp.wrapping_add(0x34)));
                fl_a = esi; fl_b = addo;
                let addo = self.m.r32(esp.wrapping_add(0x38));
                esi = esi.wrapping_add(self.m.r32(esp.wrapping_add(0x38)));
                fl_a = esi; fl_b = addo;
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5B32DD; continue; }
                pc = 0x5B3326;
                continue;
            }
            0x5B3326 => {
                for k in 0..8 { let v = self.m.r32(esp); esp = esp.wrapping_add(4); match k { 0 => edi = v, 1 => esi = v, 2 => ebp = v, 4 => ebx = v, 5 => edx = v, 6 => ecx = v, 7 => eax = v, _ => {} } }
                esp = esp.wrapping_add(0x20);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5b332a (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5b332a(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5B332A, 0);
        let mut pc = 0x5B332Au32;
        loop {
            match pc {
            0x5B332A => {
                { let t = esp; for v in [eax, ecx, edx, ebx, t, ebp, esi, edi] { esp = esp.wrapping_sub(4); self.m.w32(esp, v); } }
                edi = self.m.r32(esp.wrapping_add(0x24));
                esi = self.m.r32(esp.wrapping_add(0x2C));
                ecx = self.m.r32(esp.wrapping_add(0x38));
                pc = 0x5B3338;
                continue;
            }
            0x5B3338 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x38));
                fl_c = (ecx >> (4 - 1)) & 1;
                ecx = (ecx >> (4 & 31));
                fl_a = ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3361; continue; }
                pc = 0x5B3342;
                continue;
            }
            0x5B3342 => {
                eax = self.m.r32(esi);
                ebx = self.m.r32(esi.wrapping_add(4));
                edx = self.m.r32(esi.wrapping_add(8));
                ebp = self.m.r32(esi.wrapping_add(0xC));
                self.m.w32(edi, (eax));
                self.m.w32(edi.wrapping_add(4), (ebx));
                self.m.w32(edi.wrapping_add(8), (edx));
                self.m.w32(edi.wrapping_add(0xC), (ebp));
                let addo = 0x10;
                esi = esi.wrapping_add(0x10);
                fl_a = esi; fl_b = addo;
                let addo = 0x10;
                edi = edi.wrapping_add(0x10);
                fl_a = edi; fl_b = addo;
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5B3342; continue; }
                pc = 0x5B3361;
                continue;
            }
            0x5B3361 => {
                ecx = self.m.r32(esp.wrapping_add(0x38));
                fl_c = (ecx >> (2 - 1)) & 1;
                ecx = (ecx >> (2 & 31));
                fl_a = ecx; fl_b = 0;
                ecx = ecx & 3;
                fl_a = ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5B336F; continue; }
                pc = 0x5B336D;
                continue;
            }
            0x5B336D => {
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                pc = 0x5B336F;
                continue;
            }
            0x5B336F => {
                ecx = self.m.r32(esp.wrapping_add(0x38));
                ecx = ecx & 3;
                fl_a = ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5B337A; continue; }
                pc = 0x5B3378;
                continue;
            }
            0x5B3378 => {
                { let n = ecx; if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r8(esi); self.m.w8(edi, v); esi = esi.wrapping_add(1); edi = edi.wrapping_add(1); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                pc = 0x5B337A;
                continue;
            }
            0x5B337A => {
                let addo = self.m.r32(esp.wrapping_add(0x2C));
                edi = edi.wrapping_add(self.m.r32(esp.wrapping_add(0x2C)));
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x38));
                edi = edi.wrapping_sub(self.m.r32(esp.wrapping_add(0x38)));
                let addo = self.m.r32(esp.wrapping_add(0x34));
                esi = esi.wrapping_add(self.m.r32(esp.wrapping_add(0x34)));
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = self.m.r32(esp.wrapping_add(0x38));
                esi = esi.wrapping_sub(self.m.r32(esp.wrapping_add(0x38)));
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5B3338; continue; }
                pc = 0x5B338E;
                continue;
            }
            0x5B338E => {
                for k in 0..8 { let v = self.m.r32(esp); esp = esp.wrapping_add(4); match k { 0 => edi = v, 1 => esi = v, 2 => ebp = v, 4 => ebx = v, 5 => edx = v, 6 => ecx = v, 7 => eax = v, _ => {} } }
                esp = esp.wrapping_add(0x1C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5b3392 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5b3392(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5B3392, 0);
        let mut pc = 0x5B3392u32;
        loop {
            match pc {
            0x5B3392 => {
                { let t = esp; for v in [eax, ecx, edx, ebx, t, ebp, esi, edi] { esp = esp.wrapping_sub(4); self.m.w32(esp, v); } }
                edi = self.m.r32(esp.wrapping_add(0x24));
                esi = self.m.r32(esp.wrapping_add(0x2C));
                ecx = self.m.r32(esp.wrapping_add(0x3C));
                ebx = self.m.r32(esp.wrapping_add(0x38));
                pc = 0x5B33A3;
                continue;
            }
            0x5B33A3 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x38));
                eax = self.m.r32(esi);
                eax = eax.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = eax; fl_b = 0;
                self.m.w32(edi, (eax));
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                ebx = ebx.wrapping_sub(1);
                fl_a = ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x5B33CA; continue; }
                pc = 0x5B33B7;
                continue;
            }
            0x5B33B7 => {
                edx = self.m.r32(esi.wrapping_sub(4));
                eax = self.m.r32(esi);
                { let k = ecx & 31; if k != 0 {
                eax = ((((eax as u64) << 32) | edx as u64) << k >> 32) as u32;
                } }
                self.m.w32(edi, (eax));
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                ebx = ebx.wrapping_sub(1);
                fl_a = ebx; fl_b = 0;
                if fl_a != 0 { pc = 0x5B33B7; continue; }
                pc = 0x5B33CA;
                continue;
            }
            0x5B33CA => {
                edx = self.m.r32(esi.wrapping_sub(4));
                eax = 0;
                fl_a = 0; fl_b = 0;
                { let k = ecx & 31; if k != 0 {
                eax = ((((eax as u64) << 32) | edx as u64) << k >> 32) as u32;
                } }
                self.m.w32(edi, (eax));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = self.m.r32(esp.wrapping_add(0x28));
                edi = edi.wrapping_add(self.m.r32(esp.wrapping_add(0x28)));
                fl_a = edi; fl_b = addo;
                let addo = self.m.r32(esp.wrapping_add(0x30));
                esi = esi.wrapping_add(self.m.r32(esp.wrapping_add(0x30)));
                fl_a = esi; fl_b = addo;
                ebx = ebx.wrapping_sub(1);
                fl_a = ebx; fl_b = 0;
                if fl_a != 0 { pc = 0x5B33A3; continue; }
                pc = 0x5B33E0;
                continue;
            }
            0x5B33E0 => {
                for k in 0..8 { let v = self.m.r32(esp); esp = esp.wrapping_add(4); match k { 0 => edi = v, 1 => esi = v, 2 => ebp = v, 4 => ebx = v, 5 => edx = v, 6 => ecx = v, 7 => eax = v, _ => {} } }
                esp = esp.wrapping_add(0x20);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5b33e4 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5b33e4(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5B33E4, 0);
        let mut pc = 0x5B33E4u32;
        loop {
            match pc {
            0x5B33E4 => {
                { let t = esp; for v in [eax, ecx, edx, ebx, t, ebp, esi, edi] { esp = esp.wrapping_sub(4); self.m.w32(esp, v); } }
                edi = self.m.r32(esp.wrapping_add(0x24));
                edx = self.m.r32(esp.wrapping_add(0x28));
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                eax = self.m.r32(esp.wrapping_add(0x30));
                pc = 0x5B33F5;
                continue;
            }
            0x5B33F5 => {
                { let v = (self.m.r32(edi) & eax); self.m.w32(edi, v); }
                fl_a = self.m.r32(edi); fl_b = 0;
                let addo = edx;
                edi = edi.wrapping_add(edx);
                fl_a = edi; fl_b = addo;
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5B33F5; continue; }
                pc = 0x5B33FC;
                continue;
            }
            0x5B33FC => {
                for k in 0..8 { let v = self.m.r32(esp); esp = esp.wrapping_add(4); match k { 0 => edi = v, 1 => esi = v, 2 => ebp = v, 4 => ebx = v, 5 => edx = v, 6 => ecx = v, 7 => eax = v, _ => {} } }
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5b3466 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5b3466(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5B3466, 0);
        let mut pc = 0x5B3466u32;
        loop {
            match pc {
            0x5B3466 => {
                { let t = esp; for v in [eax, ecx, edx, ebx, t, ebp, esi, edi] { esp = esp.wrapping_sub(4); self.m.w32(esp, v); } }
                edi = self.m.r32(esp.wrapping_add(0x24));
                eax = self.m.r32(esp.wrapping_add(0x34));
                ebp = self.m.r32(esp.wrapping_add(0x3C));
                ebx = self.m.r32(esp.wrapping_add(0x30));
                pc = 0x5B3478;
                continue;
            }
            0x5B3478 => {
                edx = self.m.r32(esp.wrapping_add(0x38));
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                pc = 0x5B3480;
                continue;
            }
            0x5B3480 => {
                let addo = ebp;
                edx = edx.wrapping_add(ebp);
                fl_a = edx; fl_b = addo;
                if fl_a >= fl_b { pc = 0x5B348D; continue; }
                pc = 0x5B3484;
                continue;
            }
            0x5B3484 => {
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = 0;
                ecx = ecx.wrapping_sub(1);
                if ecx != 0 { pc = 0x5B3480; continue; }
                pc = 0x5B3487;
                continue;
            }
            0x5B3487 => {
                pc = 0x5B3490;
                continue;
            }
            0x5B3489 => {
                let addo = ebp;
                edx = edx.wrapping_add(ebp);
                fl_a = edx; fl_b = addo;
                if fl_a < fl_b { pc = 0x5B3484; continue; }
                pc = 0x5B348D;
                continue;
            }
            0x5B348D => {
                { self.m.w8(edi, eax as u8); edi = edi.wrapping_add(1); }
                ecx = ecx.wrapping_sub(1);
                if ecx != 0 { pc = 0x5B3489; continue; }
                pc = 0x5B3490;
                continue;
            }
            0x5B3490 => {
                let addo = self.m.r32(esp.wrapping_add(0x28));
                edi = edi.wrapping_add(self.m.r32(esp.wrapping_add(0x28)));
                fl_a = edi; fl_b = addo;
                let addo = 0x66666667;
                { let v = (self.m.r32(esp.wrapping_add(0x38)).wrapping_add(0x66666667)); self.m.w32(esp.wrapping_add(0x38), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x38)); fl_b = addo;
                ebx = ebx.wrapping_sub(1);
                fl_a = ebx; fl_b = 0;
                if fl_a != 0 { pc = 0x5B3478; continue; }
                pc = 0x5B349F;
                continue;
            }
            0x5B349F => {
                for k in 0..8 { let v = self.m.r32(esp); esp = esp.wrapping_add(4); match k { 0 => edi = v, 1 => esi = v, 2 => ebp = v, 4 => ebx = v, 5 => edx = v, 6 => ecx = v, 7 => eax = v, _ => {} } }
                esp = esp.wrapping_add(0x20);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5b3501 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5b3501(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5B3501, 0);
        let mut pc = 0x5B3501u32;
        loop {
            match pc {
            0x5B3501 => {
                eax = self.m.r32(esp.wrapping_add(4));
                ecx = self.m.r32(esp.wrapping_add(8));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = (edx.wrapping_shl(16)) | (eax >> 16);
                fl_a = edx; fl_b = 0;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5B3511)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5b3516 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5b3516(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5B3516, 0);
        let mut pc = 0x5B3516u32;
        loop {
            match pc {
            0x5B3516 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(8));
                { let p = (eax as i32 as i64) * (self.m.r32(esp.wrapping_add(0xC)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ebx = self.m.r32(esp.wrapping_add(0x10));
                ecx = edx;
                { let p = (eax as u64) * (ebx as u64); eax = p as u32; edx = (p >> 32) as u32; fl_a = (edx != 0) as u32; fl_b = 0; }
                eax = ecx;
                eax = eax.wrapping_mul(ebx);
                let addo = edx;
                eax = eax.wrapping_add(edx);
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

    /// WA 0x5b3581 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5b3581(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5B3581, 0);
        let mut pc = 0x5B3581u32;
        loop {
            match pc {
            0x5B3532 => {
                eax = self.m.r32(esp.wrapping_add(4));
                { let t = eax; fl_a = (t == 0) as u32; fl_b = 1; if t != 0 {
                ecx = 31 - t.leading_zeros();
                } }
                if fl_a == fl_b { pc = 0x5B3580; continue; }
                pc = 0x5B353B;
                continue;
            }
            0x5B353B => {
                fl_a = ecx; fl_b = 0xE;
                ecx = ecx.wrapping_sub(0xE);
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5B3562; continue; }
                pc = 0x5B3540;
                continue;
            }
            0x5B3540 => {
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                eax = eax.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = eax; fl_b = 0;
                eax = eax & 0x3FFF;
                fl_a = eax; fl_b = 0;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = 0;
                fl_c = (ecx >> (1 - 1)) & 1;
                ecx = (ecx >> (1 & 31));
                fl_a = ecx; fl_b = 0;
                if fl_c != 0 { pc = 0x5B3558; continue; }
                pc = 0x5B354E;
                continue;
            }
            0x5B354E => {
                eax = (self.m.r8(eax.wrapping_add(0x69D860)) as u32);
                eax = (eax >> ((ecx & 0xFF) & 31));
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5B3558 => {
                eax = (self.m.r8(eax.wrapping_add(0x699860)) as u32);
                eax = (eax >> ((ecx & 0xFF) & 31));
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5B3562 => {
                eax = (eax >> ((ecx & 0xFF) & 31));
                fl_a = eax; fl_b = 0;
                eax = eax & 0x3FFF;
                fl_a = eax; fl_b = 0;
                fl_c = (ecx >> (1 - 1)) & 1;
                ecx = (ecx >> (1 & 31));
                fl_a = ecx; fl_b = 0;
                if fl_c != 0 { pc = 0x5B3577; continue; }
                pc = 0x5B356D;
                continue;
            }
            0x5B356D => {
                eax = (self.m.r8(eax.wrapping_add(0x699860)) as u32);
                eax = eax.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5B3577 => {
                eax = (self.m.r8(eax.wrapping_add(0x69D860)) as u32);
                eax = eax.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = eax; fl_b = 0;
                pc = 0x5B3580;
                continue;
            }
            0x5B3580 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5B3581 => {
                fl_a = self.m.r32(esp.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5B3532; continue; }
                pc = 0x5B3588;
                continue;
            }
            0x5B3588 => {
                eax = self.m.r32(esp.wrapping_add(4));
                edx = self.m.r32(esp.wrapping_add(8));
                { let t = edx; fl_a = (t == 0) as u32; fl_b = 1; if t != 0 {
                ecx = 31 - t.leading_zeros();
                } }
                if fl_a == fl_b { pc = 0x5B35E9; continue; }
                pc = 0x5B3595;
                continue;
            }
            0x5B3595 => {
                fl_a = ecx; fl_b = 0xE;
                ecx = ecx.wrapping_sub(0xE);
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5B35C4; continue; }
                pc = 0x5B359A;
                continue;
            }
            0x5B359A => {
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                { let k = ecx & 31; if k != 0 {
                edx = ((((edx as u64) << 32) | eax as u64) << k >> 32) as u32;
                } }
                edx = edx & 0x3FFF;
                fl_a = edx; fl_b = 0;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = 0;
                fl_c = (ecx >> (1 - 1)) & 1;
                ecx = (ecx >> (1 & 31));
                fl_a = ecx; fl_b = 0;
                if fl_c != 0 { pc = 0x5B35B7; continue; }
                pc = 0x5B35AA;
                continue;
            }
            0x5B35AA => {
                eax = (self.m.r8(edx.wrapping_add(0x69D860)) as u32);
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                eax = (eax >> ((ecx & 0xFF) & 31));
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5B35B7 => {
                eax = (self.m.r8(edx.wrapping_add(0x699860)) as u32);
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                eax = (eax >> ((ecx & 0xFF) & 31));
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5B35C4 => {
                edx = (edx >> ((ecx & 0xFF) & 31));
                fl_a = edx; fl_b = 0;
                edx = edx & 0x3FFF;
                fl_a = edx; fl_b = 0;
                fl_c = (ecx >> (1 - 1)) & 1;
                ecx = (ecx >> (1 & 31));
                fl_a = ecx; fl_b = 0;
                if fl_c != 0 { pc = 0x5B35DD; continue; }
                pc = 0x5B35D0;
                continue;
            }
            0x5B35D0 => {
                eax = (self.m.r8(edx.wrapping_add(0x699860)) as u32);
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5B35DD => {
                eax = (self.m.r8(edx.wrapping_add(0x69D860)) as u32);
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = eax; fl_b = 0;
                pc = 0x5B35E9;
                continue;
            }
            0x5B35E9 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5b35ea (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5b35ea(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5B35EA, 0);
        let mut pc = 0x5B35EAu32;
        loop {
            match pc {
            0x5B35EA => {
                eax = self.m.r32(esp.wrapping_add(4));
                { let p = (eax as i32 as i64) * (eax as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x10));
                { let p = (eax as i32 as i64) * (eax as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                let addo = eax;
                { let v = (self.m.r32(esp).wrapping_add(eax)); self.m.w32(esp, v); }
                fl_a = self.m.r32(esp); fl_b = addo;
                { let v = (self.m.r32(esp.wrapping_add(4)).wrapping_add(edx).wrapping_add((fl_a < fl_b) as u32)); self.m.w32(esp.wrapping_add(4), v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5B3604);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3581(&mut r) { self.gen_bt.push(0x5B3604); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5B35EA, 0x5B3604);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5b3670 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5b3670(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5B3670, 0);
        let mut pc = 0x5B3670u32;
        loop {
            match pc {
            0x5B3670 => {
                { let t = esp; for v in [eax, ecx, edx, ebx, t, ebp, esi, edi] { esp = esp.wrapping_sub(4); self.m.w32(esp, v); } }
                edi = self.m.r32(esp.wrapping_add(0x24));
                edx = self.m.r32(esp.wrapping_add(0x28));
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                eax = self.m.r32(esp.wrapping_add(0x30));
                pc = 0x5B3681;
                continue;
            }
            0x5B3681 => {
                eax = (eax & !0xFF) | (((eax & 0xFF) ^ (self.m.r8(edi) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(edi, ((eax & 0xFF)) as u8);
                let addo = edx;
                edi = edi.wrapping_add(edx);
                fl_a = edi; fl_b = addo;
                eax = (eax & !0xFF) | (((eax & 0xFF) ^ (self.m.r8(edi) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(edi, ((eax & 0xFF)) as u8);
                let addo = edx;
                edi = edi.wrapping_add(edx);
                fl_a = edi; fl_b = addo;
                eax = (eax & !0xFF) | (((eax & 0xFF) ^ (self.m.r8(edi) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(edi, ((eax & 0xFF)) as u8);
                let addo = edx;
                edi = edi.wrapping_add(edx);
                fl_a = edi; fl_b = addo;
                eax = (eax & !0xFF) | (((eax & 0xFF) ^ (self.m.r8(edi) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(edi, ((eax & 0xFF)) as u8);
                let addo = edx;
                edi = edi.wrapping_add(edx);
                fl_a = edi; fl_b = addo;
                eax = (eax & !0xFF) | (((eax & 0xFF) ^ (self.m.r8(edi) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(edi, ((eax & 0xFF)) as u8);
                let addo = edx;
                edi = edi.wrapping_add(edx);
                fl_a = edi; fl_b = addo;
                eax = (eax & !0xFF) | (((eax & 0xFF) ^ (self.m.r8(edi) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(edi, ((eax & 0xFF)) as u8);
                let addo = edx;
                edi = edi.wrapping_add(edx);
                fl_a = edi; fl_b = addo;
                eax = (eax & !0xFF) | (((eax & 0xFF) ^ (self.m.r8(edi) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(edi, ((eax & 0xFF)) as u8);
                let addo = edx;
                edi = edi.wrapping_add(edx);
                fl_a = edi; fl_b = addo;
                eax = (eax & !0xFF) | (((eax & 0xFF) ^ (self.m.r8(edi) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(edi, ((eax & 0xFF)) as u8);
                let addo = edx;
                edi = edi.wrapping_add(edx);
                fl_a = edi; fl_b = addo;
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5B3681; continue; }
                pc = 0x5B36B4;
                continue;
            }
            0x5B36B4 => {
                for k in 0..8 { let v = self.m.r32(esp); esp = esp.wrapping_add(4); match k { 0 => edi = v, 1 => esi = v, 2 => ebp = v, 4 => ebx = v, 5 => edx = v, 6 => ecx = v, 7 => eax = v, _ => {} } }
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5b36b8 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5b36b8(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5B36B8, 0);
        let mut pc = 0x5B36B8u32;
        loop {
            match pc {
            0x5B36B8 => {
                { let t = esp; for v in [eax, ecx, edx, ebx, t, ebp, esi, edi] { esp = esp.wrapping_sub(4); self.m.w32(esp, v); } }
                edi = self.m.r32(esp.wrapping_add(0x24));
                esi = self.m.r32(esp.wrapping_add(0x28));
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                fl_c = ((ecx as u64) >> (32 - 3)) as u32 & 1;
                ecx = ecx.wrapping_shl(3 & 31);
                fl_a = ecx; fl_b = 0;
                pc = 0x5B36C8;
                continue;
            }
            0x5B36C8 => {
                fl_a = (((self.m.r8(edi) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5B36D1; continue; }
                pc = 0x5B36CD;
                continue;
            }
            0x5B36CD => {
                eax = (eax & !0xFF) | (((self.m.r8(esi) as u32)) & 0xFF);
                self.m.w8(edi, ((eax & 0xFF)) as u8);
                pc = 0x5B36D1;
                continue;
            }
            0x5B36D1 => {
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = 0;
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5B36C8; continue; }
                pc = 0x5B36D6;
                continue;
            }
            0x5B36D6 => {
                for k in 0..8 { let v = self.m.r32(esp); esp = esp.wrapping_add(4); match k { 0 => edi = v, 1 => esi = v, 2 => ebp = v, 4 => ebx = v, 5 => edx = v, 6 => ecx = v, 7 => eax = v, _ => {} } }
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5b36da (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5b36da(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5B36DA, 0);
        let mut pc = 0x5B36DAu32;
        loop {
            match pc {
            0x5B36DA => {
                { let t = esp; for v in [eax, ecx, edx, ebx, t, ebp, esi, edi] { esp = esp.wrapping_sub(4); self.m.w32(esp, v); } }
                edi = self.m.r32(esp.wrapping_add(0x24));
                esi = self.m.r32(esp.wrapping_add(0x28));
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                pc = 0x5B36E7;
                continue;
            }
            0x5B36E7 => {
                edx = 8;
                eax = (eax & !0xFF) | ((0) & 0xFF);
                pc = 0x5B36EE;
                continue;
            }
            0x5B36EE => {
                fl_c = ((((eax & 0xFF)) & 0xFF) >> (1 - 1)) & 1;
                eax = (eax & !0xFF) | ((((((eax & 0xFF)) & 0xFF) >> (1 & 31))) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = (((self.m.r8(esi) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5B36F7; continue; }
                pc = 0x5B36F5;
                continue;
            }
            0x5B36F5 => {
                eax = (eax & !0xFF) | (((eax & 0xFF) | 0x80) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                pc = 0x5B36F7;
                continue;
            }
            0x5B36F7 => {
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                edx = edx.wrapping_sub(1);
                fl_a = edx; fl_b = 0;
                if fl_a != 0 { pc = 0x5B36EE; continue; }
                pc = 0x5B36FB;
                continue;
            }
            0x5B36FB => {
                self.m.w8(edi, ((eax & 0xFF)) as u8);
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = 0;
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5B36E7; continue; }
                pc = 0x5B3701;
                continue;
            }
            0x5B3701 => {
                for k in 0..8 { let v = self.m.r32(esp); esp = esp.wrapping_add(4); match k { 0 => edi = v, 1 => esi = v, 2 => ebp = v, 4 => ebx = v, 5 => edx = v, 6 => ecx = v, 7 => eax = v, _ => {} } }
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5b3710 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5b3710(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5B3710, 0);
        let mut pc = 0x5B3710u32;
        loop {
            match pc {
            0x5B3710 => {
                { let t = esp; for v in [eax, ecx, edx, ebx, t, ebp, esi, edi] { esp = esp.wrapping_sub(4); self.m.w32(esp, v); } }
                edi = self.m.r32(esp.wrapping_add(0x24));
                esi = self.m.r32(esp.wrapping_add(0x28));
                ebp = self.m.r32(esp.wrapping_add(0x2C));
                edx = self.m.r32(esp.wrapping_add(0x30));
                ecx = self.m.r32(esp.wrapping_add(0x34));
                ebx = self.m.r32(esp.wrapping_add(0x38));
                eax = self.m.r32(esp.wrapping_add(0x40));
                pc = 0x5B372D;
                continue;
            }
            0x5B372D => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = self.m.r32(edi); fl_b = 0;
                if fl_a == fl_b { pc = 0x5B3AA0; continue; }
                pc = 0x5B3737;
                continue;
            }
            0x5B3737 => {
                fl_a = self.m.r32(edi) & 1; fl_b = 0;
                if fl_a == 0 { pc = 0x5B374F; continue; }
                pc = 0x5B373F;
                continue;
            }
            0x5B373F => {
                fl_a = self.m.r32(edx) & 1; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi, ((eax & 0xFF)) as u8);
                pc = 0x5B374F;
                continue;
            }
            0x5B374F => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 2; fl_b = 0;
                if fl_a == 0 { pc = 0x5B376A; continue; }
                pc = 0x5B3759;
                continue;
            }
            0x5B3759 => {
                fl_a = self.m.r32(edx) & 2; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(1), ((eax & 0xFF)) as u8);
                pc = 0x5B376A;
                continue;
            }
            0x5B376A => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 4; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3785; continue; }
                pc = 0x5B3774;
                continue;
            }
            0x5B3774 => {
                fl_a = self.m.r32(edx) & 4; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(2), ((eax & 0xFF)) as u8);
                pc = 0x5B3785;
                continue;
            }
            0x5B3785 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 8; fl_b = 0;
                if fl_a == 0 { pc = 0x5B37A0; continue; }
                pc = 0x5B378F;
                continue;
            }
            0x5B378F => {
                fl_a = self.m.r32(edx) & 8; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(3), ((eax & 0xFF)) as u8);
                pc = 0x5B37A0;
                continue;
            }
            0x5B37A0 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x10; fl_b = 0;
                if fl_a == 0 { pc = 0x5B37BB; continue; }
                pc = 0x5B37AA;
                continue;
            }
            0x5B37AA => {
                fl_a = self.m.r32(edx) & 0x10; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(4), ((eax & 0xFF)) as u8);
                pc = 0x5B37BB;
                continue;
            }
            0x5B37BB => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x20; fl_b = 0;
                if fl_a == 0 { pc = 0x5B37D6; continue; }
                pc = 0x5B37C5;
                continue;
            }
            0x5B37C5 => {
                fl_a = self.m.r32(edx) & 0x20; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(5), ((eax & 0xFF)) as u8);
                pc = 0x5B37D6;
                continue;
            }
            0x5B37D6 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x40; fl_b = 0;
                if fl_a == 0 { pc = 0x5B37F1; continue; }
                pc = 0x5B37E0;
                continue;
            }
            0x5B37E0 => {
                fl_a = self.m.r32(edx) & 0x40; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(6), ((eax & 0xFF)) as u8);
                pc = 0x5B37F1;
                continue;
            }
            0x5B37F1 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x80; fl_b = 0;
                if fl_a == 0 { pc = 0x5B380C; continue; }
                pc = 0x5B37FB;
                continue;
            }
            0x5B37FB => {
                fl_a = self.m.r32(edx) & 0x80; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(7), ((eax & 0xFF)) as u8);
                pc = 0x5B380C;
                continue;
            }
            0x5B380C => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x100; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3827; continue; }
                pc = 0x5B3816;
                continue;
            }
            0x5B3816 => {
                fl_a = self.m.r32(edx) & 0x100; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(8), ((eax & 0xFF)) as u8);
                pc = 0x5B3827;
                continue;
            }
            0x5B3827 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x200; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3842; continue; }
                pc = 0x5B3831;
                continue;
            }
            0x5B3831 => {
                fl_a = self.m.r32(edx) & 0x200; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(9), ((eax & 0xFF)) as u8);
                pc = 0x5B3842;
                continue;
            }
            0x5B3842 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x400; fl_b = 0;
                if fl_a == 0 { pc = 0x5B385D; continue; }
                pc = 0x5B384C;
                continue;
            }
            0x5B384C => {
                fl_a = self.m.r32(edx) & 0x400; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0xA), ((eax & 0xFF)) as u8);
                pc = 0x5B385D;
                continue;
            }
            0x5B385D => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x800; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3878; continue; }
                pc = 0x5B3867;
                continue;
            }
            0x5B3867 => {
                fl_a = self.m.r32(edx) & 0x800; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0xB), ((eax & 0xFF)) as u8);
                pc = 0x5B3878;
                continue;
            }
            0x5B3878 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x1000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3893; continue; }
                pc = 0x5B3882;
                continue;
            }
            0x5B3882 => {
                fl_a = self.m.r32(edx) & 0x1000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0xC), ((eax & 0xFF)) as u8);
                pc = 0x5B3893;
                continue;
            }
            0x5B3893 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x2000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B38AE; continue; }
                pc = 0x5B389D;
                continue;
            }
            0x5B389D => {
                fl_a = self.m.r32(edx) & 0x2000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0xD), ((eax & 0xFF)) as u8);
                pc = 0x5B38AE;
                continue;
            }
            0x5B38AE => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x4000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B38C9; continue; }
                pc = 0x5B38B8;
                continue;
            }
            0x5B38B8 => {
                fl_a = self.m.r32(edx) & 0x4000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0xE), ((eax & 0xFF)) as u8);
                pc = 0x5B38C9;
                continue;
            }
            0x5B38C9 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x8000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B38E4; continue; }
                pc = 0x5B38D3;
                continue;
            }
            0x5B38D3 => {
                fl_a = self.m.r32(edx) & 0x8000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0xF), ((eax & 0xFF)) as u8);
                pc = 0x5B38E4;
                continue;
            }
            0x5B38E4 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x10000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B38FF; continue; }
                pc = 0x5B38EE;
                continue;
            }
            0x5B38EE => {
                fl_a = self.m.r32(edx) & 0x10000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x10), ((eax & 0xFF)) as u8);
                pc = 0x5B38FF;
                continue;
            }
            0x5B38FF => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x20000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B391A; continue; }
                pc = 0x5B3909;
                continue;
            }
            0x5B3909 => {
                fl_a = self.m.r32(edx) & 0x20000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x11), ((eax & 0xFF)) as u8);
                pc = 0x5B391A;
                continue;
            }
            0x5B391A => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x40000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3935; continue; }
                pc = 0x5B3924;
                continue;
            }
            0x5B3924 => {
                fl_a = self.m.r32(edx) & 0x40000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x12), ((eax & 0xFF)) as u8);
                pc = 0x5B3935;
                continue;
            }
            0x5B3935 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x80000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3950; continue; }
                pc = 0x5B393F;
                continue;
            }
            0x5B393F => {
                fl_a = self.m.r32(edx) & 0x80000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x13), ((eax & 0xFF)) as u8);
                pc = 0x5B3950;
                continue;
            }
            0x5B3950 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x100000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B396B; continue; }
                pc = 0x5B395A;
                continue;
            }
            0x5B395A => {
                fl_a = self.m.r32(edx) & 0x100000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x14), ((eax & 0xFF)) as u8);
                pc = 0x5B396B;
                continue;
            }
            0x5B396B => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x200000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3986; continue; }
                pc = 0x5B3975;
                continue;
            }
            0x5B3975 => {
                fl_a = self.m.r32(edx) & 0x200000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x15), ((eax & 0xFF)) as u8);
                pc = 0x5B3986;
                continue;
            }
            0x5B3986 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x400000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B39A1; continue; }
                pc = 0x5B3990;
                continue;
            }
            0x5B3990 => {
                fl_a = self.m.r32(edx) & 0x400000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x16), ((eax & 0xFF)) as u8);
                pc = 0x5B39A1;
                continue;
            }
            0x5B39A1 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x800000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B39BC; continue; }
                pc = 0x5B39AB;
                continue;
            }
            0x5B39AB => {
                fl_a = self.m.r32(edx) & 0x800000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x17), ((eax & 0xFF)) as u8);
                pc = 0x5B39BC;
                continue;
            }
            0x5B39BC => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x1000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B39D7; continue; }
                pc = 0x5B39C6;
                continue;
            }
            0x5B39C6 => {
                fl_a = self.m.r32(edx) & 0x1000000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x18), ((eax & 0xFF)) as u8);
                pc = 0x5B39D7;
                continue;
            }
            0x5B39D7 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x2000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B39F2; continue; }
                pc = 0x5B39E1;
                continue;
            }
            0x5B39E1 => {
                fl_a = self.m.r32(edx) & 0x2000000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x19), ((eax & 0xFF)) as u8);
                pc = 0x5B39F2;
                continue;
            }
            0x5B39F2 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x4000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3A0D; continue; }
                pc = 0x5B39FC;
                continue;
            }
            0x5B39FC => {
                fl_a = self.m.r32(edx) & 0x4000000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x1A), ((eax & 0xFF)) as u8);
                pc = 0x5B3A0D;
                continue;
            }
            0x5B3A0D => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x8000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3A28; continue; }
                pc = 0x5B3A17;
                continue;
            }
            0x5B3A17 => {
                fl_a = self.m.r32(edx) & 0x8000000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x1B), ((eax & 0xFF)) as u8);
                pc = 0x5B3A28;
                continue;
            }
            0x5B3A28 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x10000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3A43; continue; }
                pc = 0x5B3A32;
                continue;
            }
            0x5B3A32 => {
                fl_a = self.m.r32(edx) & 0x10000000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x1C), ((eax & 0xFF)) as u8);
                pc = 0x5B3A43;
                continue;
            }
            0x5B3A43 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x20000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3A5E; continue; }
                pc = 0x5B3A4D;
                continue;
            }
            0x5B3A4D => {
                fl_a = self.m.r32(edx) & 0x20000000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x1D), ((eax & 0xFF)) as u8);
                pc = 0x5B3A5E;
                continue;
            }
            0x5B3A5E => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x40000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3A79; continue; }
                pc = 0x5B3A68;
                continue;
            }
            0x5B3A68 => {
                fl_a = self.m.r32(edx) & 0x40000000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x1E), ((eax & 0xFF)) as u8);
                pc = 0x5B3A79;
                continue;
            }
            0x5B3A79 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x80000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3A94; continue; }
                pc = 0x5B3A83;
                continue;
            }
            0x5B3A83 => {
                fl_a = self.m.r32(edx) & 0x80000000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x1F), ((eax & 0xFF)) as u8);
                pc = 0x5B3A94;
                continue;
            }
            0x5B3A94 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                eax = self.m.r32(edi);
                eax = !eax;
                { let v = (self.m.r32(ebp) & eax); self.m.w32(ebp, v); }
                fl_a = self.m.r32(ebp); fl_b = 0;
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = ((0x20) & 0xFF);
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_sub(0x20)) & 0xFF);
                pc = 0x5B3AA0;
                continue;
            }
            0x5B3AA0 => {
                let addo = ((0x20) & 0xFF);
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(0x20)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = addo;
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                let addo = 0x20;
                esi = esi.wrapping_add(0x20);
                fl_a = esi; fl_b = addo;
                let addo = 4;
                ebp = ebp.wrapping_add(4);
                fl_a = ebp; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                eax = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5B372D; continue; }
                pc = 0x5B3AB7;
                continue;
            }
            0x5B3AB7 => {
                for k in 0..8 { let v = self.m.r32(esp); esp = esp.wrapping_add(4); match k { 0 => edi = v, 1 => esi = v, 2 => ebp = v, 4 => ebx = v, 5 => edx = v, 6 => ecx = v, 7 => eax = v, _ => {} } }
                eax = 1;
                esp = esp.wrapping_add(0x24);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5b3ac0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5b3ac0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5B3AC0, 0);
        let mut pc = 0x5B3AC0u32;
        loop {
            match pc {
            0x5B3AC0 => {
                { let t = esp; for v in [eax, ecx, edx, ebx, t, ebp, esi, edi] { esp = esp.wrapping_sub(4); self.m.w32(esp, v); } }
                edi = self.m.r32(esp.wrapping_add(0x24));
                esi = self.m.r32(esp.wrapping_add(0x28));
                ebp = self.m.r32(esp.wrapping_add(0x2C));
                edx = self.m.r32(esp.wrapping_add(0x3C));
                ecx = self.m.r32(esp.wrapping_add(0x40));
                pc = 0x5B3AD5;
                continue;
            }
            0x5B3AD5 => {
                eax = self.m.r32(edi);
                eax = eax & self.m.r32(ebp);
                fl_a = eax; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3C21; continue; }
                pc = 0x5B3AE2;
                continue;
            }
            0x5B3AE2 => {
                fl_a = eax & 1; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3AEB; continue; }
                pc = 0x5B3AE9;
                continue;
            }
            0x5B3AE9 => {
                self.m.w8(esi, ((edx & 0xFF)) as u8);
                pc = 0x5B3AEB;
                continue;
            }
            0x5B3AEB => {
                fl_a = eax & 2; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3AF5; continue; }
                pc = 0x5B3AF2;
                continue;
            }
            0x5B3AF2 => {
                self.m.w8(esi.wrapping_add(1), ((edx & 0xFF)) as u8);
                pc = 0x5B3AF5;
                continue;
            }
            0x5B3AF5 => {
                fl_a = eax & 4; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3AFF; continue; }
                pc = 0x5B3AFC;
                continue;
            }
            0x5B3AFC => {
                self.m.w8(esi.wrapping_add(2), ((edx & 0xFF)) as u8);
                pc = 0x5B3AFF;
                continue;
            }
            0x5B3AFF => {
                fl_a = eax & 8; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3B09; continue; }
                pc = 0x5B3B06;
                continue;
            }
            0x5B3B06 => {
                self.m.w8(esi.wrapping_add(3), ((edx & 0xFF)) as u8);
                pc = 0x5B3B09;
                continue;
            }
            0x5B3B09 => {
                fl_a = eax & 0x10; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3B13; continue; }
                pc = 0x5B3B10;
                continue;
            }
            0x5B3B10 => {
                self.m.w8(esi.wrapping_add(4), ((edx & 0xFF)) as u8);
                pc = 0x5B3B13;
                continue;
            }
            0x5B3B13 => {
                fl_a = eax & 0x20; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3B1D; continue; }
                pc = 0x5B3B1A;
                continue;
            }
            0x5B3B1A => {
                self.m.w8(esi.wrapping_add(5), ((edx & 0xFF)) as u8);
                pc = 0x5B3B1D;
                continue;
            }
            0x5B3B1D => {
                fl_a = eax & 0x40; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3B27; continue; }
                pc = 0x5B3B24;
                continue;
            }
            0x5B3B24 => {
                self.m.w8(esi.wrapping_add(6), ((edx & 0xFF)) as u8);
                pc = 0x5B3B27;
                continue;
            }
            0x5B3B27 => {
                fl_a = eax & 0x80; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3B31; continue; }
                pc = 0x5B3B2E;
                continue;
            }
            0x5B3B2E => {
                self.m.w8(esi.wrapping_add(7), ((edx & 0xFF)) as u8);
                pc = 0x5B3B31;
                continue;
            }
            0x5B3B31 => {
                fl_a = eax & 0x100; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3B3B; continue; }
                pc = 0x5B3B38;
                continue;
            }
            0x5B3B38 => {
                self.m.w8(esi.wrapping_add(8), ((edx & 0xFF)) as u8);
                pc = 0x5B3B3B;
                continue;
            }
            0x5B3B3B => {
                fl_a = eax & 0x200; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3B45; continue; }
                pc = 0x5B3B42;
                continue;
            }
            0x5B3B42 => {
                self.m.w8(esi.wrapping_add(9), ((edx & 0xFF)) as u8);
                pc = 0x5B3B45;
                continue;
            }
            0x5B3B45 => {
                fl_a = eax & 0x400; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3B4F; continue; }
                pc = 0x5B3B4C;
                continue;
            }
            0x5B3B4C => {
                self.m.w8(esi.wrapping_add(0xA), ((edx & 0xFF)) as u8);
                pc = 0x5B3B4F;
                continue;
            }
            0x5B3B4F => {
                fl_a = eax & 0x800; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3B59; continue; }
                pc = 0x5B3B56;
                continue;
            }
            0x5B3B56 => {
                self.m.w8(esi.wrapping_add(0xB), ((edx & 0xFF)) as u8);
                pc = 0x5B3B59;
                continue;
            }
            0x5B3B59 => {
                fl_a = eax & 0x1000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3B63; continue; }
                pc = 0x5B3B60;
                continue;
            }
            0x5B3B60 => {
                self.m.w8(esi.wrapping_add(0xC), ((edx & 0xFF)) as u8);
                pc = 0x5B3B63;
                continue;
            }
            0x5B3B63 => {
                fl_a = eax & 0x2000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3B6D; continue; }
                pc = 0x5B3B6A;
                continue;
            }
            0x5B3B6A => {
                self.m.w8(esi.wrapping_add(0xD), ((edx & 0xFF)) as u8);
                pc = 0x5B3B6D;
                continue;
            }
            0x5B3B6D => {
                fl_a = eax & 0x4000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3B77; continue; }
                pc = 0x5B3B74;
                continue;
            }
            0x5B3B74 => {
                self.m.w8(esi.wrapping_add(0xE), ((edx & 0xFF)) as u8);
                pc = 0x5B3B77;
                continue;
            }
            0x5B3B77 => {
                fl_a = eax & 0x8000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3B81; continue; }
                pc = 0x5B3B7E;
                continue;
            }
            0x5B3B7E => {
                self.m.w8(esi.wrapping_add(0xF), ((edx & 0xFF)) as u8);
                pc = 0x5B3B81;
                continue;
            }
            0x5B3B81 => {
                fl_a = eax & 0x10000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3B8B; continue; }
                pc = 0x5B3B88;
                continue;
            }
            0x5B3B88 => {
                self.m.w8(esi.wrapping_add(0x10), ((edx & 0xFF)) as u8);
                pc = 0x5B3B8B;
                continue;
            }
            0x5B3B8B => {
                fl_a = eax & 0x20000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3B95; continue; }
                pc = 0x5B3B92;
                continue;
            }
            0x5B3B92 => {
                self.m.w8(esi.wrapping_add(0x11), ((edx & 0xFF)) as u8);
                pc = 0x5B3B95;
                continue;
            }
            0x5B3B95 => {
                fl_a = eax & 0x40000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3B9F; continue; }
                pc = 0x5B3B9C;
                continue;
            }
            0x5B3B9C => {
                self.m.w8(esi.wrapping_add(0x12), ((edx & 0xFF)) as u8);
                pc = 0x5B3B9F;
                continue;
            }
            0x5B3B9F => {
                fl_a = eax & 0x80000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3BA9; continue; }
                pc = 0x5B3BA6;
                continue;
            }
            0x5B3BA6 => {
                self.m.w8(esi.wrapping_add(0x13), ((edx & 0xFF)) as u8);
                pc = 0x5B3BA9;
                continue;
            }
            0x5B3BA9 => {
                fl_a = eax & 0x100000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3BB3; continue; }
                pc = 0x5B3BB0;
                continue;
            }
            0x5B3BB0 => {
                self.m.w8(esi.wrapping_add(0x14), ((edx & 0xFF)) as u8);
                pc = 0x5B3BB3;
                continue;
            }
            0x5B3BB3 => {
                fl_a = eax & 0x200000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3BBD; continue; }
                pc = 0x5B3BBA;
                continue;
            }
            0x5B3BBA => {
                self.m.w8(esi.wrapping_add(0x15), ((edx & 0xFF)) as u8);
                pc = 0x5B3BBD;
                continue;
            }
            0x5B3BBD => {
                fl_a = eax & 0x400000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3BC7; continue; }
                pc = 0x5B3BC4;
                continue;
            }
            0x5B3BC4 => {
                self.m.w8(esi.wrapping_add(0x16), ((edx & 0xFF)) as u8);
                pc = 0x5B3BC7;
                continue;
            }
            0x5B3BC7 => {
                fl_a = eax & 0x800000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3BD1; continue; }
                pc = 0x5B3BCE;
                continue;
            }
            0x5B3BCE => {
                self.m.w8(esi.wrapping_add(0x17), ((edx & 0xFF)) as u8);
                pc = 0x5B3BD1;
                continue;
            }
            0x5B3BD1 => {
                fl_a = eax & 0x1000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3BDB; continue; }
                pc = 0x5B3BD8;
                continue;
            }
            0x5B3BD8 => {
                self.m.w8(esi.wrapping_add(0x18), ((edx & 0xFF)) as u8);
                pc = 0x5B3BDB;
                continue;
            }
            0x5B3BDB => {
                fl_a = eax & 0x2000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3BE5; continue; }
                pc = 0x5B3BE2;
                continue;
            }
            0x5B3BE2 => {
                self.m.w8(esi.wrapping_add(0x19), ((edx & 0xFF)) as u8);
                pc = 0x5B3BE5;
                continue;
            }
            0x5B3BE5 => {
                fl_a = eax & 0x4000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3BEF; continue; }
                pc = 0x5B3BEC;
                continue;
            }
            0x5B3BEC => {
                self.m.w8(esi.wrapping_add(0x1A), ((edx & 0xFF)) as u8);
                pc = 0x5B3BEF;
                continue;
            }
            0x5B3BEF => {
                fl_a = eax & 0x8000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3BF9; continue; }
                pc = 0x5B3BF6;
                continue;
            }
            0x5B3BF6 => {
                self.m.w8(esi.wrapping_add(0x1B), ((edx & 0xFF)) as u8);
                pc = 0x5B3BF9;
                continue;
            }
            0x5B3BF9 => {
                fl_a = eax & 0x10000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3C03; continue; }
                pc = 0x5B3C00;
                continue;
            }
            0x5B3C00 => {
                self.m.w8(esi.wrapping_add(0x1C), ((edx & 0xFF)) as u8);
                pc = 0x5B3C03;
                continue;
            }
            0x5B3C03 => {
                fl_a = eax & 0x20000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3C0D; continue; }
                pc = 0x5B3C0A;
                continue;
            }
            0x5B3C0A => {
                self.m.w8(esi.wrapping_add(0x1D), ((edx & 0xFF)) as u8);
                pc = 0x5B3C0D;
                continue;
            }
            0x5B3C0D => {
                fl_a = eax & 0x40000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3C17; continue; }
                pc = 0x5B3C14;
                continue;
            }
            0x5B3C14 => {
                self.m.w8(esi.wrapping_add(0x1E), ((edx & 0xFF)) as u8);
                pc = 0x5B3C17;
                continue;
            }
            0x5B3C17 => {
                fl_a = eax & 0x80000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3C21; continue; }
                pc = 0x5B3C1E;
                continue;
            }
            0x5B3C1E => {
                self.m.w8(esi.wrapping_add(0x1F), ((edx & 0xFF)) as u8);
                pc = 0x5B3C21;
                continue;
            }
            0x5B3C21 => {
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                let addo = 0x20;
                esi = esi.wrapping_add(0x20);
                fl_a = esi; fl_b = addo;
                let addo = 4;
                ebp = ebp.wrapping_add(4);
                fl_a = ebp; fl_b = addo;
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5B3AD5; continue; }
                pc = 0x5B3C31;
                continue;
            }
            0x5B3C31 => {
                for k in 0..8 { let v = self.m.r32(esp); esp = esp.wrapping_add(4); match k { 0 => edi = v, 1 => esi = v, 2 => ebp = v, 4 => ebx = v, 5 => edx = v, 6 => ecx = v, 7 => eax = v, _ => {} } }
                eax = 1;
                esp = esp.wrapping_add(0x24);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5b3c3a (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5b3c3a(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5B3C3A, 0);
        let mut pc = 0x5B3C3Au32;
        loop {
            match pc {
            0x5B3C3A => {
                { let t = esp; for v in [eax, ecx, edx, ebx, t, ebp, esi, edi] { esp = esp.wrapping_sub(4); self.m.w32(esp, v); } }
                edi = self.m.r32(esp.wrapping_add(0x24));
                esi = self.m.r32(esp.wrapping_add(0x28));
                edx = self.m.r32(esp.wrapping_add(0x30));
                ecx = self.m.r32(esp.wrapping_add(0x40));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5B3C4D;
                continue;
            }
            0x5B3C4D => {
                eax = self.m.r32(edi);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3DBB; continue; }
                pc = 0x5B3C57;
                continue;
            }
            0x5B3C57 => {
                eax = !eax;
                if fl_a == 0 { pc = 0x5B3DA2; continue; }
                pc = 0x5B3C5F;
                continue;
            }
            0x5B3C5F => {
                fl_a = eax & 1; fl_b = 0;
                if fl_a != 0 { pc = 0x5B3C68; continue; }
                pc = 0x5B3C66;
                continue;
            }
            0x5B3C66 => {
                self.m.w8(esi, ((ebx & 0xFF)) as u8);
                pc = 0x5B3C68;
                continue;
            }
            0x5B3C68 => {
                fl_a = eax & 2; fl_b = 0;
                if fl_a != 0 { pc = 0x5B3C72; continue; }
                pc = 0x5B3C6F;
                continue;
            }
            0x5B3C6F => {
                self.m.w8(esi.wrapping_add(1), ((ebx & 0xFF)) as u8);
                pc = 0x5B3C72;
                continue;
            }
            0x5B3C72 => {
                fl_a = eax & 4; fl_b = 0;
                if fl_a != 0 { pc = 0x5B3C7C; continue; }
                pc = 0x5B3C79;
                continue;
            }
            0x5B3C79 => {
                self.m.w8(esi.wrapping_add(2), ((ebx & 0xFF)) as u8);
                pc = 0x5B3C7C;
                continue;
            }
            0x5B3C7C => {
                fl_a = eax & 8; fl_b = 0;
                if fl_a != 0 { pc = 0x5B3C86; continue; }
                pc = 0x5B3C83;
                continue;
            }
            0x5B3C83 => {
                self.m.w8(esi.wrapping_add(3), ((ebx & 0xFF)) as u8);
                pc = 0x5B3C86;
                continue;
            }
            0x5B3C86 => {
                fl_a = eax & 0x10; fl_b = 0;
                if fl_a != 0 { pc = 0x5B3C90; continue; }
                pc = 0x5B3C8D;
                continue;
            }
            0x5B3C8D => {
                self.m.w8(esi.wrapping_add(4), ((ebx & 0xFF)) as u8);
                pc = 0x5B3C90;
                continue;
            }
            0x5B3C90 => {
                fl_a = eax & 0x20; fl_b = 0;
                if fl_a != 0 { pc = 0x5B3C9A; continue; }
                pc = 0x5B3C97;
                continue;
            }
            0x5B3C97 => {
                self.m.w8(esi.wrapping_add(5), ((ebx & 0xFF)) as u8);
                pc = 0x5B3C9A;
                continue;
            }
            0x5B3C9A => {
                fl_a = eax & 0x40; fl_b = 0;
                if fl_a != 0 { pc = 0x5B3CA4; continue; }
                pc = 0x5B3CA1;
                continue;
            }
            0x5B3CA1 => {
                self.m.w8(esi.wrapping_add(6), ((ebx & 0xFF)) as u8);
                pc = 0x5B3CA4;
                continue;
            }
            0x5B3CA4 => {
                fl_a = eax & 0x80; fl_b = 0;
                if fl_a != 0 { pc = 0x5B3CAE; continue; }
                pc = 0x5B3CAB;
                continue;
            }
            0x5B3CAB => {
                self.m.w8(esi.wrapping_add(7), ((ebx & 0xFF)) as u8);
                pc = 0x5B3CAE;
                continue;
            }
            0x5B3CAE => {
                fl_a = eax & 0x100; fl_b = 0;
                if fl_a != 0 { pc = 0x5B3CB8; continue; }
                pc = 0x5B3CB5;
                continue;
            }
            0x5B3CB5 => {
                self.m.w8(esi.wrapping_add(8), ((ebx & 0xFF)) as u8);
                pc = 0x5B3CB8;
                continue;
            }
            0x5B3CB8 => {
                fl_a = eax & 0x200; fl_b = 0;
                if fl_a != 0 { pc = 0x5B3CC2; continue; }
                pc = 0x5B3CBF;
                continue;
            }
            0x5B3CBF => {
                self.m.w8(esi.wrapping_add(9), ((ebx & 0xFF)) as u8);
                pc = 0x5B3CC2;
                continue;
            }
            0x5B3CC2 => {
                fl_a = eax & 0x400; fl_b = 0;
                if fl_a != 0 { pc = 0x5B3CCC; continue; }
                pc = 0x5B3CC9;
                continue;
            }
            0x5B3CC9 => {
                self.m.w8(esi.wrapping_add(0xA), ((ebx & 0xFF)) as u8);
                pc = 0x5B3CCC;
                continue;
            }
            0x5B3CCC => {
                fl_a = eax & 0x800; fl_b = 0;
                if fl_a != 0 { pc = 0x5B3CD6; continue; }
                pc = 0x5B3CD3;
                continue;
            }
            0x5B3CD3 => {
                self.m.w8(esi.wrapping_add(0xB), ((ebx & 0xFF)) as u8);
                pc = 0x5B3CD6;
                continue;
            }
            0x5B3CD6 => {
                fl_a = eax & 0x1000; fl_b = 0;
                if fl_a != 0 { pc = 0x5B3CE0; continue; }
                pc = 0x5B3CDD;
                continue;
            }
            0x5B3CDD => {
                self.m.w8(esi.wrapping_add(0xC), ((ebx & 0xFF)) as u8);
                pc = 0x5B3CE0;
                continue;
            }
            0x5B3CE0 => {
                fl_a = eax & 0x2000; fl_b = 0;
                if fl_a != 0 { pc = 0x5B3CEA; continue; }
                pc = 0x5B3CE7;
                continue;
            }
            0x5B3CE7 => {
                self.m.w8(esi.wrapping_add(0xD), ((ebx & 0xFF)) as u8);
                pc = 0x5B3CEA;
                continue;
            }
            0x5B3CEA => {
                fl_a = eax & 0x4000; fl_b = 0;
                if fl_a != 0 { pc = 0x5B3CF4; continue; }
                pc = 0x5B3CF1;
                continue;
            }
            0x5B3CF1 => {
                self.m.w8(esi.wrapping_add(0xE), ((ebx & 0xFF)) as u8);
                pc = 0x5B3CF4;
                continue;
            }
            0x5B3CF4 => {
                fl_a = eax & 0x8000; fl_b = 0;
                if fl_a != 0 { pc = 0x5B3CFE; continue; }
                pc = 0x5B3CFB;
                continue;
            }
            0x5B3CFB => {
                self.m.w8(esi.wrapping_add(0xF), ((ebx & 0xFF)) as u8);
                pc = 0x5B3CFE;
                continue;
            }
            0x5B3CFE => {
                fl_a = eax & 0x10000; fl_b = 0;
                if fl_a != 0 { pc = 0x5B3D08; continue; }
                pc = 0x5B3D05;
                continue;
            }
            0x5B3D05 => {
                self.m.w8(esi.wrapping_add(0x10), ((ebx & 0xFF)) as u8);
                pc = 0x5B3D08;
                continue;
            }
            0x5B3D08 => {
                fl_a = eax & 0x20000; fl_b = 0;
                if fl_a != 0 { pc = 0x5B3D12; continue; }
                pc = 0x5B3D0F;
                continue;
            }
            0x5B3D0F => {
                self.m.w8(esi.wrapping_add(0x11), ((ebx & 0xFF)) as u8);
                pc = 0x5B3D12;
                continue;
            }
            0x5B3D12 => {
                fl_a = eax & 0x40000; fl_b = 0;
                if fl_a != 0 { pc = 0x5B3D1C; continue; }
                pc = 0x5B3D19;
                continue;
            }
            0x5B3D19 => {
                self.m.w8(esi.wrapping_add(0x12), ((ebx & 0xFF)) as u8);
                pc = 0x5B3D1C;
                continue;
            }
            0x5B3D1C => {
                fl_a = eax & 0x80000; fl_b = 0;
                if fl_a != 0 { pc = 0x5B3D26; continue; }
                pc = 0x5B3D23;
                continue;
            }
            0x5B3D23 => {
                self.m.w8(esi.wrapping_add(0x13), ((ebx & 0xFF)) as u8);
                pc = 0x5B3D26;
                continue;
            }
            0x5B3D26 => {
                fl_a = eax & 0x100000; fl_b = 0;
                if fl_a != 0 { pc = 0x5B3D30; continue; }
                pc = 0x5B3D2D;
                continue;
            }
            0x5B3D2D => {
                self.m.w8(esi.wrapping_add(0x14), ((ebx & 0xFF)) as u8);
                pc = 0x5B3D30;
                continue;
            }
            0x5B3D30 => {
                fl_a = eax & 0x200000; fl_b = 0;
                if fl_a != 0 { pc = 0x5B3D3A; continue; }
                pc = 0x5B3D37;
                continue;
            }
            0x5B3D37 => {
                self.m.w8(esi.wrapping_add(0x15), ((ebx & 0xFF)) as u8);
                pc = 0x5B3D3A;
                continue;
            }
            0x5B3D3A => {
                fl_a = eax & 0x400000; fl_b = 0;
                if fl_a != 0 { pc = 0x5B3D44; continue; }
                pc = 0x5B3D41;
                continue;
            }
            0x5B3D41 => {
                self.m.w8(esi.wrapping_add(0x16), ((ebx & 0xFF)) as u8);
                pc = 0x5B3D44;
                continue;
            }
            0x5B3D44 => {
                fl_a = eax & 0x800000; fl_b = 0;
                if fl_a != 0 { pc = 0x5B3D4E; continue; }
                pc = 0x5B3D4B;
                continue;
            }
            0x5B3D4B => {
                self.m.w8(esi.wrapping_add(0x17), ((ebx & 0xFF)) as u8);
                pc = 0x5B3D4E;
                continue;
            }
            0x5B3D4E => {
                fl_a = eax & 0x1000000; fl_b = 0;
                if fl_a != 0 { pc = 0x5B3D58; continue; }
                pc = 0x5B3D55;
                continue;
            }
            0x5B3D55 => {
                self.m.w8(esi.wrapping_add(0x18), ((ebx & 0xFF)) as u8);
                pc = 0x5B3D58;
                continue;
            }
            0x5B3D58 => {
                fl_a = eax & 0x2000000; fl_b = 0;
                if fl_a != 0 { pc = 0x5B3D62; continue; }
                pc = 0x5B3D5F;
                continue;
            }
            0x5B3D5F => {
                self.m.w8(esi.wrapping_add(0x19), ((ebx & 0xFF)) as u8);
                pc = 0x5B3D62;
                continue;
            }
            0x5B3D62 => {
                fl_a = eax & 0x4000000; fl_b = 0;
                if fl_a != 0 { pc = 0x5B3D6C; continue; }
                pc = 0x5B3D69;
                continue;
            }
            0x5B3D69 => {
                self.m.w8(esi.wrapping_add(0x1A), ((ebx & 0xFF)) as u8);
                pc = 0x5B3D6C;
                continue;
            }
            0x5B3D6C => {
                fl_a = eax & 0x8000000; fl_b = 0;
                if fl_a != 0 { pc = 0x5B3D76; continue; }
                pc = 0x5B3D73;
                continue;
            }
            0x5B3D73 => {
                self.m.w8(esi.wrapping_add(0x1B), ((ebx & 0xFF)) as u8);
                pc = 0x5B3D76;
                continue;
            }
            0x5B3D76 => {
                fl_a = eax & 0x10000000; fl_b = 0;
                if fl_a != 0 { pc = 0x5B3D80; continue; }
                pc = 0x5B3D7D;
                continue;
            }
            0x5B3D7D => {
                self.m.w8(esi.wrapping_add(0x1C), ((ebx & 0xFF)) as u8);
                pc = 0x5B3D80;
                continue;
            }
            0x5B3D80 => {
                fl_a = eax & 0x20000000; fl_b = 0;
                if fl_a != 0 { pc = 0x5B3D8A; continue; }
                pc = 0x5B3D87;
                continue;
            }
            0x5B3D87 => {
                self.m.w8(esi.wrapping_add(0x1D), ((ebx & 0xFF)) as u8);
                pc = 0x5B3D8A;
                continue;
            }
            0x5B3D8A => {
                fl_a = eax & 0x40000000; fl_b = 0;
                if fl_a != 0 { pc = 0x5B3D94; continue; }
                pc = 0x5B3D91;
                continue;
            }
            0x5B3D91 => {
                self.m.w8(esi.wrapping_add(0x1E), ((ebx & 0xFF)) as u8);
                pc = 0x5B3D94;
                continue;
            }
            0x5B3D94 => {
                fl_a = eax & 0x80000000; fl_b = 0;
                if fl_a != 0 { pc = 0x5B3D9E; continue; }
                pc = 0x5B3D9B;
                continue;
            }
            0x5B3D9B => {
                self.m.w8(esi.wrapping_add(0x1F), ((ebx & 0xFF)) as u8);
                pc = 0x5B3D9E;
                continue;
            }
            0x5B3D9E => {
                { let v = (self.m.r32(edx) & eax); self.m.w32(edx, v); }
                fl_a = self.m.r32(edx); fl_b = 0;
                pc = 0x5B3DBB;
                continue;
            }
            0x5B3DA2 => {
                self.m.w32(esi, (ebx));
                self.m.w32(esi.wrapping_add(4), (ebx));
                self.m.w32(esi.wrapping_add(8), (ebx));
                self.m.w32(esi.wrapping_add(0xC), (ebx));
                self.m.w32(esi.wrapping_add(0x10), (ebx));
                self.m.w32(esi.wrapping_add(0x14), (ebx));
                self.m.w32(esi.wrapping_add(0x18), (ebx));
                self.m.w32(esi.wrapping_add(0x1C), (ebx));
                self.m.w32(edx, (ebx));
                pc = 0x5B3DBB;
                continue;
            }
            0x5B3DBB => {
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                let addo = 0x20;
                esi = esi.wrapping_add(0x20);
                fl_a = esi; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5B3C4D; continue; }
                pc = 0x5B3DCB;
                continue;
            }
            0x5B3DCB => {
                for k in 0..8 { let v = self.m.r32(esp); esp = esp.wrapping_add(4); match k { 0 => edi = v, 1 => esi = v, 2 => ebp = v, 4 => ebx = v, 5 => edx = v, 6 => ecx = v, 7 => eax = v, _ => {} } }
                eax = 1;
                esp = esp.wrapping_add(0x24);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5b3de0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5b3de0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5B3DE0, 0);
        let mut pc = 0x5B3DE0u32;
        loop {
            match pc {
            0x5B3DE0 => {
                { let t = esp; for v in [eax, ecx, edx, ebx, t, ebp, esi, edi] { esp = esp.wrapping_sub(4); self.m.w32(esp, v); } }
                edi = self.m.r32(esp.wrapping_add(0x24));
                esi = self.m.r32(esp.wrapping_add(0x44));
                ebp = self.m.r32(esp.wrapping_add(0x2C));
                edx = self.m.r32(esp.wrapping_add(0x30));
                ecx = self.m.r32(esp.wrapping_add(0x48));
                ebx = self.m.r32(esp.wrapping_add(0x38));
                eax = self.m.r32(esp.wrapping_add(0x40));
                pc = 0x5B3DFD;
                continue;
            }
            0x5B3DFD => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = self.m.r32(edi); fl_b = 0;
                if fl_a == fl_b { pc = 0x5B4169; continue; }
                pc = 0x5B3E07;
                continue;
            }
            0x5B3E07 => {
                fl_a = self.m.r32(edi) & 1; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3E1F; continue; }
                pc = 0x5B3E0F;
                continue;
            }
            0x5B3E0F => {
                fl_a = self.m.r32(edx) & 1; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi, ((eax & 0xFF)) as u8);
                pc = 0x5B3E1F;
                continue;
            }
            0x5B3E1F => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 2; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3E3A; continue; }
                pc = 0x5B3E29;
                continue;
            }
            0x5B3E29 => {
                fl_a = self.m.r32(edx) & 2; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(1), ((eax & 0xFF)) as u8);
                pc = 0x5B3E3A;
                continue;
            }
            0x5B3E3A => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 4; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3E55; continue; }
                pc = 0x5B3E44;
                continue;
            }
            0x5B3E44 => {
                fl_a = self.m.r32(edx) & 4; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(2), ((eax & 0xFF)) as u8);
                pc = 0x5B3E55;
                continue;
            }
            0x5B3E55 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 8; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3E70; continue; }
                pc = 0x5B3E5F;
                continue;
            }
            0x5B3E5F => {
                fl_a = self.m.r32(edx) & 8; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(3), ((eax & 0xFF)) as u8);
                pc = 0x5B3E70;
                continue;
            }
            0x5B3E70 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x10; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3E8B; continue; }
                pc = 0x5B3E7A;
                continue;
            }
            0x5B3E7A => {
                fl_a = self.m.r32(edx) & 0x10; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(4), ((eax & 0xFF)) as u8);
                pc = 0x5B3E8B;
                continue;
            }
            0x5B3E8B => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x20; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3EA6; continue; }
                pc = 0x5B3E95;
                continue;
            }
            0x5B3E95 => {
                fl_a = self.m.r32(edx) & 0x20; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(5), ((eax & 0xFF)) as u8);
                pc = 0x5B3EA6;
                continue;
            }
            0x5B3EA6 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x40; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3EC1; continue; }
                pc = 0x5B3EB0;
                continue;
            }
            0x5B3EB0 => {
                fl_a = self.m.r32(edx) & 0x40; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(6), ((eax & 0xFF)) as u8);
                pc = 0x5B3EC1;
                continue;
            }
            0x5B3EC1 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x80; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3EDC; continue; }
                pc = 0x5B3ECB;
                continue;
            }
            0x5B3ECB => {
                fl_a = self.m.r32(edx) & 0x80; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(7), ((eax & 0xFF)) as u8);
                pc = 0x5B3EDC;
                continue;
            }
            0x5B3EDC => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x100; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3EF7; continue; }
                pc = 0x5B3EE6;
                continue;
            }
            0x5B3EE6 => {
                fl_a = self.m.r32(edx) & 0x100; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(8), ((eax & 0xFF)) as u8);
                pc = 0x5B3EF7;
                continue;
            }
            0x5B3EF7 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x200; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3F12; continue; }
                pc = 0x5B3F01;
                continue;
            }
            0x5B3F01 => {
                fl_a = self.m.r32(edx) & 0x200; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(9), ((eax & 0xFF)) as u8);
                pc = 0x5B3F12;
                continue;
            }
            0x5B3F12 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x400; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3F2D; continue; }
                pc = 0x5B3F1C;
                continue;
            }
            0x5B3F1C => {
                fl_a = self.m.r32(edx) & 0x400; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0xA), ((eax & 0xFF)) as u8);
                pc = 0x5B3F2D;
                continue;
            }
            0x5B3F2D => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x800; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3F48; continue; }
                pc = 0x5B3F37;
                continue;
            }
            0x5B3F37 => {
                fl_a = self.m.r32(edx) & 0x800; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0xB), ((eax & 0xFF)) as u8);
                pc = 0x5B3F48;
                continue;
            }
            0x5B3F48 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x1000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3F63; continue; }
                pc = 0x5B3F52;
                continue;
            }
            0x5B3F52 => {
                fl_a = self.m.r32(edx) & 0x1000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0xC), ((eax & 0xFF)) as u8);
                pc = 0x5B3F63;
                continue;
            }
            0x5B3F63 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x2000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3F7E; continue; }
                pc = 0x5B3F6D;
                continue;
            }
            0x5B3F6D => {
                fl_a = self.m.r32(edx) & 0x2000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0xD), ((eax & 0xFF)) as u8);
                pc = 0x5B3F7E;
                continue;
            }
            0x5B3F7E => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x4000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3F99; continue; }
                pc = 0x5B3F88;
                continue;
            }
            0x5B3F88 => {
                fl_a = self.m.r32(edx) & 0x4000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0xE), ((eax & 0xFF)) as u8);
                pc = 0x5B3F99;
                continue;
            }
            0x5B3F99 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x8000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3FB4; continue; }
                pc = 0x5B3FA3;
                continue;
            }
            0x5B3FA3 => {
                fl_a = self.m.r32(edx) & 0x8000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0xF), ((eax & 0xFF)) as u8);
                pc = 0x5B3FB4;
                continue;
            }
            0x5B3FB4 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x10000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3FCF; continue; }
                pc = 0x5B3FBE;
                continue;
            }
            0x5B3FBE => {
                fl_a = self.m.r32(edx) & 0x10000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x10), ((eax & 0xFF)) as u8);
                pc = 0x5B3FCF;
                continue;
            }
            0x5B3FCF => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x20000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B3FEA; continue; }
                pc = 0x5B3FD9;
                continue;
            }
            0x5B3FD9 => {
                fl_a = self.m.r32(edx) & 0x20000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x11), ((eax & 0xFF)) as u8);
                pc = 0x5B3FEA;
                continue;
            }
            0x5B3FEA => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x40000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B4005; continue; }
                pc = 0x5B3FF4;
                continue;
            }
            0x5B3FF4 => {
                fl_a = self.m.r32(edx) & 0x40000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x12), ((eax & 0xFF)) as u8);
                pc = 0x5B4005;
                continue;
            }
            0x5B4005 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x80000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B4020; continue; }
                pc = 0x5B400F;
                continue;
            }
            0x5B400F => {
                fl_a = self.m.r32(edx) & 0x80000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x13), ((eax & 0xFF)) as u8);
                pc = 0x5B4020;
                continue;
            }
            0x5B4020 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x100000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B403B; continue; }
                pc = 0x5B402A;
                continue;
            }
            0x5B402A => {
                fl_a = self.m.r32(edx) & 0x100000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x14), ((eax & 0xFF)) as u8);
                pc = 0x5B403B;
                continue;
            }
            0x5B403B => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x200000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B4056; continue; }
                pc = 0x5B4045;
                continue;
            }
            0x5B4045 => {
                fl_a = self.m.r32(edx) & 0x200000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x15), ((eax & 0xFF)) as u8);
                pc = 0x5B4056;
                continue;
            }
            0x5B4056 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x400000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B4071; continue; }
                pc = 0x5B4060;
                continue;
            }
            0x5B4060 => {
                fl_a = self.m.r32(edx) & 0x400000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x16), ((eax & 0xFF)) as u8);
                pc = 0x5B4071;
                continue;
            }
            0x5B4071 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x800000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B408C; continue; }
                pc = 0x5B407B;
                continue;
            }
            0x5B407B => {
                fl_a = self.m.r32(edx) & 0x800000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x17), ((eax & 0xFF)) as u8);
                pc = 0x5B408C;
                continue;
            }
            0x5B408C => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x1000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B40A7; continue; }
                pc = 0x5B4096;
                continue;
            }
            0x5B4096 => {
                fl_a = self.m.r32(edx) & 0x1000000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x18), ((eax & 0xFF)) as u8);
                pc = 0x5B40A7;
                continue;
            }
            0x5B40A7 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x2000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B40C2; continue; }
                pc = 0x5B40B1;
                continue;
            }
            0x5B40B1 => {
                fl_a = self.m.r32(edx) & 0x2000000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x19), ((eax & 0xFF)) as u8);
                pc = 0x5B40C2;
                continue;
            }
            0x5B40C2 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x4000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B40DD; continue; }
                pc = 0x5B40CC;
                continue;
            }
            0x5B40CC => {
                fl_a = self.m.r32(edx) & 0x4000000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x1A), ((eax & 0xFF)) as u8);
                pc = 0x5B40DD;
                continue;
            }
            0x5B40DD => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x8000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B40F8; continue; }
                pc = 0x5B40E7;
                continue;
            }
            0x5B40E7 => {
                fl_a = self.m.r32(edx) & 0x8000000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x1B), ((eax & 0xFF)) as u8);
                pc = 0x5B40F8;
                continue;
            }
            0x5B40F8 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x10000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B4113; continue; }
                pc = 0x5B4102;
                continue;
            }
            0x5B4102 => {
                fl_a = self.m.r32(edx) & 0x10000000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x1C), ((eax & 0xFF)) as u8);
                pc = 0x5B4113;
                continue;
            }
            0x5B4113 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x20000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B412E; continue; }
                pc = 0x5B411D;
                continue;
            }
            0x5B411D => {
                fl_a = self.m.r32(edx) & 0x20000000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x1D), ((eax & 0xFF)) as u8);
                pc = 0x5B412E;
                continue;
            }
            0x5B412E => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x40000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B4149; continue; }
                pc = 0x5B4138;
                continue;
            }
            0x5B4138 => {
                fl_a = self.m.r32(edx) & 0x40000000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x1E), ((eax & 0xFF)) as u8);
                pc = 0x5B4149;
                continue;
            }
            0x5B4149 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x80000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B4164; continue; }
                pc = 0x5B4153;
                continue;
            }
            0x5B4153 => {
                fl_a = self.m.r32(edx) & 0x80000000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x1F), ((eax & 0xFF)) as u8);
                pc = 0x5B4164;
                continue;
            }
            0x5B4164 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = ((0x20) & 0xFF);
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_sub(0x20)) & 0xFF);
                pc = 0x5B4169;
                continue;
            }
            0x5B4169 => {
                let addo = ((0x20) & 0xFF);
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(0x20)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = addo;
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                let addo = 0x20;
                esi = esi.wrapping_add(0x20);
                fl_a = esi; fl_b = addo;
                let addo = 4;
                ebp = ebp.wrapping_add(4);
                fl_a = ebp; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                eax = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5B3DFD; continue; }
                pc = 0x5B4180;
                continue;
            }
            0x5B4180 => {
                edi = self.m.r32(esp.wrapping_add(0x24));
                esi = self.m.r32(esp.wrapping_add(0x28));
                ebp = self.m.r32(esp.wrapping_add(0x2C));
                edx = self.m.r32(esp.wrapping_add(0x30));
                ecx = self.m.r32(esp.wrapping_add(0x34));
                ebx = self.m.r32(esp.wrapping_add(0x38));
                eax = self.m.r32(esp.wrapping_add(0x40));
                pc = 0x5B419C;
                continue;
            }
            0x5B419C => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = self.m.r32(edi); fl_b = 0;
                if fl_a == fl_b { pc = 0x5B450F; continue; }
                pc = 0x5B41A6;
                continue;
            }
            0x5B41A6 => {
                fl_a = self.m.r32(edi) & 1; fl_b = 0;
                if fl_a == 0 { pc = 0x5B41BE; continue; }
                pc = 0x5B41AE;
                continue;
            }
            0x5B41AE => {
                fl_a = self.m.r32(edx) & 1; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi, ((eax & 0xFF)) as u8);
                pc = 0x5B41BE;
                continue;
            }
            0x5B41BE => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 2; fl_b = 0;
                if fl_a == 0 { pc = 0x5B41D9; continue; }
                pc = 0x5B41C8;
                continue;
            }
            0x5B41C8 => {
                fl_a = self.m.r32(edx) & 2; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(1), ((eax & 0xFF)) as u8);
                pc = 0x5B41D9;
                continue;
            }
            0x5B41D9 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 4; fl_b = 0;
                if fl_a == 0 { pc = 0x5B41F4; continue; }
                pc = 0x5B41E3;
                continue;
            }
            0x5B41E3 => {
                fl_a = self.m.r32(edx) & 4; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(2), ((eax & 0xFF)) as u8);
                pc = 0x5B41F4;
                continue;
            }
            0x5B41F4 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 8; fl_b = 0;
                if fl_a == 0 { pc = 0x5B420F; continue; }
                pc = 0x5B41FE;
                continue;
            }
            0x5B41FE => {
                fl_a = self.m.r32(edx) & 8; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(3), ((eax & 0xFF)) as u8);
                pc = 0x5B420F;
                continue;
            }
            0x5B420F => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x10; fl_b = 0;
                if fl_a == 0 { pc = 0x5B422A; continue; }
                pc = 0x5B4219;
                continue;
            }
            0x5B4219 => {
                fl_a = self.m.r32(edx) & 0x10; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(4), ((eax & 0xFF)) as u8);
                pc = 0x5B422A;
                continue;
            }
            0x5B422A => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x20; fl_b = 0;
                if fl_a == 0 { pc = 0x5B4245; continue; }
                pc = 0x5B4234;
                continue;
            }
            0x5B4234 => {
                fl_a = self.m.r32(edx) & 0x20; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(5), ((eax & 0xFF)) as u8);
                pc = 0x5B4245;
                continue;
            }
            0x5B4245 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x40; fl_b = 0;
                if fl_a == 0 { pc = 0x5B4260; continue; }
                pc = 0x5B424F;
                continue;
            }
            0x5B424F => {
                fl_a = self.m.r32(edx) & 0x40; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(6), ((eax & 0xFF)) as u8);
                pc = 0x5B4260;
                continue;
            }
            0x5B4260 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x80; fl_b = 0;
                if fl_a == 0 { pc = 0x5B427B; continue; }
                pc = 0x5B426A;
                continue;
            }
            0x5B426A => {
                fl_a = self.m.r32(edx) & 0x80; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(7), ((eax & 0xFF)) as u8);
                pc = 0x5B427B;
                continue;
            }
            0x5B427B => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x100; fl_b = 0;
                if fl_a == 0 { pc = 0x5B4296; continue; }
                pc = 0x5B4285;
                continue;
            }
            0x5B4285 => {
                fl_a = self.m.r32(edx) & 0x100; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(8), ((eax & 0xFF)) as u8);
                pc = 0x5B4296;
                continue;
            }
            0x5B4296 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x200; fl_b = 0;
                if fl_a == 0 { pc = 0x5B42B1; continue; }
                pc = 0x5B42A0;
                continue;
            }
            0x5B42A0 => {
                fl_a = self.m.r32(edx) & 0x200; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(9), ((eax & 0xFF)) as u8);
                pc = 0x5B42B1;
                continue;
            }
            0x5B42B1 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x400; fl_b = 0;
                if fl_a == 0 { pc = 0x5B42CC; continue; }
                pc = 0x5B42BB;
                continue;
            }
            0x5B42BB => {
                fl_a = self.m.r32(edx) & 0x400; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0xA), ((eax & 0xFF)) as u8);
                pc = 0x5B42CC;
                continue;
            }
            0x5B42CC => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x800; fl_b = 0;
                if fl_a == 0 { pc = 0x5B42E7; continue; }
                pc = 0x5B42D6;
                continue;
            }
            0x5B42D6 => {
                fl_a = self.m.r32(edx) & 0x800; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0xB), ((eax & 0xFF)) as u8);
                pc = 0x5B42E7;
                continue;
            }
            0x5B42E7 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x1000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B4302; continue; }
                pc = 0x5B42F1;
                continue;
            }
            0x5B42F1 => {
                fl_a = self.m.r32(edx) & 0x1000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0xC), ((eax & 0xFF)) as u8);
                pc = 0x5B4302;
                continue;
            }
            0x5B4302 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x2000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B431D; continue; }
                pc = 0x5B430C;
                continue;
            }
            0x5B430C => {
                fl_a = self.m.r32(edx) & 0x2000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0xD), ((eax & 0xFF)) as u8);
                pc = 0x5B431D;
                continue;
            }
            0x5B431D => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x4000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B4338; continue; }
                pc = 0x5B4327;
                continue;
            }
            0x5B4327 => {
                fl_a = self.m.r32(edx) & 0x4000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0xE), ((eax & 0xFF)) as u8);
                pc = 0x5B4338;
                continue;
            }
            0x5B4338 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x8000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B4353; continue; }
                pc = 0x5B4342;
                continue;
            }
            0x5B4342 => {
                fl_a = self.m.r32(edx) & 0x8000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0xF), ((eax & 0xFF)) as u8);
                pc = 0x5B4353;
                continue;
            }
            0x5B4353 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x10000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B436E; continue; }
                pc = 0x5B435D;
                continue;
            }
            0x5B435D => {
                fl_a = self.m.r32(edx) & 0x10000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x10), ((eax & 0xFF)) as u8);
                pc = 0x5B436E;
                continue;
            }
            0x5B436E => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x20000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B4389; continue; }
                pc = 0x5B4378;
                continue;
            }
            0x5B4378 => {
                fl_a = self.m.r32(edx) & 0x20000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x11), ((eax & 0xFF)) as u8);
                pc = 0x5B4389;
                continue;
            }
            0x5B4389 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x40000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B43A4; continue; }
                pc = 0x5B4393;
                continue;
            }
            0x5B4393 => {
                fl_a = self.m.r32(edx) & 0x40000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x12), ((eax & 0xFF)) as u8);
                pc = 0x5B43A4;
                continue;
            }
            0x5B43A4 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x80000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B43BF; continue; }
                pc = 0x5B43AE;
                continue;
            }
            0x5B43AE => {
                fl_a = self.m.r32(edx) & 0x80000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x13), ((eax & 0xFF)) as u8);
                pc = 0x5B43BF;
                continue;
            }
            0x5B43BF => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x100000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B43DA; continue; }
                pc = 0x5B43C9;
                continue;
            }
            0x5B43C9 => {
                fl_a = self.m.r32(edx) & 0x100000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x14), ((eax & 0xFF)) as u8);
                pc = 0x5B43DA;
                continue;
            }
            0x5B43DA => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x200000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B43F5; continue; }
                pc = 0x5B43E4;
                continue;
            }
            0x5B43E4 => {
                fl_a = self.m.r32(edx) & 0x200000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x15), ((eax & 0xFF)) as u8);
                pc = 0x5B43F5;
                continue;
            }
            0x5B43F5 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x400000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B4410; continue; }
                pc = 0x5B43FF;
                continue;
            }
            0x5B43FF => {
                fl_a = self.m.r32(edx) & 0x400000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x16), ((eax & 0xFF)) as u8);
                pc = 0x5B4410;
                continue;
            }
            0x5B4410 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x800000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B442B; continue; }
                pc = 0x5B441A;
                continue;
            }
            0x5B441A => {
                fl_a = self.m.r32(edx) & 0x800000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x17), ((eax & 0xFF)) as u8);
                pc = 0x5B442B;
                continue;
            }
            0x5B442B => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x1000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B4446; continue; }
                pc = 0x5B4435;
                continue;
            }
            0x5B4435 => {
                fl_a = self.m.r32(edx) & 0x1000000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x18), ((eax & 0xFF)) as u8);
                pc = 0x5B4446;
                continue;
            }
            0x5B4446 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x2000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B4461; continue; }
                pc = 0x5B4450;
                continue;
            }
            0x5B4450 => {
                fl_a = self.m.r32(edx) & 0x2000000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x19), ((eax & 0xFF)) as u8);
                pc = 0x5B4461;
                continue;
            }
            0x5B4461 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x4000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B447C; continue; }
                pc = 0x5B446B;
                continue;
            }
            0x5B446B => {
                fl_a = self.m.r32(edx) & 0x4000000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x1A), ((eax & 0xFF)) as u8);
                pc = 0x5B447C;
                continue;
            }
            0x5B447C => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x8000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B4497; continue; }
                pc = 0x5B4486;
                continue;
            }
            0x5B4486 => {
                fl_a = self.m.r32(edx) & 0x8000000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x1B), ((eax & 0xFF)) as u8);
                pc = 0x5B4497;
                continue;
            }
            0x5B4497 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x10000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B44B2; continue; }
                pc = 0x5B44A1;
                continue;
            }
            0x5B44A1 => {
                fl_a = self.m.r32(edx) & 0x10000000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x1C), ((eax & 0xFF)) as u8);
                pc = 0x5B44B2;
                continue;
            }
            0x5B44B2 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x20000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B44CD; continue; }
                pc = 0x5B44BC;
                continue;
            }
            0x5B44BC => {
                fl_a = self.m.r32(edx) & 0x20000000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x1D), ((eax & 0xFF)) as u8);
                pc = 0x5B44CD;
                continue;
            }
            0x5B44CD => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x40000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B44E8; continue; }
                pc = 0x5B44D7;
                continue;
            }
            0x5B44D7 => {
                fl_a = self.m.r32(edx) & 0x40000000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x1E), ((eax & 0xFF)) as u8);
                pc = 0x5B44E8;
                continue;
            }
            0x5B44E8 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = self.m.r32(edi) & 0x80000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5B4503; continue; }
                pc = 0x5B44F2;
                continue;
            }
            0x5B44F2 => {
                fl_a = self.m.r32(edx) & 0x80000000; fl_b = 0;
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(ebx.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x1F), ((eax & 0xFF)) as u8);
                pc = 0x5B4503;
                continue;
            }
            0x5B4503 => {
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = 0;
                eax = self.m.r32(edi);
                eax = !eax;
                { let v = (self.m.r32(ebp) & eax); self.m.w32(ebp, v); }
                fl_a = self.m.r32(ebp); fl_b = 0;
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = ((0x20) & 0xFF);
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_sub(0x20)) & 0xFF);
                pc = 0x5B450F;
                continue;
            }
            0x5B450F => {
                let addo = ((0x20) & 0xFF);
                ebx = (ebx & !0xFF) | (((ebx & 0xFF).wrapping_add(0x20)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = addo;
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                let addo = 0x20;
                esi = esi.wrapping_add(0x20);
                fl_a = esi; fl_b = addo;
                let addo = 4;
                ebp = ebp.wrapping_add(4);
                fl_a = ebp; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                eax = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5B419C; continue; }
                pc = 0x5B4526;
                continue;
            }
            0x5B4526 => {
                for k in 0..8 { let v = self.m.r32(esp); esp = esp.wrapping_add(4); match k { 0 => edi = v, 1 => esi = v, 2 => ebp = v, 4 => ebx = v, 5 => edx = v, 6 => ecx = v, 7 => eax = v, _ => {} } }
                eax = 1;
                esp = esp.wrapping_add(0x30);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

}
