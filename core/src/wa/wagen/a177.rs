//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x5dc248 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5dc248(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5DC248, 0);
        let mut pc = 0x5DC248u32;
        loop {
            match pc {
            0x5DC248 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x14;
                esp = esp.wrapping_sub(0x14);
                eax = self.m.r32(0x8C3110);
                ecx = self.m.r32(ebp.wrapping_add(8));
                eax = eax.wrapping_mul(0x14);
                let addo = self.m.r32(0x8C3114);
                eax = eax.wrapping_add(self.m.r32(0x8C3114));
                fl_a = eax; fl_b = addo;
                let addo = 0x17;
                ecx = ecx.wrapping_add(0x17);
                fl_a = ecx; fl_b = addo;
                ecx = ecx & 0xFFFFFFF0;
                fl_a = ecx; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x10), (ecx));
                fl_c = (((ecx as i32) >> (4 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (4 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = 0x20;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5DC27F; continue; }
                pc = 0x5DC274;
                continue;
            }
            0x5DC274 => {
                esi = esi | 0xFFFFFFFF;
                fl_a = esi; fl_b = 0;
                esi = (esi >> ((ecx & 0xFF) & 31));
                fl_a = esi; fl_b = 0;
                { let v = (self.m.r32(ebp.wrapping_sub(8)) | 0xFFFFFFFF); self.m.w32(ebp.wrapping_sub(8), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(8)); fl_b = 0;
                pc = 0x5DC28C;
                continue;
            }
            0x5DC27F => {
                let addo = 0xFFFFFFE0;
                ecx = ecx.wrapping_add(0xFFFFFFE0);
                fl_a = ecx; fl_b = addo;
                edx = edx | 0xFFFFFFFF;
                fl_a = edx; fl_b = 0;
                esi = 0;
                fl_a = 0; fl_b = 0;
                edx = (edx >> ((ecx & 0xFF) & 31));
                fl_a = edx; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(8), (edx));
                pc = 0x5DC28C;
                continue;
            }
            0x5DC28C => {
                ecx = self.m.r32(0x8C311C);
                ebx = ecx;
                pc = 0x5DC2A7;
                continue;
            }
            0x5DC296 => {
                edx = self.m.r32(ebx.wrapping_add(4));
                edi = self.m.r32(ebx);
                edx = edx & self.m.r32(ebp.wrapping_sub(8));
                fl_a = edx; fl_b = 0;
                edi = edi & esi;
                fl_a = edi; fl_b = 0;
                edx = edx | edi;
                fl_a = edx; fl_b = 0;
                if fl_a != 0 { pc = 0x5DC2AE; continue; }
                pc = 0x5DC2A4;
                continue;
            }
            0x5DC2A4 => {
                let addo = 0x14;
                ebx = ebx.wrapping_add(0x14);
                fl_a = ebx; fl_b = addo;
                pc = 0x5DC2A7;
                continue;
            }
            0x5DC2A7 => {
                fl_a = ebx; fl_b = eax;
                self.m.w32(ebp.wrapping_add(8), (ebx));
                if fl_a < fl_b { pc = 0x5DC296; continue; }
                pc = 0x5DC2AE;
                continue;
            }
            0x5DC2AE => {
                fl_a = ebx; fl_b = eax;
                if fl_a != fl_b { pc = 0x5DC331; continue; }
                pc = 0x5DC2B2;
                continue;
            }
            0x5DC2B2 => {
                ebx = self.m.r32(0x8C3114);
                pc = 0x5DC2CB;
                continue;
            }
            0x5DC2BA => {
                edx = self.m.r32(ebx.wrapping_add(4));
                edi = self.m.r32(ebx);
                edx = edx & self.m.r32(ebp.wrapping_sub(8));
                fl_a = edx; fl_b = 0;
                edi = edi & esi;
                fl_a = edi; fl_b = 0;
                edx = edx | edi;
                fl_a = edx; fl_b = 0;
                if fl_a != 0 { pc = 0x5DC2D2; continue; }
                pc = 0x5DC2C8;
                continue;
            }
            0x5DC2C8 => {
                let addo = 0x14;
                ebx = ebx.wrapping_add(0x14);
                fl_a = ebx; fl_b = addo;
                pc = 0x5DC2CB;
                continue;
            }
            0x5DC2CB => {
                fl_a = ebx; fl_b = ecx;
                self.m.w32(ebp.wrapping_add(8), (ebx));
                if fl_a < fl_b { pc = 0x5DC2BA; continue; }
                pc = 0x5DC2D2;
                continue;
            }
            0x5DC2D2 => {
                fl_a = ebx; fl_b = ecx;
                if fl_a != fl_b { pc = 0x5DC331; continue; }
                pc = 0x5DC2D6;
                continue;
            }
            0x5DC2D6 => {
                pc = 0x5DC2E4;
                continue;
            }
            0x5DC2D8 => {
                fl_a = self.m.r32(ebx.wrapping_add(8)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5DC2E8; continue; }
                pc = 0x5DC2DE;
                continue;
            }
            0x5DC2DE => {
                let addo = 0x14;
                ebx = ebx.wrapping_add(0x14);
                fl_a = ebx; fl_b = addo;
                self.m.w32(ebp.wrapping_add(8), (ebx));
                pc = 0x5DC2E4;
                continue;
            }
            0x5DC2E4 => {
                fl_a = ebx; fl_b = eax;
                if fl_a < fl_b { pc = 0x5DC2D8; continue; }
                pc = 0x5DC2E8;
                continue;
            }
            0x5DC2E8 => {
                fl_a = ebx; fl_b = eax;
                if fl_a != fl_b { pc = 0x5DC31D; continue; }
                pc = 0x5DC2EC;
                continue;
            }
            0x5DC2EC => {
                ebx = self.m.r32(0x8C3114);
                pc = 0x5DC2FD;
                continue;
            }
            0x5DC2F4 => {
                fl_a = self.m.r32(ebx.wrapping_add(8)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5DC304; continue; }
                pc = 0x5DC2FA;
                continue;
            }
            0x5DC2FA => {
                let addo = 0x14;
                ebx = ebx.wrapping_add(0x14);
                fl_a = ebx; fl_b = addo;
                pc = 0x5DC2FD;
                continue;
            }
            0x5DC2FD => {
                fl_a = ebx; fl_b = ecx;
                self.m.w32(ebp.wrapping_add(8), (ebx));
                if fl_a < fl_b { pc = 0x5DC2F4; continue; }
                pc = 0x5DC304;
                continue;
            }
            0x5DC304 => {
                fl_a = ebx; fl_b = ecx;
                if fl_a != fl_b { pc = 0x5DC31D; continue; }
                pc = 0x5DC308;
                continue;
            }
            0x5DC308 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DC30D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dbdb3(&mut r) { self.gen_bt.push(0x5DC30D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DC248, 0x5DC30D);
                ebx = eax;
                fl_a = ebx & ebx; fl_b = 0;
                self.m.w32(ebp.wrapping_add(8), (ebx));
                if fl_a != 0 { pc = 0x5DC31D; continue; }
                pc = 0x5DC316;
                continue;
            }
            0x5DC316 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DC526;
                continue;
            }
            0x5DC31D => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DC323);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dbe63(&mut r) { self.gen_bt.push(0x5DC323); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DC248, 0x5DC323);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(ebx.wrapping_add(0x10));
                self.m.w32(ecx, (eax));
                eax = self.m.r32(ebx.wrapping_add(0x10));
                fl_a = self.m.r32(eax); fl_b = 0xFFFFFFFF;
                if fl_a == fl_b { pc = 0x5DC316; continue; }
                pc = 0x5DC331;
                continue;
            }
            0x5DC331 => {
                self.m.w32(0x8C311C, (ebx));
                eax = self.m.r32(ebx.wrapping_add(0x10));
                edx = self.m.r32(eax);
                fl_a = edx; fl_b = 0xFFFFFFFF;
                self.m.w32(ebp.wrapping_sub(4), (edx));
                if fl_a == fl_b { pc = 0x5DC358; continue; }
                pc = 0x5DC344;
                continue;
            }
            0x5DC344 => {
                ecx = self.m.r32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0xC4));
                edi = self.m.r32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x44));
                ecx = ecx & self.m.r32(ebp.wrapping_sub(8));
                fl_a = ecx; fl_b = 0;
                edi = edi & esi;
                fl_a = edi; fl_b = 0;
                ecx = ecx | edi;
                fl_a = ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5DC381; continue; }
                pc = 0x5DC358;
                continue;
            }
            0x5DC358 => {
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                edx = self.m.r32(eax.wrapping_add(0xC4));
                ecx = eax.wrapping_add(0x44);
                pc = 0x5DC365;
                continue;
            }
            0x5DC365 => {
                edi = self.m.r32(ecx);
                edx = edx & self.m.r32(ebp.wrapping_sub(8));
                fl_a = edx; fl_b = 0;
                edi = edi & esi;
                fl_a = edi; fl_b = 0;
                edx = edx | edi;
                fl_a = edx; fl_b = 0;
                if fl_a != 0 { pc = 0x5DC37E; continue; }
                pc = 0x5DC370;
                continue;
            }
            0x5DC370 => {
                { let v = (self.m.r32(ebp.wrapping_sub(4)).wrapping_add(1)); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                edx = self.m.r32(ecx.wrapping_add(0x84));
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                pc = 0x5DC365;
                continue;
            }
            0x5DC37E => {
                edx = self.m.r32(ebp.wrapping_sub(4));
                pc = 0x5DC381;
                continue;
            }
            0x5DC381 => {
                ecx = edx;
                ecx = ecx.wrapping_mul(0x204);
                ecx = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x144);
                self.m.w32(ebp.wrapping_sub(0xC), (ecx));
                ecx = self.m.r32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x44));
                edi = 0;
                fl_a = 0; fl_b = 0;
                ecx = ecx & esi;
                fl_a = ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5DC3AF; continue; }
                pc = 0x5DC39D;
                continue;
            }
            0x5DC39D => {
                ecx = self.m.r32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0xC4));
                ecx = ecx & self.m.r32(ebp.wrapping_sub(8));
                fl_a = ecx; fl_b = 0;
                { let v = 0x20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5DC3AF;
                continue;
            }
            0x5DC3AC => {
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = 0;
                pc = 0x5DC3AF;
                continue;
            }
            0x5DC3AF => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x5DC3AC; continue; }
                pc = 0x5DC3B3;
                continue;
            }
            0x5DC3B3 => {
                ecx = self.m.r32(ebp.wrapping_sub(0xC));
                edx = self.m.r32(ecx.wrapping_add(edi.wrapping_mul(8)).wrapping_add(4));
                ecx = self.m.r32(edx);
                fl_a = ecx; fl_b = self.m.r32(ebp.wrapping_sub(0x10));
                ecx = ecx.wrapping_sub(self.m.r32(ebp.wrapping_sub(0x10)));
                esi = ecx;
                fl_c = (((esi as i32) >> (4 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (4 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                esi = esi.wrapping_sub(1);
                fl_a = esi; fl_b = 0;
                fl_a = esi; fl_b = 0x3F;
                self.m.w32(ebp.wrapping_sub(8), (ecx));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5DC3D0; continue; }
                pc = 0x5DC3CD;
                continue;
            }
            0x5DC3CD => {
                { let v = 0x3F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5DC3D0;
                continue;
            }
            0x5DC3D0 => {
                fl_a = esi; fl_b = edi;
                if fl_a == fl_b { pc = 0x5DC4D9; continue; }
                pc = 0x5DC3D8;
                continue;
            }
            0x5DC3D8 => {
                ecx = self.m.r32(edx.wrapping_add(4));
                fl_a = ecx; fl_b = self.m.r32(edx.wrapping_add(8));
                if fl_a != fl_b { pc = 0x5DC43C; continue; }
                pc = 0x5DC3E0;
                continue;
            }
            0x5DC3E0 => {
                fl_a = edi; fl_b = 0x20;
                ebx = 0x80000000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5DC410; continue; }
                pc = 0x5DC3EA;
                continue;
            }
            0x5DC3EA => {
                ecx = edi;
                ebx = (ebx >> ((ecx & 0xFF) & 31));
                fl_a = ebx; fl_b = 0;
                ecx = self.m.r32(ebp.wrapping_sub(4));
                edi = eax.wrapping_add(edi.wrapping_mul(1)).wrapping_add(4);
                ebx = !ebx;
                self.m.w32(ebp.wrapping_sub(0x14), (ebx));
                ebx = ebx & self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x44));
                fl_a = ebx; fl_b = 0;
                self.m.w32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x44), (ebx));
                { let v = ((self.m.r8(edi) as u32).wrapping_sub(1)) as u8; self.m.w8(edi, v); }
                fl_a = (((self.m.r8(edi) as u32)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5DC439; continue; }
                pc = 0x5DC406;
                continue;
            }
            0x5DC406 => {
                ecx = self.m.r32(ebp.wrapping_sub(0x14));
                ebx = self.m.r32(ebp.wrapping_add(8));
                { let v = (self.m.r32(ebx) & ecx); self.m.w32(ebx, v); }
                fl_a = self.m.r32(ebx); fl_b = 0;
                pc = 0x5DC43C;
                continue;
            }
            0x5DC410 => {
                ecx = edi.wrapping_sub(0x20);
                ebx = (ebx >> ((ecx & 0xFF) & 31));
                fl_a = ebx; fl_b = 0;
                ecx = self.m.r32(ebp.wrapping_sub(4));
                ecx = eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0xC4);
                edi = eax.wrapping_add(edi.wrapping_mul(1)).wrapping_add(4);
                ebx = !ebx;
                { let v = (self.m.r32(ecx) & ebx); self.m.w32(ecx, v); }
                fl_a = self.m.r32(ecx); fl_b = 0;
                { let v = ((self.m.r8(edi) as u32).wrapping_sub(1)) as u8; self.m.w8(edi, v); }
                fl_a = (((self.m.r8(edi) as u32)) & 0xFF); fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x14), (ebx));
                if fl_a != 0 { pc = 0x5DC439; continue; }
                pc = 0x5DC42E;
                continue;
            }
            0x5DC42E => {
                ebx = self.m.r32(ebp.wrapping_add(8));
                ecx = self.m.r32(ebp.wrapping_sub(0x14));
                { let v = (self.m.r32(ebx.wrapping_add(4)) & ecx); self.m.w32(ebx.wrapping_add(4), v); }
                fl_a = self.m.r32(ebx.wrapping_add(4)); fl_b = 0;
                pc = 0x5DC43C;
                continue;
            }
            0x5DC439 => {
                ebx = self.m.r32(ebp.wrapping_add(8));
                pc = 0x5DC43C;
                continue;
            }
            0x5DC43C => {
                fl_a = self.m.r32(ebp.wrapping_sub(8)); fl_b = 0;
                ecx = self.m.r32(edx.wrapping_add(8));
                edi = self.m.r32(edx.wrapping_add(4));
                self.m.w32(ecx.wrapping_add(4), (edi));
                ecx = self.m.r32(edx.wrapping_add(4));
                edi = self.m.r32(edx.wrapping_add(8));
                self.m.w32(ecx.wrapping_add(8), (edi));
                if fl_a == fl_b { pc = 0x5DC4E5; continue; }
                pc = 0x5DC458;
                continue;
            }
            0x5DC458 => {
                ecx = self.m.r32(ebp.wrapping_sub(0xC));
                ecx = ecx.wrapping_add(esi.wrapping_mul(8));
                edi = self.m.r32(ecx.wrapping_add(4));
                self.m.w32(edx.wrapping_add(8), (ecx));
                self.m.w32(edx.wrapping_add(4), (edi));
                self.m.w32(ecx.wrapping_add(4), (edx));
                ecx = self.m.r32(edx.wrapping_add(4));
                self.m.w32(ecx.wrapping_add(8), (edx));
                ecx = self.m.r32(edx.wrapping_add(4));
                fl_a = ecx; fl_b = self.m.r32(edx.wrapping_add(8));
                if fl_a != fl_b { pc = 0x5DC4D6; continue; }
                pc = 0x5DC478;
                continue;
            }
            0x5DC478 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(esi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4)) as u32)) & 0xFF);
                self.m.w8(ebp.wrapping_add(0xB), ((ecx & 0xFF)) as u8);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = esi; fl_b = 0x20;
                self.m.w8(esi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4), ((ecx & 0xFF)) as u8);
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5DC4AD; continue; }
                pc = 0x5DC48A;
                continue;
            }
            0x5DC48A => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0xB)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x5DC49B; continue; }
                pc = 0x5DC490;
                continue;
            }
            0x5DC490 => {
                edi = 0x80000000;
                ecx = esi;
                edi = (edi >> ((ecx & 0xFF) & 31));
                fl_a = edi; fl_b = 0;
                { let v = (self.m.r32(ebx) | edi); self.m.w32(ebx, v); }
                fl_a = self.m.r32(ebx); fl_b = 0;
                pc = 0x5DC49B;
                continue;
            }
            0x5DC49B => {
                ecx = esi;
                edi = 0x80000000;
                edi = (edi >> ((ecx & 0xFF) & 31));
                fl_a = edi; fl_b = 0;
                ecx = self.m.r32(ebp.wrapping_sub(4));
                { let v = (self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x44)) | edi); self.m.w32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x44), v); }
                fl_a = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x44)); fl_b = 0;
                pc = 0x5DC4D6;
                continue;
            }
            0x5DC4AD => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0xB)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x5DC4C0; continue; }
                pc = 0x5DC4B3;
                continue;
            }
            0x5DC4B3 => {
                ecx = esi.wrapping_sub(0x20);
                edi = 0x80000000;
                edi = (edi >> ((ecx & 0xFF) & 31));
                fl_a = edi; fl_b = 0;
                { let v = (self.m.r32(ebx.wrapping_add(4)) | edi); self.m.w32(ebx.wrapping_add(4), v); }
                fl_a = self.m.r32(ebx.wrapping_add(4)); fl_b = 0;
                pc = 0x5DC4C0;
                continue;
            }
            0x5DC4C0 => {
                ecx = self.m.r32(ebp.wrapping_sub(4));
                edi = eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0xC4);
                ecx = esi.wrapping_sub(0x20);
                esi = 0x80000000;
                esi = (esi >> ((ecx & 0xFF) & 31));
                fl_a = esi; fl_b = 0;
                { let v = (self.m.r32(edi) | esi); self.m.w32(edi, v); }
                fl_a = self.m.r32(edi); fl_b = 0;
                pc = 0x5DC4D6;
                continue;
            }
            0x5DC4D6 => {
                ecx = self.m.r32(ebp.wrapping_sub(8));
                pc = 0x5DC4D9;
                continue;
            }
            0x5DC4D9 => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5DC4E8; continue; }
                pc = 0x5DC4DD;
                continue;
            }
            0x5DC4DD => {
                self.m.w32(edx, (ecx));
                self.m.w32(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(4), (ecx));
                pc = 0x5DC4E8;
                continue;
            }
            0x5DC4E5 => {
                ecx = self.m.r32(ebp.wrapping_sub(8));
                pc = 0x5DC4E8;
                continue;
            }
            0x5DC4E8 => {
                esi = self.m.r32(ebp.wrapping_sub(0x10));
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                ecx = esi.wrapping_add(1);
                self.m.w32(edx, (ecx));
                self.m.w32(edx.wrapping_add(esi.wrapping_mul(1)).wrapping_sub(4), (ecx));
                esi = self.m.r32(ebp.wrapping_sub(0xC));
                ecx = self.m.r32(esi);
                fl_a = ecx & ecx; fl_b = 0;
                edi = ecx.wrapping_add(1);
                self.m.w32(esi, (edi));
                if fl_a != 0 { pc = 0x5DC51E; continue; }
                pc = 0x5DC504;
                continue;
            }
            0x5DC504 => {
                fl_a = ebx; fl_b = self.m.r32(0x6B219C);
                if fl_a != fl_b { pc = 0x5DC51E; continue; }
                pc = 0x5DC50C;
                continue;
            }
            0x5DC50C => {
                ecx = self.m.r32(ebp.wrapping_sub(4));
                fl_a = ecx; fl_b = self.m.r32(0x8C3124);
                if fl_a != fl_b { pc = 0x5DC51E; continue; }
                pc = 0x5DC517;
                continue;
            }
            0x5DC517 => {
                { let v = (self.m.r32(0x6B219C) & 0); self.m.w32(0x6B219C, v); }
                fl_a = self.m.r32(0x6B219C); fl_b = 0;
                pc = 0x5DC51E;
                continue;
            }
            0x5DC51E => {
                ecx = self.m.r32(ebp.wrapping_sub(4));
                self.m.w32(eax, (ecx));
                eax = edx.wrapping_add(4);
                pc = 0x5DC526;
                continue;
            }
            0x5DC526 => {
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

    /// WA 0x5dc895 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5dc895(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5DC895, 0);
        let mut pc = 0x5DC895u32;
        loop {
            match pc {
            0x5DC895 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0;
                fl_a = 0; fl_b = 0;
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DC8A1;
                continue;
            }
            0x5DC8A1 => {
                fl_a = ebx; fl_b = self.m.r32(edi.wrapping_mul(8).wrapping_add(0x696470));
                if fl_a == fl_b { pc = 0x5DC8B0; continue; }
                pc = 0x5DC8AA;
                continue;
            }
            0x5DC8AA => {
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = 0;
                fl_a = edi; fl_b = 0x17;
                if fl_a < fl_b { pc = 0x5DC8A1; continue; }
                pc = 0x5DC8B0;
                continue;
            }
            0x5DC8B0 => {
                fl_a = edi; fl_b = 0x17;
                if fl_a >= fl_b { pc = 0x5DCA30; continue; }
                pc = 0x5DC8B9;
                continue;
            }
            0x5DC8B9 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DC8C1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ea763(&mut r) { self.gen_bt.push(0x5DC8C1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DC895, 0x5DC8C1);
                fl_a = eax; fl_b = 1;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == fl_b { pc = 0x5DC9FC; continue; }
                pc = 0x5DC8CB;
                continue;
            }
            0x5DC8CB => {
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DC8D2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ea763(&mut r) { self.gen_bt.push(0x5DC8D2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DC895, 0x5DC8D2);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a != 0 { pc = 0x5DC8E4; continue; }
                pc = 0x5DC8D7;
                continue;
            }
            0x5DC8D7 => {
                fl_a = self.m.r32(0x6962F4); fl_b = 1;
                if fl_a == fl_b { pc = 0x5DC9FC; continue; }
                pc = 0x5DC8E4;
                continue;
            }
            0x5DC8E4 => {
                fl_a = ebx; fl_b = 0xFC;
                if fl_a == fl_b { pc = 0x5DCA2F; continue; }
                pc = 0x5DC8F0;
                continue;
            }
            0x5DC8F0 => {
                { let v = 0x61F2F8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0x314;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = 0x6B21A0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DC906);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d147c(&mut r) { self.gen_bt.push(0x5DC906); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DC895, 0x5DC906);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DC91A; continue; }
                pc = 0x5DC90D;
                continue;
            }
            0x5DC90D => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DC917);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1032(&mut r) { self.gen_bt.push(0x5DC917); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DC895, 0x5DC917);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                pc = 0x5DC91A;
                continue;
            }
            0x5DC91A => {
                { let v = 0x104; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0x6B21B9;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(0x6B22BD, (0) as u8);
                let tgt = self.m.r32(0x61A390);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DC934);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DC934); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DC895, 0x5DC934);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5DC95E; continue; }
                pc = 0x5DC938;
                continue;
            }
            0x5DC938 => {
                { let v = 0x61F2E0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x2FB; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DC948);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d147c(&mut r) { self.gen_bt.push(0x5DC948); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DC895, 0x5DC948);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DC95E; continue; }
                pc = 0x5DC94F;
                continue;
            }
            0x5DC94F => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DC95B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1032(&mut r) { self.gen_bt.push(0x5DC95B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DC895, 0x5DC95B);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                pc = 0x5DC95E;
                continue;
            }
            0x5DC95E => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DC964);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9670(&mut r) { self.gen_bt.push(0x5DC964); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DC895, 0x5DC964);
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x3C;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a <= fl_b { pc = 0x5DC9A3; continue; }
                pc = 0x5DC96B;
                continue;
            }
            0x5DC96B => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DC971);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9670(&mut r) { self.gen_bt.push(0x5DC971); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DC895, 0x5DC971);
                fl_a = esi; fl_b = 0x3B;
                esi = esi.wrapping_sub(0x3B);
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x6B24B4;
                { let v = 0x64549C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DC98B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d224a(&mut r) { self.gen_bt.push(0x5DC98B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DC895, 0x5DC98B);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DC9A3; continue; }
                pc = 0x5DC992;
                continue;
            }
            0x5DC992 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DC99E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1032(&mut r) { self.gen_bt.push(0x5DC99E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DC895, 0x5DC99E);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                pc = 0x5DC9A5;
                continue;
            }
            0x5DC9A3 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DC9A5;
                continue;
            }
            0x5DC9A5 => {
                { let v = 0x6520C0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DC9B1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d486e(&mut r) { self.gen_bt.push(0x5DC9B1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DC895, 0x5DC9B1);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DC9C5; continue; }
                pc = 0x5DC9B8;
                continue;
            }
            0x5DC9B8 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DC9C2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1032(&mut r) { self.gen_bt.push(0x5DC9C2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DC895, 0x5DC9C2);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                pc = 0x5DC9C5;
                continue;
            }
            0x5DC9C5 => {
                { let v = self.m.r32(edi.wrapping_mul(8).wrapping_add(0x696474)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DC9D3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d486e(&mut r) { self.gen_bt.push(0x5DC9D3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DC895, 0x5DC9D3);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DC9E7; continue; }
                pc = 0x5DC9DA;
                continue;
            }
            0x5DC9DA => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DC9E4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1032(&mut r) { self.gen_bt.push(0x5DC9E4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DC895, 0x5DC9E4);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                pc = 0x5DC9E7;
                continue;
            }
            0x5DC9E7 => {
                { let v = 0x12010; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x61F2B8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DC9F7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ea5a6(&mut r) { self.gen_bt.push(0x5DC9F7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DC895, 0x5DC9F7);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x5DCA2F;
                continue;
            }
            0x5DC9FC => {
                { let v = 0xFFFFFFF4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A310);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DCA04);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DCA04); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DC895, 0x5DCA04);
                ebp = eax;
                fl_a = ebp; fl_b = esi;
                if fl_a == fl_b { pc = 0x5DCA2F; continue; }
                pc = 0x5DCA0A;
                continue;
            }
            0x5DCA0A => {
                fl_a = ebp; fl_b = 0xFFFFFFFF;
                if fl_a == fl_b { pc = 0x5DCA2F; continue; }
                pc = 0x5DCA0F;
                continue;
            }
            0x5DCA0F => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x14);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = edi.wrapping_mul(8).wrapping_add(0x696474);
                { let v = self.m.r32(esi); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DCA24);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9670(&mut r) { self.gen_bt.push(0x5DCA24); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DC895, 0x5DCA24);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A374);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DCA2F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DCA2F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DC895, 0x5DCA2F);
                pc = 0x5DCA2F;
                continue;
            }
            0x5DCA2F => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5DCA30;
                continue;
            }
            0x5DCA30 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x5dca35 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5dca35(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5DCA35, 0);
        let mut pc = 0x5DCA35u32;
        loop {
            match pc {
            0x5DCA35 => {
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DCA3C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ea763(&mut r) { self.gen_bt.push(0x5DCA3C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DCA35, 0x5DCA3C);
                fl_a = eax; fl_b = 1;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == fl_b { pc = 0x5DCA57; continue; }
                pc = 0x5DCA42;
                continue;
            }
            0x5DCA42 => {
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DCA49);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ea763(&mut r) { self.gen_bt.push(0x5DCA49); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DCA35, 0x5DCA49);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a != 0 { pc = 0x5DCA6D; continue; }
                pc = 0x5DCA4E;
                continue;
            }
            0x5DCA4E => {
                fl_a = self.m.r32(0x6962F4); fl_b = 1;
                if fl_a != fl_b { pc = 0x5DCA6D; continue; }
                pc = 0x5DCA57;
                continue;
            }
            0x5DCA57 => {
                { let v = 0xFC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DCA61);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc895(&mut r) { self.gen_bt.push(0x5DCA61); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DCA35, 0x5DCA61);
                { let v = 0xFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DCA6B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc895(&mut r) { self.gen_bt.push(0x5DCA6B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DCA35, 0x5DCA6B);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5DCA6D;
                continue;
            }
            0x5DCA6D => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5dca76 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5dca76(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5DCA76, 0);
        let mut pc = 0x5DCA76u32;
        loop {
            match pc {
            0x5DCA76 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0;
                fl_a = 0; fl_b = 0;
                eax = ebp.wrapping_sub(4);
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                ebx = 0;
                fl_a = 0; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(8), (esi));
                self.m.w32(ebp.wrapping_sub(4), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DCA91);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d23dd(&mut r) { self.gen_bt.push(0x5DCA91); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DCA76, 0x5DCA91);
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 5;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5DCA9C; continue; }
                pc = 0x5DCA98;
                continue;
            }
            0x5DCA98 => {
                eax = esi;
                pc = 0x5DCADE;
                continue;
            }
            0x5DCA9C => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A2E0);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DCAA4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DCAA4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DCA76, 0x5DCAA4);
                esi = self.m.r32(eax.wrapping_add(0x3C));
                let addo = eax;
                esi = esi.wrapping_add(eax);
                fl_a = esi; fl_b = addo;
                fl_a = (((self.m.r16(esi.wrapping_add(6)) as u32)) & 0xFFFF); fl_b = (((ebx & 0xFFFF)) & 0xFFFF);
                eax = (self.m.r16(esi.wrapping_add(0x14)) as u32);
                edi = eax.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x18);
                if fl_a <= fl_b { pc = 0x5DCADA; continue; }
                pc = 0x5DCAB7;
                continue;
            }
            0x5DCAB7 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x61F314; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DCAC2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ddbf0(&mut r) { self.gen_bt.push(0x5DCAC2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DCA76, 0x5DCAC2);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x5DCAD6; continue; }
                pc = 0x5DCAC8;
                continue;
            }
            0x5DCAC8 => {
                eax = (self.m.r16(esi.wrapping_add(6)) as u32);
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = 0;
                let addo = 0x28;
                edi = edi.wrapping_add(0x28);
                fl_a = edi; fl_b = addo;
                fl_a = ebx; fl_b = eax;
                if fl_a < fl_b { pc = 0x5DCAB7; continue; }
                pc = 0x5DCAD4;
                continue;
            }
            0x5DCAD4 => {
                pc = 0x5DCADA;
                continue;
            }
            0x5DCAD6 => {
                { let v = (self.m.r32(ebp.wrapping_sub(8)) & 0); self.m.w32(ebp.wrapping_sub(8), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(8)); fl_b = 0;
                pc = 0x5DCADA;
                continue;
            }
            0x5DCADA => {
                eax = self.m.r32(ebp.wrapping_sub(8));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5DCADE;
                continue;
            }
            0x5DCADE => {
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

    /// WA 0x5dcae2 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5dcae2(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5DCAE2, 0);
        let mut pc = 0x5DCAE2u32;
        loop {
            match pc {
            0x5DCAE2 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(0x69652C); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(0x61A1D0);
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DCAF1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DCAF1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DCAE2, 0x5DCAF1);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DCB16; continue; }
                pc = 0x5DCAF5;
                continue;
            }
            0x5DCAF5 => {
                eax = self.m.r32(0x696528);
                fl_a = eax; fl_b = 0xFFFFFFFF;
                if fl_a == fl_b { pc = 0x5DCB16; continue; }
                pc = 0x5DCAFF;
                continue;
            }
            0x5DCAFF => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(0x69652C); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DCB08);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DCB08); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DCAE2, 0x5DCB08);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DCB0A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DCB0A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DCAE2, 0x5DCB0A);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DCB16; continue; }
                pc = 0x5DCB0E;
                continue;
            }
            0x5DCB0E => {
                eax = self.m.r32(eax.wrapping_add(0x1F8));
                pc = 0x5DCB3C;
                continue;
            }
            0x5DCB16 => {
                { let v = 0x61F32C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A2E0);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DCB21);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DCB21); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DCAE2, 0x5DCB21);
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5DCB4A; continue; }
                pc = 0x5DCB27;
                continue;
            }
            0x5DCB27 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DCB2C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dca76(&mut r) { self.gen_bt.push(0x5DCB2C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DCAE2, 0x5DCB2C);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DCB4A; continue; }
                pc = 0x5DCB30;
                continue;
            }
            0x5DCB30 => {
                { let v = 0x61F31C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A2E4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DCB3C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DCB3C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DCAE2, 0x5DCB3C);
                pc = 0x5DCB3C;
                continue;
            }
            0x5DCB3C => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DCB4A; continue; }
                pc = 0x5DCB40;
                continue;
            }
            0x5DCB40 => {
                { let v = self.m.r32(esp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DCB46);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DCB46); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DCAE2, 0x5DCB46);
                self.m.w32(esp.wrapping_add(8), (eax));
                pc = 0x5DCB4A;
                continue;
            }
            0x5DCB4A => {
                eax = self.m.r32(esp.wrapping_add(8));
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

    /// WA 0x5dcb50 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5dcb50(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5DCB50, 0);
        let mut pc = 0x5DCB50u32;
        loop {
            match pc {
            0x5DCB50 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DCB57);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcae2(&mut r) { self.gen_bt.push(0x5DCB57); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DCB50, 0x5DCB57);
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

    /// WA 0x5dcb59 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5dcb59(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5DCB59, 0);
        let mut pc = 0x5DCB59u32;
        loop {
            match pc {
            0x5DCB59 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(0x69652C); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(0x61A1D0);
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DCB68);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DCB68); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DCB59, 0x5DCB68);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DCB8D; continue; }
                pc = 0x5DCB6C;
                continue;
            }
            0x5DCB6C => {
                eax = self.m.r32(0x696528);
                fl_a = eax; fl_b = 0xFFFFFFFF;
                if fl_a == fl_b { pc = 0x5DCB8D; continue; }
                pc = 0x5DCB76;
                continue;
            }
            0x5DCB76 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(0x69652C); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DCB7F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DCB7F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DCB59, 0x5DCB7F);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DCB81);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DCB81); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DCB59, 0x5DCB81);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DCB8D; continue; }
                pc = 0x5DCB85;
                continue;
            }
            0x5DCB85 => {
                eax = self.m.r32(eax.wrapping_add(0x1FC));
                pc = 0x5DCBB3;
                continue;
            }
            0x5DCB8D => {
                { let v = 0x61F32C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A2E0);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DCB98);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DCB98); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DCB59, 0x5DCB98);
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5DCBC1; continue; }
                pc = 0x5DCB9E;
                continue;
            }
            0x5DCB9E => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DCBA3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dca76(&mut r) { self.gen_bt.push(0x5DCBA3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DCB59, 0x5DCBA3);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DCBC1; continue; }
                pc = 0x5DCBA7;
                continue;
            }
            0x5DCBA7 => {
                { let v = 0x61F33C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A2E4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DCBB3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DCBB3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DCB59, 0x5DCBB3);
                pc = 0x5DCBB3;
                continue;
            }
            0x5DCBB3 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DCBC1; continue; }
                pc = 0x5DCBB7;
                continue;
            }
            0x5DCBB7 => {
                { let v = self.m.r32(esp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DCBBD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DCBBD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DCB59, 0x5DCBBD);
                self.m.w32(esp.wrapping_add(8), (eax));
                pc = 0x5DCBC1;
                continue;
            }
            0x5DCBC1 => {
                eax = self.m.r32(esp.wrapping_add(8));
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

    /// __initptd 0x5DCC3F (ptd, locale)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5dcc3f(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5DCC3F, 0);
        let mut pc = 0x5DCC3Fu32;
        loop {
            match pc {
            0x5DCC3F => {
                { let v = 0xC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x681668; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DCC4B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99ac(&mut r) { self.gen_bt.push(0x5DCC4B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DCC3F, 0x5DCC4B);
                { let v = 0x61F32C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A2E0);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DCC56);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DCC56); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DCC3F, 0x5DCC56);
                self.m.w32(ebp.wrapping_sub(0x1C), (eax));
                esi = self.m.r32(ebp.wrapping_add(8));
                self.m.w32(esi.wrapping_add(0x5C), (0x696B80));
                edi = 0;
                fl_a = 0; fl_b = 0;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x14), (edi));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DCC9C; continue; }
                pc = 0x5DCC6D;
                continue;
            }
            0x5DCC6D => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DCC72);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dca76(&mut r) { self.gen_bt.push(0x5DCC72); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DCC3F, 0x5DCC72);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DCC9C; continue; }
                pc = 0x5DCC76;
                continue;
            }
            0x5DCC76 => {
                { let v = 0x61F31C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(0x61A2E4);
                let tgt = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DCC86);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DCC86); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DCC3F, 0x5DCC86);
                self.m.w32(esi.wrapping_add(0x1F8), (eax));
                { let v = 0x61F33C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DCC96);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DCC96); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DCC3F, 0x5DCC96);
                self.m.w32(esi.wrapping_add(0x1FC), (eax));
                pc = 0x5DCC9C;
                continue;
            }
            0x5DCC9C => {
                self.m.w32(esi.wrapping_add(0x70), (edi));
                self.m.w8(esi.wrapping_add(0xC8), (0x43) as u8);
                self.m.w8(esi.wrapping_add(0x14B), (0x43) as u8);
                eax = 0x696540;
                self.m.w32(esi.wrapping_add(0x68), (eax));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A1F8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DCCBC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DCCBC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DCC3F, 0x5DCCBC);
                { let v = 0xC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DCCC3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db946(&mut r) { self.gen_bt.push(0x5DCCC3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DCC3F, 0x5DCCC3);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                eax = self.m.r32(ebp.wrapping_add(0xC));
                self.m.w32(esi.wrapping_add(0x6C), (eax));
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5DCCDA; continue; }
                pc = 0x5DCCD2;
                continue;
            }
            0x5DCCD2 => {
                eax = self.m.r32(0x696B48);
                self.m.w32(esi.wrapping_add(0x6C), (eax));
                pc = 0x5DCCDA;
                continue;
            }
            0x5DCCDA => {
                { let v = self.m.r32(esi.wrapping_add(0x6C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DCCE2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dee7c(&mut r) { self.gen_bt.push(0x5DCCE2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DCC3F, 0x5DCCE2);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFE));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DCCEF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dccf5(&mut r) { self.gen_bt.push(0x5DCCEF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DCC3F, 0x5DCCEF);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DCCF4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99f1(&mut r) { self.gen_bt.push(0x5DCCF4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DCC3F, 0x5DCCF4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5dccf5 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5dccf5(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5DCCF5, 0);
        let mut pc = 0x5DCCF5u32;
        loop {
            match pc {
            0x5DCCF5 => {
                { let v = 0xC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DCCFC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db86e(&mut r) { self.gen_bt.push(0x5DCCFC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DCCF5, 0x5DCCFC);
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

    /// WA 0x5dcd75 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5dcd75(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5DCD75, 0);
        let mut pc = 0x5DCD75u32;
        loop {
            match pc {
            0x5DCD75 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DCD7B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dccfe(&mut r) { self.gen_bt.push(0x5DCD7B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DCD75, 0x5DCD7B);
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5DCD89; continue; }
                pc = 0x5DCD81;
                continue;
            }
            0x5DCD81 => {
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DCD88);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d22fd(&mut r) { self.gen_bt.push(0x5DCD88); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DCD75, 0x5DCD88);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5DCD89;
                continue;
            }
            0x5DCD89 => {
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

    /// WA 0x5dd035 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5dd035(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5DD035, 0);
        let mut pc = 0x5DD035u32;
        loop {
            match pc {
            0x5DD035 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DD043);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d5155(&mut r) { self.gen_bt.push(0x5DD043); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DD035, 0x5DD043);
                self.m.w32(ebp.wrapping_add(0xC), (eax));
                eax = self.m.r32(esi.wrapping_add(0xC));
                fl_a = (((eax & 0xFF) & 0x82) & 0xFF); fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a != 0 { pc = 0x5DD065; continue; }
                pc = 0x5DD04E;
                continue;
            }
            0x5DD04E => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DD053);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5DD053); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DD035, 0x5DD053);
                self.m.w32(eax, (9));
                pc = 0x5DD059;
                continue;
            }
            0x5DD059 => {
                { let v = (self.m.r32(esi.wrapping_add(0xC)) | 0x20); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = 0;
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5DD192;
                continue;
            }
            0x5DD065 => {
                fl_a = (((eax & 0xFF) & 0x40) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5DD076; continue; }
                pc = 0x5DD069;
                continue;
            }
            0x5DD069 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DD06E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5DD06E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DD035, 0x5DD06E);
                self.m.w32(eax, (0x22));
                pc = 0x5DD059;
                continue;
            }
            0x5DD076 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((eax & 0xFF) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5DD093; continue; }
                pc = 0x5DD07D;
                continue;
            }
            0x5DD07D => {
                fl_a = (((eax & 0xFF) & 0x10) & 0xFF); fl_b = 0;
                self.m.w32(esi.wrapping_add(4), (ebx));
                if fl_a == 0 { pc = 0x5DD10D; continue; }
                pc = 0x5DD088;
                continue;
            }
            0x5DD088 => {
                ecx = self.m.r32(esi.wrapping_add(8));
                eax = eax & 0xFFFFFFFE;
                fl_a = eax; fl_b = 0;
                self.m.w32(esi, (ecx));
                self.m.w32(esi.wrapping_add(0xC), (eax));
                pc = 0x5DD093;
                continue;
            }
            0x5DD093 => {
                eax = self.m.r32(esi.wrapping_add(0xC));
                eax = eax & 0xFFFFFFEF;
                fl_a = eax; fl_b = 0;
                eax = eax | 2;
                fl_a = eax; fl_b = 0;
                fl_a = (((eax & 0xFFFF) & 0x10C) & 0xFFFF); fl_b = 0;
                self.m.w32(esi.wrapping_add(0xC), (eax));
                self.m.w32(esi.wrapping_add(4), (ebx));
                self.m.w32(ebp.wrapping_sub(4), (ebx));
                if fl_a != 0 { pc = 0x5DD0D7; continue; }
                pc = 0x5DD0AB;
                continue;
            }
            0x5DD0AB => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DD0B0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d4e40(&mut r) { self.gen_bt.push(0x5DD0B0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DD035, 0x5DD0B0);
                let addo = 0x20;
                eax = eax.wrapping_add(0x20);
                fl_a = eax; fl_b = addo;
                fl_a = esi; fl_b = eax;
                if fl_a == fl_b { pc = 0x5DD0C3; continue; }
                pc = 0x5DD0B7;
                continue;
            }
            0x5DD0B7 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DD0BC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d4e40(&mut r) { self.gen_bt.push(0x5DD0BC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DD035, 0x5DD0BC);
                let addo = 0x40;
                eax = eax.wrapping_add(0x40);
                fl_a = eax; fl_b = addo;
                fl_a = esi; fl_b = eax;
                if fl_a != fl_b { pc = 0x5DD0D0; continue; }
                pc = 0x5DD0C3;
                continue;
            }
            0x5DD0C3 => {
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DD0CB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ea7a9(&mut r) { self.gen_bt.push(0x5DD0CB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DD035, 0x5DD0CB);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a != 0 { pc = 0x5DD0D7; continue; }
                pc = 0x5DD0D0;
                continue;
            }
            0x5DD0D0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DD0D6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e7638(&mut r) { self.gen_bt.push(0x5DD0D6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DD035, 0x5DD0D6);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5DD0D7;
                continue;
            }
            0x5DD0D7 => {
                fl_a = (((self.m.r16(esi.wrapping_add(0xC)) as u32) & 0x108) & 0xFFFF); fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x5DD164; continue; }
                pc = 0x5DD0E4;
                continue;
            }
            0x5DD0E4 => {
                eax = self.m.r32(esi.wrapping_add(8));
                edi = self.m.r32(esi);
                ecx = eax.wrapping_add(1);
                self.m.w32(esi, (ecx));
                ecx = self.m.r32(esi.wrapping_add(0x18));
                fl_a = edi; fl_b = eax;
                edi = edi.wrapping_sub(eax);
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                fl_a = edi; fl_b = ebx;
                self.m.w32(esi.wrapping_add(4), (ecx));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5DD118; continue; }
                pc = 0x5DD0FB;
                continue;
            }
            0x5DD0FB => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DD105);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e3da5(&mut r) { self.gen_bt.push(0x5DD105); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DD035, 0x5DD105);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(ebp.wrapping_sub(4), (eax));
                pc = 0x5DD15A;
                continue;
            }
            0x5DD10D => {
                eax = eax | 0x20;
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0xC), (eax));
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5DD191;
                continue;
            }
            0x5DD118 => {
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = ecx; fl_b = 0xFFFFFFFF;
                if fl_a == fl_b { pc = 0x5DD13B; continue; }
                pc = 0x5DD120;
                continue;
            }
            0x5DD120 => {
                fl_a = ecx; fl_b = 0xFFFFFFFE;
                if fl_a == fl_b { pc = 0x5DD13B; continue; }
                pc = 0x5DD125;
                continue;
            }
            0x5DD125 => {
                eax = ecx;
                eax = eax & 0x1F;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_mul(0x38);
                edx = ecx;
                fl_c = (((edx as i32) >> (5 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (5 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x8C3000));
                eax = eax.wrapping_add(self.m.r32(edx.wrapping_mul(4).wrapping_add(0x8C3000)));
                fl_a = eax; fl_b = addo;
                pc = 0x5DD140;
                continue;
            }
            0x5DD13B => {
                eax = 0x696D30;
                pc = 0x5DD140;
                continue;
            }
            0x5DD140 => {
                fl_a = (((self.m.r8(eax.wrapping_add(4)) as u32) & 0x20) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5DD15A; continue; }
                pc = 0x5DD146;
                continue;
            }
            0x5DD146 => {
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DD150);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e5437(&mut r) { self.gen_bt.push(0x5DD150); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DD035, 0x5DD150);
                eax = eax & edx;
                fl_a = eax; fl_b = 0;
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = 0xFFFFFFFF;
                if fl_a == fl_b { pc = 0x5DD17F; continue; }
                pc = 0x5DD15A;
                continue;
            }
            0x5DD15A => {
                eax = self.m.r32(esi.wrapping_add(8));
                ecx = (ecx & !0xFF) | (((self.m.r8(ebp.wrapping_add(8)) as u32)) & 0xFF);
                self.m.w8(eax, ((ecx & 0xFF)) as u8);
                pc = 0x5DD17A;
                continue;
            }
            0x5DD164 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_add(8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DD174);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e3da5(&mut r) { self.gen_bt.push(0x5DD174); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DD035, 0x5DD174);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(ebp.wrapping_sub(4), (eax));
                pc = 0x5DD17A;
                continue;
            }
            0x5DD17A => {
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = edi;
                if fl_a == fl_b { pc = 0x5DD188; continue; }
                pc = 0x5DD17F;
                continue;
            }
            0x5DD17F => {
                { let v = (self.m.r32(esi.wrapping_add(0xC)) | 0x20); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = 0;
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5DD190;
                continue;
            }
            0x5DD188 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                eax = eax & 0xFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5DD190;
                continue;
            }
            0x5DD190 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5DD191;
                continue;
            }
            0x5DD191 => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5DD192;
                continue;
            }
            0x5DD192 => {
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

    /// WA 0x5dd195 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5dd195(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5DD195, 0);
        let mut pc = 0x5DD195u32;
        loop {
            match pc {
            0x5DD195 => {
                fl_a = (((self.m.r8(edi.wrapping_add(0xC)) as u32) & 0x40) & 0xFF); fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                ebx = ecx;
                if fl_a == 0 { pc = 0x5DD1D5; continue; }
                pc = 0x5DD1A1;
                continue;
            }
            0x5DD1A1 => {
                fl_a = self.m.r32(edi.wrapping_add(8)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5DD1D5; continue; }
                pc = 0x5DD1A7;
                continue;
            }
            0x5DD1A7 => {
                eax = self.m.r32(esp.wrapping_add(0xC));
                let addo = eax;
                { let v = (self.m.r32(esi).wrapping_add(eax)); self.m.w32(esi, v); }
                fl_a = self.m.r32(esi); fl_b = addo;
                pc = 0x5DD1DC;
                continue;
            }
            0x5DD1AF => {
                eax = (eax & !0xFF) | (((self.m.r8(ebx) as u32)) & 0xFF);
                { let v = (self.m.r32(esp.wrapping_add(0xC)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esp.wrapping_add(0xC)); fl_b = 0;
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DD1BC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ddc78(&mut r) { self.gen_bt.push(0x5DD1BC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DD195, 0x5DD1BC);
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = 0;
                fl_a = self.m.r32(esi); fl_b = 0xFFFFFFFF;
                if fl_a != fl_b { pc = 0x5DD1D5; continue; }
                pc = 0x5DD1C2;
                continue;
            }
            0x5DD1C2 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DD1C7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5DD1C7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DD195, 0x5DD1C7);
                fl_a = self.m.r32(eax); fl_b = 0x2A;
                if fl_a != fl_b { pc = 0x5DD1DC; continue; }
                pc = 0x5DD1CC;
                continue;
            }
            0x5DD1CC => {
                ecx = edi;
                eax = (eax & !0xFF) | ((0x3F) & 0xFF);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DD1D5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ddc78(&mut r) { self.gen_bt.push(0x5DD1D5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DD195, 0x5DD1D5);
                pc = 0x5DD1D5;
                continue;
            }
            0x5DD1D5 => {
                fl_a = self.m.r32(esp.wrapping_add(0xC)); fl_b = 0;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5DD1AF; continue; }
                pc = 0x5DD1DC;
                continue;
            }
            0x5DD1DC => {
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

    /// WA 0x5dd1df (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5dd1df(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5DD1DF, 0);
        let mut pc = 0x5DD1DFu32;
        loop {
            match pc {
            0x5DD1DF => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp.wrapping_sub(0x1F8);
                fl_a = esp; fl_b = 0x278;
                esp = esp.wrapping_sub(0x278);
                eax = self.m.r32(0x696330);
                eax = eax ^ ebp;
                fl_a = eax; fl_b = 0;
                self.m.w32(ebp.wrapping_add(0x1F4), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x200));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ebp.wrapping_add(0x204));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0;
                fl_a = 0; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_add(0x20C));
                { let v = self.m.r32(ebp.wrapping_add(0x208)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(0x64);
                self.m.w32(ebp.wrapping_sub(0x30), (eax));
                self.m.w32(ebp.wrapping_sub(0x2C), (edi));
                self.m.w32(ebp.wrapping_sub(0x4C), (esi));
                self.m.w32(ebp.wrapping_sub(0x18), (esi));
                self.m.w32(ebp.wrapping_sub(0x40), (esi));
                self.m.w32(ebp.wrapping_sub(0x20), (esi));
                self.m.w32(ebp.wrapping_sub(0x3C), (esi));
                self.m.w32(ebp.wrapping_sub(0x50), (esi));
                self.m.w32(ebp.wrapping_sub(0x44), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DD23A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1803(&mut r) { self.gen_bt.push(0x5DD23A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DD1DF, 0x5DD23A);
                fl_a = self.m.r32(ebp.wrapping_sub(0x30)); fl_b = esi;
                if fl_a != fl_b { pc = 0x5DD26C; continue; }
                pc = 0x5DD23F;
                continue;
            }
            0x5DD23F => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DD244);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5DD244); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DD1DF, 0x5DD244);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x16));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5DD24F;
                continue;
            }
            0x5DD24F => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DD254);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5DD254); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DD1DF, 0x5DD254);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                fl_a = (((self.m.r8(ebp.wrapping_sub(0x58)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5DD264; continue; }
                pc = 0x5DD25D;
                continue;
            }
            0x5DD25D => {
                eax = self.m.r32(ebp.wrapping_sub(0x5C));
                { let v = (self.m.r32(eax.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(eax.wrapping_add(0x70), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5DD264;
                continue;
            }
            0x5DD264 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5DDB3B;
                continue;
            }
            0x5DD26C => {
                eax = self.m.r32(ebp.wrapping_sub(0x30));
                fl_a = (((self.m.r8(eax.wrapping_add(0xC)) as u32) & 0x40) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5DD31D; continue; }
                pc = 0x5DD279;
                continue;
            }
            0x5DD279 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DD27F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d5155(&mut r) { self.gen_bt.push(0x5DD27F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DD1DF, 0x5DD27F);
                fl_a = eax; fl_b = 0xFFFFFFFF;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == fl_b { pc = 0x5DD2BB; continue; }
                pc = 0x5DD285;
                continue;
            }
            0x5DD285 => {
                { let v = self.m.r32(ebp.wrapping_sub(0x30)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DD28D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d5155(&mut r) { self.gen_bt.push(0x5DD28D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DD1DF, 0x5DD28D);
                fl_a = eax; fl_b = 0xFFFFFFFE;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == fl_b { pc = 0x5DD2BB; continue; }
                pc = 0x5DD293;
                continue;
            }
            0x5DD293 => {
                { let v = self.m.r32(ebp.wrapping_sub(0x30)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DD29B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d5155(&mut r) { self.gen_bt.push(0x5DD29B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DD1DF, 0x5DD29B);
                { let v = self.m.r32(ebp.wrapping_sub(0x30)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((eax as i32) >> (5 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (5 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                esi = eax.wrapping_mul(4).wrapping_add(0x8C3000);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DD2AD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d5155(&mut r) { self.gen_bt.push(0x5DD2AD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DD1DF, 0x5DD2AD);
                eax = eax & 0x1F;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_mul(0x38);
                let addo = self.m.r32(esi);
                eax = eax.wrapping_add(self.m.r32(esi));
                fl_a = eax; fl_b = addo;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DD2C0;
                continue;
            }
            0x5DD2BB => {
                eax = 0x696D30;
                pc = 0x5DD2C0;
                continue;
            }
            0x5DD2C0 => {
                fl_a = (((self.m.r8(eax.wrapping_add(0x24)) as u32) & 0x7F) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5DD23F; continue; }
                pc = 0x5DD2CA;
                continue;
            }
            0x5DD2CA => {
                { let v = self.m.r32(ebp.wrapping_sub(0x30)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DD2D2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d5155(&mut r) { self.gen_bt.push(0x5DD2D2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DD1DF, 0x5DD2D2);
                fl_a = eax; fl_b = 0xFFFFFFFF;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == fl_b { pc = 0x5DD30E; continue; }
                pc = 0x5DD2D8;
                continue;
            }
            0x5DD2D8 => {
                { let v = self.m.r32(ebp.wrapping_sub(0x30)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DD2E0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d5155(&mut r) { self.gen_bt.push(0x5DD2E0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DD1DF, 0x5DD2E0);
                fl_a = eax; fl_b = 0xFFFFFFFE;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == fl_b { pc = 0x5DD30E; continue; }
                pc = 0x5DD2E6;
                continue;
            }
            0x5DD2E6 => {
                { let v = self.m.r32(ebp.wrapping_sub(0x30)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DD2EE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d5155(&mut r) { self.gen_bt.push(0x5DD2EE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DD1DF, 0x5DD2EE);
                { let v = self.m.r32(ebp.wrapping_sub(0x30)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((eax as i32) >> (5 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (5 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                esi = eax.wrapping_mul(4).wrapping_add(0x8C3000);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DD300);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d5155(&mut r) { self.gen_bt.push(0x5DD300); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DD1DF, 0x5DD300);
                eax = eax & 0x1F;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_mul(0x38);
                let addo = self.m.r32(esi);
                eax = eax.wrapping_add(self.m.r32(esi));
                fl_a = eax; fl_b = addo;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DD313;
                continue;
            }
            0x5DD30E => {
                eax = 0x696D30;
                pc = 0x5DD313;
                continue;
            }
            0x5DD313 => {
                fl_a = (((self.m.r8(eax.wrapping_add(0x24)) as u32) & 0x80) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5DD23F; continue; }
                pc = 0x5DD31D;
                continue;
            }
            0x5DD31D => {
                fl_a = ebx; fl_b = esi;
                if fl_a == fl_b { pc = 0x5DD23F; continue; }
                pc = 0x5DD325;
                continue;
            }
            0x5DD325 => {
                edx = (edx & !0xFF) | (((self.m.r8(ebx) as u32)) & 0xFF);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x34), (esi));
                self.m.w32(ebp.wrapping_sub(0x28), (esi));
                self.m.w32(ebp.wrapping_sub(0x54), (esi));
                self.m.w8(ebp.wrapping_sub(0x19), ((edx & 0xFF)) as u8);
                if fl_a == 0 { pc = 0x5DDB2B; continue; }
                pc = 0x5DD33D;
                continue;
            }
            0x5DD33D => {
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_sub(0x34)); fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x48), (ebx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5DDB2B; continue; }
                pc = 0x5DD34B;
                continue;
            }
            0x5DD34B => {
                eax = (eax & !0xFF) | (((edx & 0xFF)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x20) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF).wrapping_sub(0x20)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x58) & 0xFF);
                if fl_a > fl_b { pc = 0x5DD364; continue; }
                pc = 0x5DD353;
                continue;
            }
            0x5DD353 => {
                eax = (((edx & 0xFF) as u8 as i8 as i32) as u32);
                eax = (self.m.r8(eax.wrapping_add(0x61F368)) as u32);
                eax = eax & 0xF;
                fl_a = eax; fl_b = 0;
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DD368;
                continue;
            }
            0x5DD364 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DD368;
                continue;
            }
            0x5DD368 => {
                eax = (((self.m.r8(ecx.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x61F388)) as u32) as u8 as i8 as i32) as u32);
                { let v = 7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((eax as i32) >> (4 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (4 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = eax; fl_b = ecx;
                self.m.w32(ebp.wrapping_sub(0x74), (eax));
                if fl_a > fl_b { pc = 0x5DDAFB; continue; }
                pc = 0x5DD381;
                continue;
            }
            0x5DD381 => {
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x5DDB53));
                continue;
            }
            0x5DD388 => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x20)) | 0xFFFFFFFF); self.m.w32(ebp.wrapping_sub(0x20), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x20)); fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x78), (esi));
                self.m.w32(ebp.wrapping_sub(0x50), (esi));
                self.m.w32(ebp.wrapping_sub(0x40), (esi));
                self.m.w32(ebp.wrapping_sub(0x3C), (esi));
                self.m.w32(ebp.wrapping_sub(0x18), (esi));
                self.m.w32(ebp.wrapping_sub(0x44), (esi));
                pc = 0x5DDAFB;
                continue;
            }
            0x5DD3A3 => {
                eax = (((edx & 0xFF) as u8 as i8 as i32) as u32);
                fl_a = eax; fl_b = 0x20;
                eax = eax.wrapping_sub(0x20);
                if fl_a == fl_b { pc = 0x5DD3E9; continue; }
                pc = 0x5DD3AB;
                continue;
            }
            0x5DD3AB => {
                fl_a = eax; fl_b = 3;
                eax = eax.wrapping_sub(3);
                if fl_a == fl_b { pc = 0x5DD3DD; continue; }
                pc = 0x5DD3B0;
                continue;
            }
            0x5DD3B0 => {
                fl_a = eax; fl_b = 8;
                eax = eax.wrapping_sub(8);
                if fl_a == fl_b { pc = 0x5DD3D4; continue; }
                pc = 0x5DD3B5;
                continue;
            }
            0x5DD3B5 => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DD3CB; continue; }
                pc = 0x5DD3B9;
                continue;
            }
            0x5DD3B9 => {
                fl_a = eax; fl_b = 3;
                eax = eax.wrapping_sub(3);
                if fl_a != fl_b { pc = 0x5DDAFB; continue; }
                pc = 0x5DD3C2;
                continue;
            }
            0x5DD3C2 => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x18)) | 8); self.m.w32(ebp.wrapping_sub(0x18), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 0;
                pc = 0x5DDAFB;
                continue;
            }
            0x5DD3CB => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x18)) | 4); self.m.w32(ebp.wrapping_sub(0x18), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 0;
                pc = 0x5DDAFB;
                continue;
            }
            0x5DD3D4 => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x18)) | 1); self.m.w32(ebp.wrapping_sub(0x18), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 0;
                pc = 0x5DDAFB;
                continue;
            }
            0x5DD3DD => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x18)) | 0x80); self.m.w32(ebp.wrapping_sub(0x18), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 0;
                pc = 0x5DDAFB;
                continue;
            }
            0x5DD3E9 => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x18)) | 2); self.m.w32(ebp.wrapping_sub(0x18), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 0;
                pc = 0x5DDAFB;
                continue;
            }
            0x5DD3F2 => {
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = ((0x2A) & 0xFF);
                if fl_a != fl_b { pc = 0x5DD417; continue; }
                pc = 0x5DD3F7;
                continue;
            }
            0x5DD3F7 => {
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                self.m.w32(ebp.wrapping_sub(0x2C), (edi));
                edi = self.m.r32(edi.wrapping_sub(4));
                fl_a = edi; fl_b = esi;
                self.m.w32(ebp.wrapping_sub(0x40), (edi));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5DDAFB; continue; }
                pc = 0x5DD40B;
                continue;
            }
            0x5DD40B => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x18)) | 4); self.m.w32(ebp.wrapping_sub(0x18), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 0;
                fl_a = 0; fl_b = self.m.r32(ebp.wrapping_sub(0x40));
                { let v = (0u32.wrapping_sub(self.m.r32(ebp.wrapping_sub(0x40)))); self.m.w32(ebp.wrapping_sub(0x40), v); }
                pc = 0x5DDAFB;
                continue;
            }
            0x5DD417 => {
                eax = self.m.r32(ebp.wrapping_sub(0x40));
                eax = eax.wrapping_mul(0xA);
                ecx = (((edx & 0xFF) as u8 as i8 as i32) as u32);
                eax = eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(0x30);
                self.m.w32(ebp.wrapping_sub(0x40), (eax));
                pc = 0x5DDAFB;
                continue;
            }
            0x5DD42C => {
                self.m.w32(ebp.wrapping_sub(0x20), (esi));
                pc = 0x5DDAFB;
                continue;
            }
            0x5DD434 => {
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = ((0x2A) & 0xFF);
                if fl_a != fl_b { pc = 0x5DD456; continue; }
                pc = 0x5DD439;
                continue;
            }
            0x5DD439 => {
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                self.m.w32(ebp.wrapping_sub(0x2C), (edi));
                edi = self.m.r32(edi.wrapping_sub(4));
                fl_a = edi; fl_b = esi;
                self.m.w32(ebp.wrapping_sub(0x20), (edi));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5DDAFB; continue; }
                pc = 0x5DD44D;
                continue;
            }
            0x5DD44D => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x20)) | 0xFFFFFFFF); self.m.w32(ebp.wrapping_sub(0x20), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x20)); fl_b = 0;
                pc = 0x5DDAFB;
                continue;
            }
            0x5DD456 => {
                eax = self.m.r32(ebp.wrapping_sub(0x20));
                eax = eax.wrapping_mul(0xA);
                ecx = (((edx & 0xFF) as u8 as i8 as i32) as u32);
                eax = eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(0x30);
                self.m.w32(ebp.wrapping_sub(0x20), (eax));
                pc = 0x5DDAFB;
                continue;
            }
            0x5DD46B => {
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = ((0x49) & 0xFF);
                if fl_a == fl_b { pc = 0x5DD4B6; continue; }
                pc = 0x5DD470;
                continue;
            }
            0x5DD470 => {
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = ((0x68) & 0xFF);
                if fl_a == fl_b { pc = 0x5DD4AD; continue; }
                pc = 0x5DD475;
                continue;
            }
            0x5DD475 => {
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = ((0x6C) & 0xFF);
                if fl_a == fl_b { pc = 0x5DD48F; continue; }
                pc = 0x5DD47A;
                continue;
            }
            0x5DD47A => {
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = ((0x77) & 0xFF);
                if fl_a != fl_b { pc = 0x5DDAFB; continue; }
                pc = 0x5DD483;
                continue;
            }
            0x5DD483 => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x18)) | 0x800); self.m.w32(ebp.wrapping_sub(0x18), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 0;
                pc = 0x5DDAFB;
                continue;
            }
            0x5DD48F => {
                fl_a = (((self.m.r8(ebx) as u32)) & 0xFF); fl_b = ((0x6C) & 0xFF);
                if fl_a != fl_b { pc = 0x5DD4A4; continue; }
                pc = 0x5DD494;
                continue;
            }
            0x5DD494 => {
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = 0;
                { let v = (self.m.r32(ebp.wrapping_sub(0x18)) | 0x1000); self.m.w32(ebp.wrapping_sub(0x18), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x48), (ebx));
                pc = 0x5DDAFB;
                continue;
            }
            0x5DD4A4 => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x18)) | 0x10); self.m.w32(ebp.wrapping_sub(0x18), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 0;
                pc = 0x5DDAFB;
                continue;
            }
            0x5DD4AD => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x18)) | 0x20); self.m.w32(ebp.wrapping_sub(0x18), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 0;
                pc = 0x5DDAFB;
                continue;
            }
            0x5DD4B6 => {
                eax = (eax & !0xFF) | (((self.m.r8(ebx) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x36) & 0xFF);
                if fl_a != fl_b { pc = 0x5DD4D3; continue; }
                pc = 0x5DD4BC;
                continue;
            }
            0x5DD4BC => {
                fl_a = (((self.m.r8(ebx.wrapping_add(1)) as u32)) & 0xFF); fl_b = ((0x34) & 0xFF);
                if fl_a != fl_b { pc = 0x5DD4D3; continue; }
                pc = 0x5DD4C2;
                continue;
            }
            0x5DD4C2 => {
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = 0;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = 0;
                { let v = (self.m.r32(ebp.wrapping_sub(0x18)) | 0x8000); self.m.w32(ebp.wrapping_sub(0x18), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x48), (ebx));
                pc = 0x5DDAFB;
                continue;
            }
            0x5DD4D3 => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x33) & 0xFF);
                if fl_a != fl_b { pc = 0x5DD4EE; continue; }
                pc = 0x5DD4D7;
                continue;
            }
            0x5DD4D7 => {
                fl_a = (((self.m.r8(ebx.wrapping_add(1)) as u32)) & 0xFF); fl_b = ((0x32) & 0xFF);
                if fl_a != fl_b { pc = 0x5DD4EE; continue; }
                pc = 0x5DD4DD;
                continue;
            }
            0x5DD4DD => {
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = 0;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = 0;
                { let v = (self.m.r32(ebp.wrapping_sub(0x18)) & 0xFFFF7FFF); self.m.w32(ebp.wrapping_sub(0x18), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x48), (ebx));
                pc = 0x5DDAFB;
                continue;
            }
            0x5DD4EE => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x64) & 0xFF);
                if fl_a == fl_b { pc = 0x5DDAFB; continue; }
                pc = 0x5DD4F6;
                continue;
            }
            0x5DD4F6 => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x69) & 0xFF);
                if fl_a == fl_b { pc = 0x5DDAFB; continue; }
                pc = 0x5DD4FE;
                continue;
            }
            0x5DD4FE => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x6F) & 0xFF);
                if fl_a == fl_b { pc = 0x5DDAFB; continue; }
                pc = 0x5DD506;
                continue;
            }
            0x5DD506 => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x75) & 0xFF);
                if fl_a == fl_b { pc = 0x5DDAFB; continue; }
                pc = 0x5DD50E;
                continue;
            }
            0x5DD50E => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x78) & 0xFF);
                if fl_a == fl_b { pc = 0x5DDAFB; continue; }
                pc = 0x5DD516;
                continue;
            }
            0x5DD516 => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x58) & 0xFF);
                if fl_a == fl_b { pc = 0x5DDAFB; continue; }
                pc = 0x5DD51E;
                continue;
            }
            0x5DD51E => {
                self.m.w32(ebp.wrapping_sub(0x74), (esi));
                pc = 0x5DD521;
                continue;
            }
            0x5DD521 => {
                eax = ebp.wrapping_sub(0x64);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (edx & 0xFF);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(0x44), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DD531);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e556a(&mut r) { self.gen_bt.push(0x5DD531); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DD1DF, 0x5DD531);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = eax & eax; fl_b = 0;
                eax = (eax & !0xFF) | (((self.m.r8(ebp.wrapping_sub(0x19)) as u32)) & 0xFF);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x5DD553; continue; }
                pc = 0x5DD53A;
                continue;
            }
            0x5DD53A => {
                ecx = self.m.r32(ebp.wrapping_sub(0x30));
                esi = ebp.wrapping_sub(0x34);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DD545);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ddc78(&mut r) { self.gen_bt.push(0x5DD545); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DD1DF, 0x5DD545);
                eax = (eax & !0xFF) | (((self.m.r8(ebx) as u32)) & 0xFF);
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = 0;
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x48), (ebx));
                if fl_a == 0 { pc = 0x5DDB14; continue; }
                pc = 0x5DD553;
                continue;
            }
            0x5DD553 => {
                ecx = self.m.r32(ebp.wrapping_sub(0x30));
                esi = ebp.wrapping_sub(0x34);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DD55E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ddc78(&mut r) { self.gen_bt.push(0x5DD55E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DD1DF, 0x5DD55E);
                pc = 0x5DDAFB;
                continue;
            }
            0x5DD563 => {
                eax = (((edx & 0xFF) as u8 as i8 as i32) as u32);
                fl_a = eax; fl_b = 0x64;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5DD6E1; continue; }
                pc = 0x5DD56F;
                continue;
            }
            0x5DD56F => {
                if fl_a == fl_b { pc = 0x5DD760; continue; }
                pc = 0x5DD575;
                continue;
            }
            0x5DD575 => {
                fl_a = eax; fl_b = 0x53;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5DD629; continue; }
                pc = 0x5DD57E;
                continue;
            }
            0x5DD57E => {
                if fl_a == fl_b { pc = 0x5DD5DA; continue; }
                pc = 0x5DD580;
                continue;
            }
            0x5DD580 => {
                fl_a = eax; fl_b = 0x41;
                eax = eax.wrapping_sub(0x41);
                if fl_a == fl_b { pc = 0x5DD595; continue; }
                pc = 0x5DD585;
                continue;
            }
            0x5DD585 => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DD5C9; continue; }
                pc = 0x5DD589;
                continue;
            }
            0x5DD589 => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DD595; continue; }
                pc = 0x5DD58D;
                continue;
            }
            0x5DD58D => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5DD9E3; continue; }
                pc = 0x5DD595;
                continue;
            }
            0x5DD595 => {
                let addo = ((0x20) & 0xFF);
                edx = (edx & !0xFF) | (((edx & 0xFF).wrapping_add(0x20)) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = addo;
                self.m.w32(ebp.wrapping_sub(0x78), (1));
                self.m.w8(ebp.wrapping_sub(0x19), ((edx & 0xFF)) as u8);
                pc = 0x5DD5A2;
                continue;
            }
            0x5DD5A2 => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x18)) | 0x40); self.m.w32(ebp.wrapping_sub(0x18), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_sub(0x20)); fl_b = esi;
                ebx = ebp.wrapping_sub(0x14);
                eax = 0x200;
                self.m.w32(ebp.wrapping_sub(0x24), (ebx));
                self.m.w32(ebp.wrapping_sub(0x68), (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5DD784; continue; }
                pc = 0x5DD5BD;
                continue;
            }
            0x5DD5BD => {
                self.m.w32(ebp.wrapping_sub(0x20), (6));
                pc = 0x5DD7D2;
                continue;
            }
            0x5DD5C9 => {
                fl_a = (((self.m.r16(ebp.wrapping_sub(0x18)) as u32) & 0x830) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5DD646; continue; }
                pc = 0x5DD5D1;
                continue;
            }
            0x5DD5D1 => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x18)) | 0x800); self.m.w32(ebp.wrapping_sub(0x18), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 0;
                pc = 0x5DD646;
                continue;
            }
            0x5DD5DA => {
                fl_a = (((self.m.r16(ebp.wrapping_sub(0x18)) as u32) & 0x830) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5DD5E9; continue; }
                pc = 0x5DD5E2;
                continue;
            }
            0x5DD5E2 => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x18)) | 0x800); self.m.w32(ebp.wrapping_sub(0x18), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 0;
                pc = 0x5DD5E9;
                continue;
            }
            0x5DD5E9 => {
                ecx = self.m.r32(ebp.wrapping_sub(0x20));
                fl_a = ecx; fl_b = 0xFFFFFFFF;
                if fl_a != fl_b { pc = 0x5DD5F6; continue; }
                pc = 0x5DD5F1;
                continue;
            }
            0x5DD5F1 => {
                ecx = 0x7FFFFFFF;
                pc = 0x5DD5F6;
                continue;
            }
            0x5DD5F6 => {
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                fl_a = (((self.m.r16(ebp.wrapping_sub(0x18)) as u32) & 0x810) & 0xFFFF); fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x2C), (edi));
                edi = self.m.r32(edi.wrapping_sub(4));
                self.m.w32(ebp.wrapping_sub(0x24), (edi));
                if fl_a == 0 { pc = 0x5DD9C1; continue; }
                pc = 0x5DD60E;
                continue;
            }
            0x5DD60E => {
                fl_a = edi; fl_b = esi;
                if fl_a != fl_b { pc = 0x5DD61A; continue; }
                pc = 0x5DD612;
                continue;
            }
            0x5DD612 => {
                eax = self.m.r32(0x696534);
                self.m.w32(ebp.wrapping_sub(0x24), (eax));
                pc = 0x5DD61A;
                continue;
            }
            0x5DD61A => {
                eax = self.m.r32(ebp.wrapping_sub(0x24));
                self.m.w32(ebp.wrapping_sub(0x44), (1));
                pc = 0x5DD9B6;
                continue;
            }
            0x5DD629 => {
                fl_a = eax; fl_b = 0x58;
                eax = eax.wrapping_sub(0x58);
                if fl_a == fl_b { pc = 0x5DD86B; continue; }
                pc = 0x5DD632;
                continue;
            }
            0x5DD632 => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DD693; continue; }
                pc = 0x5DD636;
                continue;
            }
            0x5DD636 => {
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                if fl_a == fl_b { pc = 0x5DD5A2; continue; }
                pc = 0x5DD63E;
                continue;
            }
            0x5DD63E => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5DD9E3; continue; }
                pc = 0x5DD646;
                continue;
            }
            0x5DD646 => {
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                fl_a = (((self.m.r16(ebp.wrapping_sub(0x18)) as u32) & 0x810) & 0xFFFF); fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x2C), (edi));
                if fl_a == 0 { pc = 0x5DD67B; continue; }
                pc = 0x5DD654;
                continue;
            }
            0x5DD654 => {
                eax = (self.m.r16(edi.wrapping_sub(4)) as u32);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x200; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x14);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x28);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DD66B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ea97c(&mut r) { self.gen_bt.push(0x5DD66B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DD1DF, 0x5DD66B);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DD688; continue; }
                pc = 0x5DD672;
                continue;
            }
            0x5DD672 => {
                self.m.w32(ebp.wrapping_sub(0x50), (1));
                pc = 0x5DD688;
                continue;
            }
            0x5DD67B => {
                eax = (eax & !0xFF) | (((self.m.r8(edi.wrapping_sub(4)) as u32)) & 0xFF);
                self.m.w8(ebp.wrapping_sub(0x14), ((eax & 0xFF)) as u8);
                self.m.w32(ebp.wrapping_sub(0x28), (1));
                pc = 0x5DD688;
                continue;
            }
            0x5DD688 => {
                eax = ebp.wrapping_sub(0x14);
                self.m.w32(ebp.wrapping_sub(0x24), (eax));
                pc = 0x5DD9E3;
                continue;
            }
            0x5DD693 => {
                eax = self.m.r32(edi);
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                fl_a = eax; fl_b = esi;
                self.m.w32(ebp.wrapping_sub(0x2C), (edi));
                if fl_a == fl_b { pc = 0x5DD6CD; continue; }
                pc = 0x5DD69F;
                continue;
            }
            0x5DD69F => {
                ecx = self.m.r32(eax.wrapping_add(4));
                fl_a = ecx; fl_b = esi;
                if fl_a == fl_b { pc = 0x5DD6CD; continue; }
                pc = 0x5DD6A6;
                continue;
            }
            0x5DD6A6 => {
                fl_a = (((self.m.r16(ebp.wrapping_sub(0x18)) as u32) & 0x800) & 0xFFFF); fl_b = 0;
                eax = (((self.m.r16(eax) as u32) as u16 as i16 as i32) as u32);
                self.m.w32(ebp.wrapping_sub(0x24), (ecx));
                if fl_a == 0 { pc = 0x5DD6C5; continue; }
                pc = 0x5DD6B4;
                continue;
            }
            0x5DD6B4 => {
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x44), (1));
                pc = 0x5DD9E0;
                continue;
            }
            0x5DD6C5 => {
                self.m.w32(ebp.wrapping_sub(0x44), (esi));
                pc = 0x5DD9E0;
                continue;
            }
            0x5DD6CD => {
                eax = self.m.r32(0x696530);
                self.m.w32(ebp.wrapping_sub(0x24), (eax));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5DD6D6;
                continue;
            }
            0x5DD6D6 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DD6DB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9670(&mut r) { self.gen_bt.push(0x5DD6DB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DD1DF, 0x5DD6DB);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5DD9E0;
                continue;
            }
            0x5DD6E1 => {
                fl_a = eax; fl_b = 0x70;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5DD870; continue; }
                pc = 0x5DD6EA;
                continue;
            }
            0x5DD6EA => {
                if fl_a == fl_b { pc = 0x5DD864; continue; }
                pc = 0x5DD6F0;
                continue;
            }
            0x5DD6F0 => {
                fl_a = eax; fl_b = 0x65;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5DD9E3; continue; }
                pc = 0x5DD6F9;
                continue;
            }
            0x5DD6F9 => {
                fl_a = eax; fl_b = 0x67;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5DD5A2; continue; }
                pc = 0x5DD702;
                continue;
            }
            0x5DD702 => {
                fl_a = eax; fl_b = 0x69;
                if fl_a == fl_b { pc = 0x5DD760; continue; }
                pc = 0x5DD707;
                continue;
            }
            0x5DD707 => {
                fl_a = eax; fl_b = 0x6E;
                if fl_a == fl_b { pc = 0x5DD72B; continue; }
                pc = 0x5DD70C;
                continue;
            }
            0x5DD70C => {
                fl_a = eax; fl_b = 0x6F;
                if fl_a != fl_b { pc = 0x5DD9E3; continue; }
                pc = 0x5DD715;
                continue;
            }
            0x5DD715 => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(0x18)) as u32) & 0x80) & 0xFF); fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x28), (8));
                if fl_a == 0 { pc = 0x5DD76B; continue; }
                pc = 0x5DD722;
                continue;
            }
            0x5DD722 => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x18)) | 0x200); self.m.w32(ebp.wrapping_sub(0x18), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 0;
                pc = 0x5DD76B;
                continue;
            }
            0x5DD72B => {
                esi = self.m.r32(edi);
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                self.m.w32(ebp.wrapping_sub(0x2C), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DD738);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ea807(&mut r) { self.gen_bt.push(0x5DD738); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DD1DF, 0x5DD738);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DDB14; continue; }
                pc = 0x5DD740;
                continue;
            }
            0x5DD740 => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(0x18)) as u32) & 0x20) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5DD74F; continue; }
                pc = 0x5DD746;
                continue;
            }
            0x5DD746 => {
                eax = (eax & !0xFFFF) | (((self.m.r16(ebp.wrapping_sub(0x34)) as u32)) & 0xFFFF);
                self.m.w16(esi, ((eax & 0xFFFF)) as u16);
                pc = 0x5DD754;
                continue;
            }
            0x5DD74F => {
                eax = self.m.r32(ebp.wrapping_sub(0x34));
                self.m.w32(esi, (eax));
                pc = 0x5DD754;
                continue;
            }
            0x5DD754 => {
                self.m.w32(ebp.wrapping_sub(0x50), (1));
                pc = 0x5DDAE8;
                continue;
            }
            0x5DD760 => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x18)) | 0x40); self.m.w32(ebp.wrapping_sub(0x18), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 0;
                pc = 0x5DD764;
                continue;
            }
            0x5DD764 => {
                self.m.w32(ebp.wrapping_sub(0x28), (0xA));
                pc = 0x5DD76B;
                continue;
            }
            0x5DD76B => {
                ecx = self.m.r32(ebp.wrapping_sub(0x18));
                fl_a = (((ecx & 0xFFFF) & (ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if (fl_a as u16 as i16) >= 0 { pc = 0x5DD8BA; continue; }
                pc = 0x5DD777;
                continue;
            }
            0x5DD777 => {
                eax = self.m.r32(edi);
                edx = self.m.r32(edi.wrapping_add(4));
                let addo = 8;
                edi = edi.wrapping_add(8);
                fl_a = edi; fl_b = addo;
                pc = 0x5DD8EF;
                continue;
            }
            0x5DD784 => {
                if fl_a != fl_b { pc = 0x5DD794; continue; }
                pc = 0x5DD786;
                continue;
            }
            0x5DD786 => {
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = ((0x67) & 0xFF);
                if fl_a != fl_b { pc = 0x5DD7D2; continue; }
                pc = 0x5DD78B;
                continue;
            }
            0x5DD78B => {
                self.m.w32(ebp.wrapping_sub(0x20), (1));
                pc = 0x5DD7D2;
                continue;
            }
            0x5DD794 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x20)); fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5DD79C; continue; }
                pc = 0x5DD799;
                continue;
            }
            0x5DD799 => {
                self.m.w32(ebp.wrapping_sub(0x20), (eax));
                pc = 0x5DD79C;
                continue;
            }
            0x5DD79C => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x20)); fl_b = 0xA3;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5DD7D2; continue; }
                pc = 0x5DD7A5;
                continue;
            }
            0x5DD7A5 => {
                esi = self.m.r32(ebp.wrapping_sub(0x20));
                let addo = 0x15D;
                esi = esi.wrapping_add(0x15D);
                fl_a = esi; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DD7B4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e032d(&mut r) { self.gen_bt.push(0x5DD7B4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DD1DF, 0x5DD7B4);
                fl_a = eax & eax; fl_b = 0;
                edx = (edx & !0xFF) | (((self.m.r8(ebp.wrapping_sub(0x19)) as u32)) & 0xFF);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp.wrapping_sub(0x54), (eax));
                if fl_a == 0 { pc = 0x5DD7C9; continue; }
                pc = 0x5DD7BF;
                continue;
            }
            0x5DD7BF => {
                self.m.w32(ebp.wrapping_sub(0x24), (eax));
                self.m.w32(ebp.wrapping_sub(0x68), (esi));
                ebx = eax;
                pc = 0x5DD7D0;
                continue;
            }
            0x5DD7C9 => {
                self.m.w32(ebp.wrapping_sub(0x20), (0xA3));
                pc = 0x5DD7D0;
                continue;
            }
            0x5DD7D0 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DD7D2;
                continue;
            }
            0x5DD7D2 => {
                eax = self.m.r32(edi);
                let addo = 8;
                edi = edi.wrapping_add(8);
                fl_a = edi; fl_b = addo;
                self.m.w32(ebp.wrapping_sub(0x80), (eax));
                eax = self.m.r32(edi.wrapping_sub(4));
                self.m.w32(ebp.wrapping_sub(0x7C), (eax));
                eax = ebp.wrapping_sub(0x64);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x78)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (((edx & 0xFF) as u8 as i8 as i32) as u32);
                { let v = self.m.r32(ebp.wrapping_sub(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(0x2C), (edi));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x68)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x80);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(0x696B70); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DD804);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcb59(&mut r) { self.gen_bt.push(0x5DD804); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DD1DF, 0x5DD804);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DD807);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DD807); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DD1DF, 0x5DD807);
                edi = self.m.r32(ebp.wrapping_sub(0x18));
                let addo = 0x1C;
                esp = esp.wrapping_add(0x1C);
                fl_a = esp; fl_b = addo;
                edi = edi & 0x80;
                fl_a = edi; fl_b = 0;
                if fl_a == 0 { pc = 0x5DD82F; continue; }
                pc = 0x5DD815;
                continue;
            }
            0x5DD815 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x20)); fl_b = esi;
                if fl_a != fl_b { pc = 0x5DD82F; continue; }
                pc = 0x5DD81A;
                continue;
            }
            0x5DD81A => {
                eax = ebp.wrapping_sub(0x64);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(0x696B7C); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DD82A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcb59(&mut r) { self.gen_bt.push(0x5DD82A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DD1DF, 0x5DD82A);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DD82D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DD82D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DD1DF, 0x5DD82D);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5DD82F;
                continue;
            }
            0x5DD82F => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(0x19)) as u32)) & 0xFF); fl_b = ((0x67) & 0xFF);
                if fl_a != fl_b { pc = 0x5DD84E; continue; }
                pc = 0x5DD835;
                continue;
            }
            0x5DD835 => {
                fl_a = edi; fl_b = esi;
                if fl_a != fl_b { pc = 0x5DD84E; continue; }
                pc = 0x5DD839;
                continue;
            }
            0x5DD839 => {
                eax = ebp.wrapping_sub(0x64);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(0x696B78); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DD849);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcb59(&mut r) { self.gen_bt.push(0x5DD849); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DD1DF, 0x5DD849);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DD84C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DD84C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DD1DF, 0x5DD84C);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5DD84E;
                continue;
            }
            0x5DD84E => {
                fl_a = (((self.m.r8(ebx) as u32)) & 0xFF); fl_b = ((0x2D) & 0xFF);
                if fl_a != fl_b { pc = 0x5DD85E; continue; }
                pc = 0x5DD853;
                continue;
            }
            0x5DD853 => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x18)) | 0x100); self.m.w32(ebp.wrapping_sub(0x18), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 0;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x24), (ebx));
                pc = 0x5DD85E;
                continue;
            }
            0x5DD85E => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5DD6D6;
                continue;
            }
            0x5DD864 => {
                self.m.w32(ebp.wrapping_sub(0x20), (8));
                pc = 0x5DD86B;
                continue;
            }
            0x5DD86B => {
                self.m.w32(ebp.wrapping_sub(0x4C), (ecx));
                pc = 0x5DD891;
                continue;
            }
            0x5DD870 => {
                fl_a = eax; fl_b = 0x73;
                eax = eax.wrapping_sub(0x73);
                if fl_a == fl_b { pc = 0x5DD5E9; continue; }
                pc = 0x5DD879;
                continue;
            }
            0x5DD879 => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DD764; continue; }
                pc = 0x5DD881;
                continue;
            }
            0x5DD881 => {
                fl_a = eax; fl_b = 3;
                eax = eax.wrapping_sub(3);
                if fl_a != fl_b { pc = 0x5DD9E3; continue; }
                pc = 0x5DD88A;
                continue;
            }
            0x5DD88A => {
                self.m.w32(ebp.wrapping_sub(0x4C), (0x27));
                pc = 0x5DD891;
                continue;
            }
            0x5DD891 => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(0x18)) as u32) & 0x80) & 0xFF); fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x28), (0x10));
                if fl_a == 0 { pc = 0x5DD76B; continue; }
                pc = 0x5DD8A2;
                continue;
            }
            0x5DD8A2 => {
                eax = (eax & !0xFF) | (((self.m.r8(ebp.wrapping_sub(0x4C)) as u32)) & 0xFF);
                let addo = ((0x51) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF).wrapping_add(0x51)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = addo;
                self.m.w8(ebp.wrapping_sub(0x38), (0x30) as u8);
                self.m.w8(ebp.wrapping_sub(0x37), ((eax & 0xFF)) as u8);
                self.m.w32(ebp.wrapping_sub(0x3C), (2));
                pc = 0x5DD76B;
                continue;
            }
            0x5DD8BA => {
                fl_a = (((ecx & 0xFFFF) & 0x1000) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5DD777; continue; }
                pc = 0x5DD8C5;
                continue;
            }
            0x5DD8C5 => {
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                fl_a = (((ecx & 0xFF) & 0x20) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5DD8E2; continue; }
                pc = 0x5DD8CD;
                continue;
            }
            0x5DD8CD => {
                fl_a = (((ecx & 0xFF) & 0x40) & 0xFF); fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x2C), (edi));
                if fl_a == 0 { pc = 0x5DD8DB; continue; }
                pc = 0x5DD8D5;
                continue;
            }
            0x5DD8D5 => {
                eax = (((self.m.r16(edi.wrapping_sub(4)) as u32) as u16 as i16 as i32) as u32);
                pc = 0x5DD8DF;
                continue;
            }
            0x5DD8DB => {
                eax = (self.m.r16(edi.wrapping_sub(4)) as u32);
                pc = 0x5DD8DF;
                continue;
            }
            0x5DD8DF => {
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                pc = 0x5DD8F2;
                continue;
            }
            0x5DD8E2 => {
                fl_a = (((ecx & 0xFF) & 0x40) & 0xFF); fl_b = 0;
                eax = self.m.r32(edi.wrapping_sub(4));
                if fl_a == 0 { pc = 0x5DD8ED; continue; }
                pc = 0x5DD8EA;
                continue;
            }
            0x5DD8EA => {
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                pc = 0x5DD8EF;
                continue;
            }
            0x5DD8ED => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DD8EF;
                continue;
            }
            0x5DD8EF => {
                self.m.w32(ebp.wrapping_sub(0x2C), (edi));
                pc = 0x5DD8F2;
                continue;
            }
            0x5DD8F2 => {
                fl_a = (((ecx & 0xFF) & 0x40) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5DD90F; continue; }
                pc = 0x5DD8F7;
                continue;
            }
            0x5DD8F7 => {
                fl_a = edx; fl_b = esi;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5DD90F; continue; }
                pc = 0x5DD8FB;
                continue;
            }
            0x5DD8FB => {
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5DD901; continue; }
                pc = 0x5DD8FD;
                continue;
            }
            0x5DD8FD => {
                fl_a = eax; fl_b = esi;
                if fl_a >= fl_b { pc = 0x5DD90F; continue; }
                pc = 0x5DD901;
                continue;
            }
            0x5DD901 => {
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                edx = edx.wrapping_add(0).wrapping_add((fl_a < fl_b) as u32);
                fl_a = 0; fl_b = edx;
                edx = 0u32.wrapping_sub(edx);
                { let v = (self.m.r32(ebp.wrapping_sub(0x18)) | 0x100); self.m.w32(ebp.wrapping_sub(0x18), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 0;
                pc = 0x5DD90F;
                continue;
            }
            0x5DD90F => {
                fl_a = (((self.m.r16(ebp.wrapping_sub(0x18)) as u32) & 0x9000) & 0xFFFF); fl_b = 0;
                ebx = edx;
                edi = eax;
                if fl_a != 0 { pc = 0x5DD91D; continue; }
                pc = 0x5DD91B;
                continue;
            }
            0x5DD91B => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DD91D;
                continue;
            }
            0x5DD91D => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x20)); fl_b = 0;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5DD92C; continue; }
                pc = 0x5DD923;
                continue;
            }
            0x5DD923 => {
                self.m.w32(ebp.wrapping_sub(0x20), (1));
                pc = 0x5DD93D;
                continue;
            }
            0x5DD92C => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x18)) & 0xFFFFFFF7); self.m.w32(ebp.wrapping_sub(0x18), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 0;
                eax = 0x200;
                fl_a = self.m.r32(ebp.wrapping_sub(0x20)); fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5DD93D; continue; }
                pc = 0x5DD93A;
                continue;
            }
            0x5DD93A => {
                self.m.w32(ebp.wrapping_sub(0x20), (eax));
                pc = 0x5DD93D;
                continue;
            }
            0x5DD93D => {
                eax = edi;
                eax = eax | ebx;
                fl_a = eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5DD946; continue; }
                pc = 0x5DD943;
                continue;
            }
            0x5DD943 => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x3C)) & eax); self.m.w32(ebp.wrapping_sub(0x3C), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x3C)); fl_b = 0;
                pc = 0x5DD946;
                continue;
            }
            0x5DD946 => {
                esi = ebp.wrapping_add(0x1EB);
                pc = 0x5DD94C;
                continue;
            }
            0x5DD94C => {
                eax = self.m.r32(ebp.wrapping_sub(0x20));
                { let v = (self.m.r32(ebp.wrapping_sub(0x20)).wrapping_sub(1)); self.m.w32(ebp.wrapping_sub(0x20), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x20)); fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x5DD95C; continue; }
                pc = 0x5DD956;
                continue;
            }
            0x5DD956 => {
                eax = edi;
                eax = eax | ebx;
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DD980; continue; }
                pc = 0x5DD95C;
                continue;
            }
            0x5DD95C => {
                eax = self.m.r32(ebp.wrapping_sub(0x28));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DD969);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e5280(&mut r) { self.gen_bt.push(0x5DD969); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DD1DF, 0x5DD969);
                let addo = 0x30;
                ecx = ecx.wrapping_add(0x30);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 0x39;
                self.m.w32(ebp.wrapping_sub(0x68), (ebx));
                edi = eax;
                ebx = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5DD97B; continue; }
                pc = 0x5DD978;
                continue;
            }
            0x5DD978 => {
                let addo = self.m.r32(ebp.wrapping_sub(0x4C));
                ecx = ecx.wrapping_add(self.m.r32(ebp.wrapping_sub(0x4C)));
                fl_a = ecx; fl_b = addo;
                pc = 0x5DD97B;
                continue;
            }
            0x5DD97B => {
                self.m.w8(esi, ((ecx & 0xFF)) as u8);
                esi = esi.wrapping_sub(1);
                fl_a = esi; fl_b = 0;
                pc = 0x5DD94C;
                continue;
            }
            0x5DD980 => {
                eax = ebp.wrapping_add(0x1EB);
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                fl_a = (((self.m.r16(ebp.wrapping_sub(0x18)) as u32) & 0x200) & 0xFFFF); fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x28), (eax));
                self.m.w32(ebp.wrapping_sub(0x24), (esi));
                if fl_a == 0 { pc = 0x5DD9E3; continue; }
                pc = 0x5DD997;
                continue;
            }
            0x5DD997 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DD9A2; continue; }
                pc = 0x5DD99B;
                continue;
            }
            0x5DD99B => {
                ecx = esi;
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = ((0x30) & 0xFF);
                if fl_a == fl_b { pc = 0x5DD9E3; continue; }
                pc = 0x5DD9A2;
                continue;
            }
            0x5DD9A2 => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x24)).wrapping_sub(1)); self.m.w32(ebp.wrapping_sub(0x24), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x24)); fl_b = 0;
                ecx = self.m.r32(ebp.wrapping_sub(0x24));
                self.m.w8(ecx, (0x30) as u8);
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x5DD9E0;
                continue;
            }
            0x5DD9AE => {
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                fl_a = (((self.m.r16(eax) as u32)) & 0xFFFF); fl_b = (((esi & 0xFFFF)) & 0xFFFF);
                if fl_a == fl_b { pc = 0x5DD9BA; continue; }
                pc = 0x5DD9B4;
                continue;
            }
            0x5DD9B4 => {
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x5DD9B6;
                continue;
            }
            0x5DD9B6 => {
                fl_a = ecx; fl_b = esi;
                if fl_a != fl_b { pc = 0x5DD9AE; continue; }
                pc = 0x5DD9BA;
                continue;
            }
            0x5DD9BA => {
                fl_a = eax; fl_b = self.m.r32(ebp.wrapping_sub(0x24));
                eax = eax.wrapping_sub(self.m.r32(ebp.wrapping_sub(0x24)));
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                pc = 0x5DD9E0;
                continue;
            }
            0x5DD9C1 => {
                fl_a = edi; fl_b = esi;
                if fl_a != fl_b { pc = 0x5DD9CD; continue; }
                pc = 0x5DD9C5;
                continue;
            }
            0x5DD9C5 => {
                eax = self.m.r32(0x696530);
                self.m.w32(ebp.wrapping_sub(0x24), (eax));
                pc = 0x5DD9CD;
                continue;
            }
            0x5DD9CD => {
                eax = self.m.r32(ebp.wrapping_sub(0x24));
                pc = 0x5DD9D9;
                continue;
            }
            0x5DD9D2 => {
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5DD9DD; continue; }
                pc = 0x5DD9D8;
                continue;
            }
            0x5DD9D8 => {
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x5DD9D9;
                continue;
            }
            0x5DD9D9 => {
                fl_a = ecx; fl_b = esi;
                if fl_a != fl_b { pc = 0x5DD9D2; continue; }
                pc = 0x5DD9DD;
                continue;
            }
            0x5DD9DD => {
                fl_a = eax; fl_b = self.m.r32(ebp.wrapping_sub(0x24));
                eax = eax.wrapping_sub(self.m.r32(ebp.wrapping_sub(0x24)));
                pc = 0x5DD9E0;
                continue;
            }
            0x5DD9E0 => {
                self.m.w32(ebp.wrapping_sub(0x28), (eax));
                pc = 0x5DD9E3;
                continue;
            }
            0x5DD9E3 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x50)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5DDAE8; continue; }
                pc = 0x5DD9ED;
                continue;
            }
            0x5DD9ED => {
                eax = self.m.r32(ebp.wrapping_sub(0x18));
                fl_a = (((eax & 0xFF) & 0x40) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5DDA19; continue; }
                pc = 0x5DD9F4;
                continue;
            }
            0x5DD9F4 => {
                fl_a = (((eax & 0xFFFF) & 0x100) & 0xFFFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5DDA00; continue; }
                pc = 0x5DD9FA;
                continue;
            }
            0x5DD9FA => {
                self.m.w8(ebp.wrapping_sub(0x38), (0x2D) as u8);
                pc = 0x5DDA12;
                continue;
            }
            0x5DDA00 => {
                fl_a = (((eax & 0xFF) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5DDA0A; continue; }
                pc = 0x5DDA04;
                continue;
            }
            0x5DDA04 => {
                self.m.w8(ebp.wrapping_sub(0x38), (0x2B) as u8);
                pc = 0x5DDA12;
                continue;
            }
            0x5DDA0A => {
                fl_a = (((eax & 0xFF) & 2) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5DDA19; continue; }
                pc = 0x5DDA0E;
                continue;
            }
            0x5DDA0E => {
                self.m.w8(ebp.wrapping_sub(0x38), (0x20) as u8);
                pc = 0x5DDA12;
                continue;
            }
            0x5DDA12 => {
                self.m.w32(ebp.wrapping_sub(0x3C), (1));
                pc = 0x5DDA19;
                continue;
            }
            0x5DDA19 => {
                ebx = self.m.r32(ebp.wrapping_sub(0x40));
                fl_a = ebx; fl_b = self.m.r32(ebp.wrapping_sub(0x28));
                ebx = ebx.wrapping_sub(self.m.r32(ebp.wrapping_sub(0x28)));
                fl_a = ebx; fl_b = self.m.r32(ebp.wrapping_sub(0x3C));
                ebx = ebx.wrapping_sub(self.m.r32(ebp.wrapping_sub(0x3C)));
                fl_a = (((self.m.r8(ebp.wrapping_sub(0x18)) as u32) & 0xC) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5DDA39; continue; }
                pc = 0x5DDA28;
                continue;
            }
            0x5DDA28 => {
                { let v = self.m.r32(ebp.wrapping_sub(0x30)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x34);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DDA36);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ddcab(&mut r) { self.gen_bt.push(0x5DDA36); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DD1DF, 0x5DDA36);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x5DDA39;
                continue;
            }
            0x5DDA39 => {
                { let v = self.m.r32(ebp.wrapping_sub(0x3C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_sub(0x30));
                eax = ebp.wrapping_sub(0x34);
                ecx = ebp.wrapping_sub(0x38);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DDA4A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dd195(&mut r) { self.gen_bt.push(0x5DDA4A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DD1DF, 0x5DDA4A);
                fl_a = (((self.m.r8(ebp.wrapping_sub(0x18)) as u32) & 8) & 0xFF); fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x5DDA66; continue; }
                pc = 0x5DDA51;
                continue;
            }
            0x5DDA51 => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(0x18)) as u32) & 4) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5DDA66; continue; }
                pc = 0x5DDA57;
                continue;
            }
            0x5DDA57 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x30; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x34);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DDA63);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ddcab(&mut r) { self.gen_bt.push(0x5DDA63); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DD1DF, 0x5DDA63);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x5DDA66;
                continue;
            }
            0x5DDA66 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x44)); fl_b = 0;
                eax = self.m.r32(ebp.wrapping_sub(0x28));
                if fl_a == fl_b { pc = 0x5DDAC0; continue; }
                pc = 0x5DDA6F;
                continue;
            }
            0x5DDA6F => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5DDAC0; continue; }
                pc = 0x5DDA73;
                continue;
            }
            0x5DDA73 => {
                esi = self.m.r32(ebp.wrapping_sub(0x24));
                self.m.w32(ebp.wrapping_sub(0x68), (eax));
                pc = 0x5DDA79;
                continue;
            }
            0x5DDA79 => {
                eax = (self.m.r16(esi) as u32);
                { let v = (self.m.r32(ebp.wrapping_sub(0x68)).wrapping_sub(1)); self.m.w32(ebp.wrapping_sub(0x68), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x68)); fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_add(0x1EC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x70);
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DDA94);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ea97c(&mut r) { self.gen_bt.push(0x5DDA94); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DD1DF, 0x5DDA94);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5DDABA; continue; }
                pc = 0x5DDA9B;
                continue;
            }
            0x5DDA9B => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x70)); fl_b = eax;
                if fl_a == fl_b { pc = 0x5DDABA; continue; }
                pc = 0x5DDAA0;
                continue;
            }
            0x5DDAA0 => {
                { let v = self.m.r32(ebp.wrapping_sub(0x70)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x34);
                ecx = ebp.wrapping_add(0x1EC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DDAB1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dd195(&mut r) { self.gen_bt.push(0x5DDAB1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DD1DF, 0x5DDAB1);
                fl_a = self.m.r32(ebp.wrapping_sub(0x68)); fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a != fl_b { pc = 0x5DDA79; continue; }
                pc = 0x5DDAB8;
                continue;
            }
            0x5DDAB8 => {
                pc = 0x5DDACD;
                continue;
            }
            0x5DDABA => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x34)) | 0xFFFFFFFF); self.m.w32(ebp.wrapping_sub(0x34), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x34)); fl_b = 0;
                pc = 0x5DDACD;
                continue;
            }
            0x5DDAC0 => {
                ecx = self.m.r32(ebp.wrapping_sub(0x24));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x34);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DDACC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dd195(&mut r) { self.gen_bt.push(0x5DDACC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DD1DF, 0x5DDACC);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5DDACD;
                continue;
            }
            0x5DDACD => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x34)); fl_b = 0;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5DDAE8; continue; }
                pc = 0x5DDAD3;
                continue;
            }
            0x5DDAD3 => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(0x18)) as u32) & 4) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5DDAE8; continue; }
                pc = 0x5DDAD9;
                continue;
            }
            0x5DDAD9 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x34);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DDAE5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ddcab(&mut r) { self.gen_bt.push(0x5DDAE5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DD1DF, 0x5DDAE5);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x5DDAE8;
                continue;
            }
            0x5DDAE8 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x54)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5DDAFB; continue; }
                pc = 0x5DDAEE;
                continue;
            }
            0x5DDAEE => {
                { let v = self.m.r32(ebp.wrapping_sub(0x54)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DDAF6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5DDAF6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DD1DF, 0x5DDAF6);
                { let v = (self.m.r32(ebp.wrapping_sub(0x54)) & 0); self.m.w32(ebp.wrapping_sub(0x54), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x54)); fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5DDAFB;
                continue;
            }
            0x5DDAFB => {
                ebx = self.m.r32(ebp.wrapping_sub(0x48));
                eax = (eax & !0xFF) | (((self.m.r8(ebx) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(ebp.wrapping_sub(0x19), ((eax & 0xFF)) as u8);
                if fl_a == 0 { pc = 0x5DDB2B; continue; }
                pc = 0x5DDB07;
                continue;
            }
            0x5DDB07 => {
                ecx = self.m.r32(ebp.wrapping_sub(0x74));
                edi = self.m.r32(ebp.wrapping_sub(0x2C));
                edx = (edx & !0xFF) | (((eax & 0xFF)) & 0xFF);
                pc = 0x5DD33D;
                continue;
            }
            0x5DDB14 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DDB19);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5DDB19); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DD1DF, 0x5DDB19);
                self.m.w32(eax, (0x16));
                eax = 0;
                fl_a = 0; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5DD24F;
                continue;
            }
            0x5DDB2B => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(0x58)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5DDB38; continue; }
                pc = 0x5DDB31;
                continue;
            }
            0x5DDB31 => {
                eax = self.m.r32(ebp.wrapping_sub(0x5C));
                { let v = (self.m.r32(eax.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(eax.wrapping_add(0x70), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5DDB38;
                continue;
            }
            0x5DDB38 => {
                eax = self.m.r32(ebp.wrapping_sub(0x34));
                pc = 0x5DDB3B;
                continue;
            }
            0x5DDB3B => {
                ecx = self.m.r32(ebp.wrapping_add(0x1F4));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = ecx ^ ebp;
                fl_a = ecx; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DDB4B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d956b(&mut r) { self.gen_bt.push(0x5DDB4B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DD1DF, 0x5DDB4B);
                let addo = 0x1F8;
                ebp = ebp.wrapping_add(0x1F8);
                fl_a = ebp; fl_b = addo;
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5ddbf0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ddbf0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5DDBF0, 0);
        let mut pc = 0x5DDBF0u32;
        loop {
            match pc {
            0x5DDBF0 => {
                edx = self.m.r32(esp.wrapping_add(4));
                ecx = self.m.r32(esp.wrapping_add(8));
                fl_a = edx & 3; fl_b = 0;
                if fl_a != 0 { pc = 0x5DDC3C; continue; }
                pc = 0x5DDC00;
                continue;
            }
            0x5DDC00 => {
                eax = self.m.r32(edx);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = (((self.m.r8(ecx) as u32)) & 0xFF);
                if fl_a != fl_b { pc = 0x5DDC34; continue; }
                pc = 0x5DDC06;
                continue;
            }
            0x5DDC06 => {
                eax = (eax & !0xFF) | (((eax & 0xFF) | (eax & 0xFF)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5DDC30; continue; }
                pc = 0x5DDC0A;
                continue;
            }
            0x5DDC0A => {
                fl_a = ((((eax >> 8) & 0xFF)) & 0xFF); fl_b = (((self.m.r8(ecx.wrapping_add(1)) as u32)) & 0xFF);
                if fl_a != fl_b { pc = 0x5DDC34; continue; }
                pc = 0x5DDC0F;
                continue;
            }
            0x5DDC0F => {
                eax = (eax & !0xFF00) | (((((eax >> 8) & 0xFF) | ((eax >> 8) & 0xFF)) & 0xFF) << 8);
                fl_a = ((((eax >> 8) & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5DDC30; continue; }
                pc = 0x5DDC13;
                continue;
            }
            0x5DDC13 => {
                fl_c = (eax >> (16 - 1)) & 1;
                eax = (eax >> (0x10 & 31));
                fl_a = eax; fl_b = 0;
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = (((self.m.r8(ecx.wrapping_add(2)) as u32)) & 0xFF);
                if fl_a != fl_b { pc = 0x5DDC34; continue; }
                pc = 0x5DDC1B;
                continue;
            }
            0x5DDC1B => {
                eax = (eax & !0xFF) | (((eax & 0xFF) | (eax & 0xFF)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5DDC30; continue; }
                pc = 0x5DDC1F;
                continue;
            }
            0x5DDC1F => {
                fl_a = ((((eax >> 8) & 0xFF)) & 0xFF); fl_b = (((self.m.r8(ecx.wrapping_add(3)) as u32)) & 0xFF);
                if fl_a != fl_b { pc = 0x5DDC34; continue; }
                pc = 0x5DDC24;
                continue;
            }
            0x5DDC24 => {
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                eax = (eax & !0xFF00) | (((((eax >> 8) & 0xFF) | ((eax >> 8) & 0xFF)) & 0xFF) << 8);
                fl_a = ((((eax >> 8) & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5DDC00; continue; }
                pc = 0x5DDC2E;
                continue;
            }
            0x5DDC2E => {
                pc = 0x5DDC30;
                continue;
            }
            0x5DDC30 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5DDC34 => {
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                fl_c = ((eax as u64) >> (32 - 1)) as u32 & 1;
                eax = eax.wrapping_shl(1 & 31);
                fl_a = eax; fl_b = 0;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5DDC3C => {
                fl_a = edx & 1; fl_b = 0;
                if fl_a == 0 { pc = 0x5DDC5C; continue; }
                pc = 0x5DDC44;
                continue;
            }
            0x5DDC44 => {
                eax = (eax & !0xFF) | (((self.m.r8(edx) as u32)) & 0xFF);
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = (((self.m.r8(ecx) as u32)) & 0xFF);
                if fl_a != fl_b { pc = 0x5DDC34; continue; }
                pc = 0x5DDC4D;
                continue;
            }
            0x5DDC4D => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                eax = (eax & !0xFF) | (((eax & 0xFF) | (eax & 0xFF)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5DDC30; continue; }
                pc = 0x5DDC54;
                continue;
            }
            0x5DDC54 => {
                fl_a = edx & 2; fl_b = 0;
                if fl_a == 0 { pc = 0x5DDC00; continue; }
                pc = 0x5DDC5C;
                continue;
            }
            0x5DDC5C => {
                eax = (eax & !0xFFFF) | (((self.m.r16(edx) as u32)) & 0xFFFF);
                let addo = 2;
                edx = edx.wrapping_add(2);
                fl_a = edx; fl_b = addo;
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = (((self.m.r8(ecx) as u32)) & 0xFF);
                if fl_a != fl_b { pc = 0x5DDC34; continue; }
                pc = 0x5DDC66;
                continue;
            }
            0x5DDC66 => {
                eax = (eax & !0xFF) | (((eax & 0xFF) | (eax & 0xFF)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5DDC30; continue; }
                pc = 0x5DDC6A;
                continue;
            }
            0x5DDC6A => {
                fl_a = ((((eax >> 8) & 0xFF)) & 0xFF); fl_b = (((self.m.r8(ecx.wrapping_add(1)) as u32)) & 0xFF);
                if fl_a != fl_b { pc = 0x5DDC34; continue; }
                pc = 0x5DDC6F;
                continue;
            }
            0x5DDC6F => {
                eax = (eax & !0xFF00) | (((((eax >> 8) & 0xFF) | ((eax >> 8) & 0xFF)) & 0xFF) << 8);
                fl_a = ((((eax >> 8) & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5DDC30; continue; }
                pc = 0x5DDC73;
                continue;
            }
            0x5DDC73 => {
                let addo = 2;
                ecx = ecx.wrapping_add(2);
                fl_a = ecx; fl_b = addo;
                pc = 0x5DDC00;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5ddc78 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ddc78(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5DDC78, 0);
        let mut pc = 0x5DDC78u32;
        loop {
            match pc {
            0x5DDC78 => {
                fl_a = (((self.m.r8(ecx.wrapping_add(0xC)) as u32) & 0x40) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5DDC84; continue; }
                pc = 0x5DDC7E;
                continue;
            }
            0x5DDC7E => {
                fl_a = self.m.r32(ecx.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5DDCA8; continue; }
                pc = 0x5DDC84;
                continue;
            }
            0x5DDC84 => {
                { let v = (self.m.r32(ecx.wrapping_add(4)).wrapping_sub(1)); self.m.w32(ecx.wrapping_add(4), v); }
                fl_a = self.m.r32(ecx.wrapping_add(4)); fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x5DDC94; continue; }
                pc = 0x5DDC89;
                continue;
            }
            0x5DDC89 => {
                edx = self.m.r32(ecx);
                self.m.w8(edx, ((eax & 0xFF)) as u8);
                { let v = (self.m.r32(ecx).wrapping_add(1)); self.m.w32(ecx, v); }
                fl_a = self.m.r32(ecx); fl_b = 0;
                eax = (eax & 0xFF);
                pc = 0x5DDCA0;
                continue;
            }
            0x5DDC94 => {
                eax = (((eax & 0xFF) as u8 as i8 as i32) as u32);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DDC9E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dd035(&mut r) { self.gen_bt.push(0x5DDC9E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DDC78, 0x5DDC9E);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5DDCA0;
                continue;
            }
            0x5DDCA0 => {
                fl_a = eax; fl_b = 0xFFFFFFFF;
                if fl_a != fl_b { pc = 0x5DDCA8; continue; }
                pc = 0x5DDCA5;
                continue;
            }
            0x5DDCA5 => {
                { let v = (self.m.r32(esi) | eax); self.m.w32(esi, v); }
                fl_a = self.m.r32(esi); fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5DDCA8 => {
                { let v = (self.m.r32(esi).wrapping_add(1)); self.m.w32(esi, v); }
                fl_a = self.m.r32(esi); fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5ddcab (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ddcab(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5DDCAB, 0);
        let mut pc = 0x5DDCABu32;
        loop {
            match pc {
            0x5DDCAB => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                pc = 0x5DDCC6;
                continue;
            }
            0x5DDCB3 => {
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                eax = (eax & !0xFF) | (((self.m.r8(ebp.wrapping_add(8)) as u32)) & 0xFF);
                { let v = (self.m.r32(ebp.wrapping_add(0xC)).wrapping_sub(1)); self.m.w32(ebp.wrapping_add(0xC), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DDCC1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ddc78(&mut r) { self.gen_bt.push(0x5DDCC1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DDCAB, 0x5DDCC1);
                fl_a = self.m.r32(esi); fl_b = 0xFFFFFFFF;
                if fl_a == fl_b { pc = 0x5DDCCC; continue; }
                pc = 0x5DDCC6;
                continue;
            }
            0x5DDCC6 => {
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = 0;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5DDCB3; continue; }
                pc = 0x5DDCCC;
                continue;
            }
            0x5DDCCC => {
                esi = self.m.r32(esp);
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

    /// WA 0x5ddccf (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ddccf(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5DDCCF, 0);
        let mut pc = 0x5DDCCFu32;
        loop {
            match pc {
            0x5DDCCF => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp.wrapping_sub(0x1F8);
                fl_a = esp; fl_b = 0x278;
                esp = esp.wrapping_sub(0x278);
                eax = self.m.r32(0x696330);
                eax = eax ^ ebp;
                fl_a = eax; fl_b = 0;
                self.m.w32(ebp.wrapping_add(0x1F4), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x200));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ebp.wrapping_add(0x204));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0;
                fl_a = 0; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_add(0x20C));
                { let v = self.m.r32(ebp.wrapping_add(0x208)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(0x5C);
                self.m.w32(ebp.wrapping_sub(0x30), (eax));
                self.m.w32(ebp.wrapping_sub(0x2C), (edi));
                self.m.w32(ebp.wrapping_sub(0x64), (esi));
                self.m.w32(ebp.wrapping_sub(0x18), (esi));
                self.m.w32(ebp.wrapping_sub(0x40), (esi));
                self.m.w32(ebp.wrapping_sub(0x20), (esi));
                self.m.w32(ebp.wrapping_sub(0x3C), (esi));
                self.m.w32(ebp.wrapping_sub(0x68), (esi));
                self.m.w32(ebp.wrapping_sub(0x44), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DDD2A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1803(&mut r) { self.gen_bt.push(0x5DDD2A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DDCCF, 0x5DDD2A);
                fl_a = self.m.r32(ebp.wrapping_sub(0x30)); fl_b = esi;
                if fl_a != fl_b { pc = 0x5DDD5C; continue; }
                pc = 0x5DDD2F;
                continue;
            }
            0x5DDD2F => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DDD34);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5DDD34); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DDCCF, 0x5DDD34);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x16));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5DDD3F;
                continue;
            }
            0x5DDD3F => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DDD44);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5DDD44); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DDCCF, 0x5DDD44);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                fl_a = (((self.m.r8(ebp.wrapping_sub(0x50)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5DDD54; continue; }
                pc = 0x5DDD4D;
                continue;
            }
            0x5DDD4D => {
                eax = self.m.r32(ebp.wrapping_sub(0x54));
                { let v = (self.m.r32(eax.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(eax.wrapping_add(0x70), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5DDD54;
                continue;
            }
            0x5DDD54 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5DE646;
                continue;
            }
            0x5DDD5C => {
                eax = self.m.r32(ebp.wrapping_sub(0x30));
                fl_a = (((self.m.r8(eax.wrapping_add(0xC)) as u32) & 0x40) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5DDE0D; continue; }
                pc = 0x5DDD69;
                continue;
            }
            0x5DDD69 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DDD6F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d5155(&mut r) { self.gen_bt.push(0x5DDD6F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DDCCF, 0x5DDD6F);
                fl_a = eax; fl_b = 0xFFFFFFFF;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == fl_b { pc = 0x5DDDAB; continue; }
                pc = 0x5DDD75;
                continue;
            }
            0x5DDD75 => {
                { let v = self.m.r32(ebp.wrapping_sub(0x30)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DDD7D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d5155(&mut r) { self.gen_bt.push(0x5DDD7D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DDCCF, 0x5DDD7D);
                fl_a = eax; fl_b = 0xFFFFFFFE;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == fl_b { pc = 0x5DDDAB; continue; }
                pc = 0x5DDD83;
                continue;
            }
            0x5DDD83 => {
                { let v = self.m.r32(ebp.wrapping_sub(0x30)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DDD8B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d5155(&mut r) { self.gen_bt.push(0x5DDD8B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DDCCF, 0x5DDD8B);
                { let v = self.m.r32(ebp.wrapping_sub(0x30)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((eax as i32) >> (5 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (5 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                esi = eax.wrapping_mul(4).wrapping_add(0x8C3000);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DDD9D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d5155(&mut r) { self.gen_bt.push(0x5DDD9D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DDCCF, 0x5DDD9D);
                eax = eax & 0x1F;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_mul(0x38);
                let addo = self.m.r32(esi);
                eax = eax.wrapping_add(self.m.r32(esi));
                fl_a = eax; fl_b = addo;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DDDB0;
                continue;
            }
            0x5DDDAB => {
                eax = 0x696D30;
                pc = 0x5DDDB0;
                continue;
            }
            0x5DDDB0 => {
                fl_a = (((self.m.r8(eax.wrapping_add(0x24)) as u32) & 0x7F) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5DDD2F; continue; }
                pc = 0x5DDDBA;
                continue;
            }
            0x5DDDBA => {
                { let v = self.m.r32(ebp.wrapping_sub(0x30)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DDDC2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d5155(&mut r) { self.gen_bt.push(0x5DDDC2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DDCCF, 0x5DDDC2);
                fl_a = eax; fl_b = 0xFFFFFFFF;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == fl_b { pc = 0x5DDDFE; continue; }
                pc = 0x5DDDC8;
                continue;
            }
            0x5DDDC8 => {
                { let v = self.m.r32(ebp.wrapping_sub(0x30)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DDDD0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d5155(&mut r) { self.gen_bt.push(0x5DDDD0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DDCCF, 0x5DDDD0);
                fl_a = eax; fl_b = 0xFFFFFFFE;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == fl_b { pc = 0x5DDDFE; continue; }
                pc = 0x5DDDD6;
                continue;
            }
            0x5DDDD6 => {
                { let v = self.m.r32(ebp.wrapping_sub(0x30)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DDDDE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d5155(&mut r) { self.gen_bt.push(0x5DDDDE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DDCCF, 0x5DDDDE);
                { let v = self.m.r32(ebp.wrapping_sub(0x30)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((eax as i32) >> (5 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (5 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                esi = eax.wrapping_mul(4).wrapping_add(0x8C3000);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DDDF0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d5155(&mut r) { self.gen_bt.push(0x5DDDF0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DDCCF, 0x5DDDF0);
                eax = eax & 0x1F;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_mul(0x38);
                let addo = self.m.r32(esi);
                eax = eax.wrapping_add(self.m.r32(esi));
                fl_a = eax; fl_b = addo;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DDE03;
                continue;
            }
            0x5DDDFE => {
                eax = 0x696D30;
                pc = 0x5DDE03;
                continue;
            }
            0x5DDE03 => {
                fl_a = (((self.m.r8(eax.wrapping_add(0x24)) as u32) & 0x80) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5DDD2F; continue; }
                pc = 0x5DDE0D;
                continue;
            }
            0x5DDE0D => {
                fl_a = ebx; fl_b = esi;
                if fl_a == fl_b { pc = 0x5DDD2F; continue; }
                pc = 0x5DDE15;
                continue;
            }
            0x5DDE15 => {
                edx = (edx & !0xFF) | (((self.m.r8(ebx) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x34), (esi));
                self.m.w32(ebp.wrapping_sub(0x28), (esi));
                self.m.w32(ebp.wrapping_sub(0x48), (esi));
                self.m.w32(ebp.wrapping_sub(0x60), (esi));
                self.m.w8(ebp.wrapping_sub(0x19), ((edx & 0xFF)) as u8);
                if fl_a == 0 { pc = 0x5DE636; continue; }
                pc = 0x5DDE2E;
                continue;
            }
            0x5DDE2E => {
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = 0;
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_sub(0x34)); fl_b = eax;
                self.m.w32(ebp.wrapping_sub(0x4C), (ebx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5DE625; continue; }
                pc = 0x5DDE3D;
                continue;
            }
            0x5DDE3D => {
                ecx = (ecx & !0xFF) | (((edx & 0xFF)) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = ((0x20) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_sub(0x20)) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = ((0x58) & 0xFF);
                if fl_a > fl_b { pc = 0x5DDE54; continue; }
                pc = 0x5DDE47;
                continue;
            }
            0x5DDE47 => {
                eax = (((edx & 0xFF) as u8 as i8 as i32) as u32);
                eax = (self.m.r8(eax.wrapping_add(0x61F3C8)) as u32);
                eax = eax & 0xF;
                fl_a = eax; fl_b = 0;
                pc = 0x5DDE54;
                continue;
            }
            0x5DDE54 => {
                ecx = self.m.r32(ebp.wrapping_sub(0x48));
                eax = eax.wrapping_mul(9);
                eax = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x61F3E8)) as u32);
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (eax >> (4 - 1)) & 1;
                eax = (eax >> (4 & 31));
                fl_a = eax; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = eax; fl_b = esi;
                self.m.w32(ebp.wrapping_sub(0x48), (eax));
                if fl_a == fl_b { pc = 0x5DE60E; continue; }
                pc = 0x5DDE73;
                continue;
            }
            0x5DDE73 => {
                { let v = 7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = eax; fl_b = ecx;
                if fl_a > fl_b { pc = 0x5DE5F8; continue; }
                pc = 0x5DDE7E;
                continue;
            }
            0x5DDE7E => {
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x5DE65F));
                continue;
            }
            0x5DDE85 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                { let v = (self.m.r32(ebp.wrapping_sub(0x20)) | 0xFFFFFFFF); self.m.w32(ebp.wrapping_sub(0x20), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x20)); fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x74), (eax));
                self.m.w32(ebp.wrapping_sub(0x68), (eax));
                self.m.w32(ebp.wrapping_sub(0x40), (eax));
                self.m.w32(ebp.wrapping_sub(0x3C), (eax));
                self.m.w32(ebp.wrapping_sub(0x18), (eax));
                self.m.w32(ebp.wrapping_sub(0x44), (eax));
                pc = 0x5DE5F8;
                continue;
            }
            0x5DDEA2 => {
                eax = (((edx & 0xFF) as u8 as i8 as i32) as u32);
                fl_a = eax; fl_b = 0x20;
                eax = eax.wrapping_sub(0x20);
                if fl_a == fl_b { pc = 0x5DDEE6; continue; }
                pc = 0x5DDEAA;
                continue;
            }
            0x5DDEAA => {
                fl_a = eax; fl_b = 3;
                eax = eax.wrapping_sub(3);
                if fl_a == fl_b { pc = 0x5DDEDA; continue; }
                pc = 0x5DDEAF;
                continue;
            }
            0x5DDEAF => {
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                if fl_a == fl_b { pc = 0x5DDED1; continue; }
                pc = 0x5DDEB3;
                continue;
            }
            0x5DDEB3 => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DDEC8; continue; }
                pc = 0x5DDEB7;
                continue;
            }
            0x5DDEB7 => {
                fl_a = eax; fl_b = 3;
                eax = eax.wrapping_sub(3);
                if fl_a != fl_b { pc = 0x5DE5F8; continue; }
                pc = 0x5DDEC0;
                continue;
            }
            0x5DDEC0 => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x18)) | esi); self.m.w32(ebp.wrapping_sub(0x18), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 0;
                pc = 0x5DE5F8;
                continue;
            }
            0x5DDEC8 => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x18)) | 4); self.m.w32(ebp.wrapping_sub(0x18), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 0;
                pc = 0x5DE5F8;
                continue;
            }
            0x5DDED1 => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x18)) | 1); self.m.w32(ebp.wrapping_sub(0x18), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 0;
                pc = 0x5DE5F8;
                continue;
            }
            0x5DDEDA => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x18)) | 0x80); self.m.w32(ebp.wrapping_sub(0x18), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 0;
                pc = 0x5DE5F8;
                continue;
            }
            0x5DDEE6 => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x18)) | 2); self.m.w32(ebp.wrapping_sub(0x18), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 0;
                pc = 0x5DE5F8;
                continue;
            }
            0x5DDEEF => {
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = ((0x2A) & 0xFF);
                if fl_a != fl_b { pc = 0x5DDF14; continue; }
                pc = 0x5DDEF4;
                continue;
            }
            0x5DDEF4 => {
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                self.m.w32(ebp.wrapping_sub(0x2C), (edi));
                edi = self.m.r32(edi.wrapping_sub(4));
                fl_a = edi & edi; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x40), (edi));
                if (fl_a as i32) >= 0 { pc = 0x5DE5F8; continue; }
                pc = 0x5DDF08;
                continue;
            }
            0x5DDF08 => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x18)) | 4); self.m.w32(ebp.wrapping_sub(0x18), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 0;
                fl_a = 0; fl_b = self.m.r32(ebp.wrapping_sub(0x40));
                { let v = (0u32.wrapping_sub(self.m.r32(ebp.wrapping_sub(0x40)))); self.m.w32(ebp.wrapping_sub(0x40), v); }
                pc = 0x5DE5F8;
                continue;
            }
            0x5DDF14 => {
                eax = self.m.r32(ebp.wrapping_sub(0x40));
                eax = eax.wrapping_mul(0xA);
                ecx = (((edx & 0xFF) as u8 as i8 as i32) as u32);
                eax = eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(0x30);
                self.m.w32(ebp.wrapping_sub(0x40), (eax));
                pc = 0x5DE5F8;
                continue;
            }
            0x5DDF29 => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x20)) & 0); self.m.w32(ebp.wrapping_sub(0x20), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x20)); fl_b = 0;
                pc = 0x5DE5F8;
                continue;
            }
            0x5DDF32 => {
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = ((0x2A) & 0xFF);
                if fl_a != fl_b { pc = 0x5DDF54; continue; }
                pc = 0x5DDF37;
                continue;
            }
            0x5DDF37 => {
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                self.m.w32(ebp.wrapping_sub(0x2C), (edi));
                edi = self.m.r32(edi.wrapping_sub(4));
                fl_a = edi & edi; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x20), (edi));
                if (fl_a as i32) >= 0 { pc = 0x5DE5F8; continue; }
                pc = 0x5DDF4B;
                continue;
            }
            0x5DDF4B => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x20)) | 0xFFFFFFFF); self.m.w32(ebp.wrapping_sub(0x20), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x20)); fl_b = 0;
                pc = 0x5DE5F8;
                continue;
            }
            0x5DDF54 => {
                eax = self.m.r32(ebp.wrapping_sub(0x20));
                eax = eax.wrapping_mul(0xA);
                ecx = (((edx & 0xFF) as u8 as i8 as i32) as u32);
                eax = eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(0x30);
                self.m.w32(ebp.wrapping_sub(0x20), (eax));
                pc = 0x5DE5F8;
                continue;
            }
            0x5DDF69 => {
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = ((0x49) & 0xFF);
                if fl_a == fl_b { pc = 0x5DDFB4; continue; }
                pc = 0x5DDF6E;
                continue;
            }
            0x5DDF6E => {
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = ((0x68) & 0xFF);
                if fl_a == fl_b { pc = 0x5DDFAB; continue; }
                pc = 0x5DDF73;
                continue;
            }
            0x5DDF73 => {
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = ((0x6C) & 0xFF);
                if fl_a == fl_b { pc = 0x5DDF8D; continue; }
                pc = 0x5DDF78;
                continue;
            }
            0x5DDF78 => {
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = ((0x77) & 0xFF);
                if fl_a != fl_b { pc = 0x5DE5F8; continue; }
                pc = 0x5DDF81;
                continue;
            }
            0x5DDF81 => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x18)) | 0x800); self.m.w32(ebp.wrapping_sub(0x18), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 0;
                pc = 0x5DE5F8;
                continue;
            }
            0x5DDF8D => {
                fl_a = (((self.m.r8(ebx) as u32)) & 0xFF); fl_b = ((0x6C) & 0xFF);
                if fl_a != fl_b { pc = 0x5DDFA2; continue; }
                pc = 0x5DDF92;
                continue;
            }
            0x5DDF92 => {
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = 0;
                { let v = (self.m.r32(ebp.wrapping_sub(0x18)) | 0x1000); self.m.w32(ebp.wrapping_sub(0x18), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x4C), (ebx));
                pc = 0x5DE5F8;
                continue;
            }
            0x5DDFA2 => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x18)) | 0x10); self.m.w32(ebp.wrapping_sub(0x18), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 0;
                pc = 0x5DE5F8;
                continue;
            }
            0x5DDFAB => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x18)) | 0x20); self.m.w32(ebp.wrapping_sub(0x18), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 0;
                pc = 0x5DE5F8;
                continue;
            }
            0x5DDFB4 => {
                eax = (eax & !0xFF) | (((self.m.r8(ebx) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x36) & 0xFF);
                if fl_a != fl_b { pc = 0x5DDFD1; continue; }
                pc = 0x5DDFBA;
                continue;
            }
            0x5DDFBA => {
                fl_a = (((self.m.r8(ebx.wrapping_add(1)) as u32)) & 0xFF); fl_b = ((0x34) & 0xFF);
                if fl_a != fl_b { pc = 0x5DDFD1; continue; }
                pc = 0x5DDFC0;
                continue;
            }
            0x5DDFC0 => {
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = 0;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = 0;
                { let v = (self.m.r32(ebp.wrapping_sub(0x18)) | 0x8000); self.m.w32(ebp.wrapping_sub(0x18), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x4C), (ebx));
                pc = 0x5DE5F8;
                continue;
            }
            0x5DDFD1 => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x33) & 0xFF);
                if fl_a != fl_b { pc = 0x5DDFEC; continue; }
                pc = 0x5DDFD5;
                continue;
            }
            0x5DDFD5 => {
                fl_a = (((self.m.r8(ebx.wrapping_add(1)) as u32)) & 0xFF); fl_b = ((0x32) & 0xFF);
                if fl_a != fl_b { pc = 0x5DDFEC; continue; }
                pc = 0x5DDFDB;
                continue;
            }
            0x5DDFDB => {
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = 0;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = 0;
                { let v = (self.m.r32(ebp.wrapping_sub(0x18)) & 0xFFFF7FFF); self.m.w32(ebp.wrapping_sub(0x18), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x4C), (ebx));
                pc = 0x5DE5F8;
                continue;
            }
            0x5DDFEC => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x64) & 0xFF);
                if fl_a == fl_b { pc = 0x5DE5F8; continue; }
                pc = 0x5DDFF4;
                continue;
            }
            0x5DDFF4 => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x69) & 0xFF);
                if fl_a == fl_b { pc = 0x5DE5F8; continue; }
                pc = 0x5DDFFC;
                continue;
            }
            0x5DDFFC => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x6F) & 0xFF);
                if fl_a == fl_b { pc = 0x5DE5F8; continue; }
                pc = 0x5DE004;
                continue;
            }
            0x5DE004 => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x75) & 0xFF);
                if fl_a == fl_b { pc = 0x5DE5F8; continue; }
                pc = 0x5DE00C;
                continue;
            }
            0x5DE00C => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x78) & 0xFF);
                if fl_a == fl_b { pc = 0x5DE5F8; continue; }
                pc = 0x5DE014;
                continue;
            }
            0x5DE014 => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x58) & 0xFF);
                if fl_a == fl_b { pc = 0x5DE5F8; continue; }
                pc = 0x5DE01C;
                continue;
            }
            0x5DE01C => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x48)) & 0); self.m.w32(ebp.wrapping_sub(0x48), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x48)); fl_b = 0;
                pc = 0x5DE020;
                continue;
            }
            0x5DE020 => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x44)) & 0); self.m.w32(ebp.wrapping_sub(0x44), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x44)); fl_b = 0;
                eax = ebp.wrapping_sub(0x5C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (edx & 0xFF);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DE031);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e556a(&mut r) { self.gen_bt.push(0x5DE031); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DDCCF, 0x5DE031);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = eax & eax; fl_b = 0;
                eax = (eax & !0xFF) | (((self.m.r8(ebp.wrapping_sub(0x19)) as u32)) & 0xFF);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x5DE053; continue; }
                pc = 0x5DE03A;
                continue;
            }
            0x5DE03A => {
                ecx = self.m.r32(ebp.wrapping_sub(0x30));
                esi = ebp.wrapping_sub(0x34);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DE045);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ddc78(&mut r) { self.gen_bt.push(0x5DE045); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DDCCF, 0x5DE045);
                eax = (eax & !0xFF) | (((self.m.r8(ebx) as u32)) & 0xFF);
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = 0;
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x4C), (ebx));
                if fl_a == 0 { pc = 0x5DE60E; continue; }
                pc = 0x5DE053;
                continue;
            }
            0x5DE053 => {
                ecx = self.m.r32(ebp.wrapping_sub(0x30));
                esi = ebp.wrapping_sub(0x34);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DE05E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ddc78(&mut r) { self.gen_bt.push(0x5DE05E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DDCCF, 0x5DE05E);
                pc = 0x5DE5F8;
                continue;
            }
            0x5DE063 => {
                eax = (((edx & 0xFF) as u8 as i8 as i32) as u32);
                fl_a = eax; fl_b = 0x64;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5DE1E3; continue; }
                pc = 0x5DE06F;
                continue;
            }
            0x5DE06F => {
                if fl_a == fl_b { pc = 0x5DE25E; continue; }
                pc = 0x5DE075;
                continue;
            }
            0x5DE075 => {
                fl_a = eax; fl_b = 0x53;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5DE12A; continue; }
                pc = 0x5DE07E;
                continue;
            }
            0x5DE07E => {
                if fl_a == fl_b { pc = 0x5DE0DB; continue; }
                pc = 0x5DE080;
                continue;
            }
            0x5DE080 => {
                fl_a = eax; fl_b = 0x41;
                eax = eax.wrapping_sub(0x41);
                if fl_a == fl_b { pc = 0x5DE095; continue; }
                pc = 0x5DE085;
                continue;
            }
            0x5DE085 => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DE0CA; continue; }
                pc = 0x5DE089;
                continue;
            }
            0x5DE089 => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DE095; continue; }
                pc = 0x5DE08D;
                continue;
            }
            0x5DE08D => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5DE4E0; continue; }
                pc = 0x5DE095;
                continue;
            }
            0x5DE095 => {
                let addo = ((0x20) & 0xFF);
                edx = (edx & !0xFF) | (((edx & 0xFF).wrapping_add(0x20)) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = addo;
                self.m.w32(ebp.wrapping_sub(0x74), (1));
                self.m.w8(ebp.wrapping_sub(0x19), ((edx & 0xFF)) as u8);
                pc = 0x5DE0A2;
                continue;
            }
            0x5DE0A2 => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x18)) | 0x40); self.m.w32(ebp.wrapping_sub(0x18), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_sub(0x20)); fl_b = 0;
                ebx = ebp.wrapping_sub(0x14);
                eax = 0x200;
                self.m.w32(ebp.wrapping_sub(0x24), (ebx));
                self.m.w32(ebp.wrapping_sub(0x6C), (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5DE282; continue; }
                pc = 0x5DE0BE;
                continue;
            }
            0x5DE0BE => {
                self.m.w32(ebp.wrapping_sub(0x20), (6));
                pc = 0x5DE2D1;
                continue;
            }
            0x5DE0CA => {
                fl_a = (((self.m.r16(ebp.wrapping_sub(0x18)) as u32) & 0x830) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5DE147; continue; }
                pc = 0x5DE0D2;
                continue;
            }
            0x5DE0D2 => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x18)) | 0x800); self.m.w32(ebp.wrapping_sub(0x18), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 0;
                pc = 0x5DE147;
                continue;
            }
            0x5DE0DB => {
                fl_a = (((self.m.r16(ebp.wrapping_sub(0x18)) as u32) & 0x830) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5DE0EA; continue; }
                pc = 0x5DE0E3;
                continue;
            }
            0x5DE0E3 => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x18)) | 0x800); self.m.w32(ebp.wrapping_sub(0x18), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 0;
                pc = 0x5DE0EA;
                continue;
            }
            0x5DE0EA => {
                ecx = self.m.r32(ebp.wrapping_sub(0x20));
                fl_a = ecx; fl_b = 0xFFFFFFFF;
                if fl_a != fl_b { pc = 0x5DE0F7; continue; }
                pc = 0x5DE0F2;
                continue;
            }
            0x5DE0F2 => {
                ecx = 0x7FFFFFFF;
                pc = 0x5DE0F7;
                continue;
            }
            0x5DE0F7 => {
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                fl_a = (((self.m.r16(ebp.wrapping_sub(0x18)) as u32) & 0x810) & 0xFFFF); fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x2C), (edi));
                edi = self.m.r32(edi.wrapping_sub(4));
                self.m.w32(ebp.wrapping_sub(0x24), (edi));
                if fl_a == 0 { pc = 0x5DE4BE; continue; }
                pc = 0x5DE10F;
                continue;
            }
            0x5DE10F => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x5DE11B; continue; }
                pc = 0x5DE113;
                continue;
            }
            0x5DE113 => {
                eax = self.m.r32(0x696534);
                self.m.w32(ebp.wrapping_sub(0x24), (eax));
                pc = 0x5DE11B;
                continue;
            }
            0x5DE11B => {
                eax = self.m.r32(ebp.wrapping_sub(0x24));
                self.m.w32(ebp.wrapping_sub(0x44), (1));
                pc = 0x5DE4B3;
                continue;
            }
            0x5DE12A => {
                fl_a = eax; fl_b = 0x58;
                eax = eax.wrapping_sub(0x58);
                if fl_a == fl_b { pc = 0x5DE367; continue; }
                pc = 0x5DE133;
                continue;
            }
            0x5DE133 => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DE194; continue; }
                pc = 0x5DE137;
                continue;
            }
            0x5DE137 => {
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                if fl_a == fl_b { pc = 0x5DE0A2; continue; }
                pc = 0x5DE13F;
                continue;
            }
            0x5DE13F => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5DE4E0; continue; }
                pc = 0x5DE147;
                continue;
            }
            0x5DE147 => {
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                fl_a = (((self.m.r16(ebp.wrapping_sub(0x18)) as u32) & 0x810) & 0xFFFF); fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x2C), (edi));
                if fl_a == 0 { pc = 0x5DE17C; continue; }
                pc = 0x5DE155;
                continue;
            }
            0x5DE155 => {
                eax = (self.m.r16(edi.wrapping_sub(4)) as u32);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x200; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x14);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x28);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DE16C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ea97c(&mut r) { self.gen_bt.push(0x5DE16C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DDCCF, 0x5DE16C);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DE189; continue; }
                pc = 0x5DE173;
                continue;
            }
            0x5DE173 => {
                self.m.w32(ebp.wrapping_sub(0x68), (1));
                pc = 0x5DE189;
                continue;
            }
            0x5DE17C => {
                eax = (eax & !0xFF) | (((self.m.r8(edi.wrapping_sub(4)) as u32)) & 0xFF);
                self.m.w8(ebp.wrapping_sub(0x14), ((eax & 0xFF)) as u8);
                self.m.w32(ebp.wrapping_sub(0x28), (1));
                pc = 0x5DE189;
                continue;
            }
            0x5DE189 => {
                eax = ebp.wrapping_sub(0x14);
                self.m.w32(ebp.wrapping_sub(0x24), (eax));
                pc = 0x5DE4E0;
                continue;
            }
            0x5DE194 => {
                eax = self.m.r32(edi);
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x2C), (edi));
                if fl_a == 0 { pc = 0x5DE1CF; continue; }
                pc = 0x5DE1A0;
                continue;
            }
            0x5DE1A0 => {
                ecx = self.m.r32(eax.wrapping_add(4));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5DE1CF; continue; }
                pc = 0x5DE1A7;
                continue;
            }
            0x5DE1A7 => {
                fl_a = (((self.m.r16(ebp.wrapping_sub(0x18)) as u32) & 0x800) & 0xFFFF); fl_b = 0;
                eax = (((self.m.r16(eax) as u32) as u16 as i16 as i32) as u32);
                self.m.w32(ebp.wrapping_sub(0x24), (ecx));
                if fl_a == 0 { pc = 0x5DE1C6; continue; }
                pc = 0x5DE1B5;
                continue;
            }
            0x5DE1B5 => {
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x44), (1));
                pc = 0x5DE4DD;
                continue;
            }
            0x5DE1C6 => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x44)) & 0); self.m.w32(ebp.wrapping_sub(0x44), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x44)); fl_b = 0;
                pc = 0x5DE4DD;
                continue;
            }
            0x5DE1CF => {
                eax = self.m.r32(0x696530);
                self.m.w32(ebp.wrapping_sub(0x24), (eax));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5DE1D8;
                continue;
            }
            0x5DE1D8 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DE1DD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9670(&mut r) { self.gen_bt.push(0x5DE1DD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DDCCF, 0x5DE1DD);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5DE4DD;
                continue;
            }
            0x5DE1E3 => {
                fl_a = eax; fl_b = 0x70;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5DE36C; continue; }
                pc = 0x5DE1EC;
                continue;
            }
            0x5DE1EC => {
                if fl_a == fl_b { pc = 0x5DE364; continue; }
                pc = 0x5DE1F2;
                continue;
            }
            0x5DE1F2 => {
                fl_a = eax; fl_b = 0x65;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5DE4E0; continue; }
                pc = 0x5DE1FB;
                continue;
            }
            0x5DE1FB => {
                fl_a = eax; fl_b = 0x67;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5DE0A2; continue; }
                pc = 0x5DE204;
                continue;
            }
            0x5DE204 => {
                fl_a = eax; fl_b = 0x69;
                if fl_a == fl_b { pc = 0x5DE25E; continue; }
                pc = 0x5DE209;
                continue;
            }
            0x5DE209 => {
                fl_a = eax; fl_b = 0x6E;
                if fl_a == fl_b { pc = 0x5DE229; continue; }
                pc = 0x5DE20E;
                continue;
            }
            0x5DE20E => {
                fl_a = eax; fl_b = 0x6F;
                if fl_a != fl_b { pc = 0x5DE4E0; continue; }
                pc = 0x5DE217;
                continue;
            }
            0x5DE217 => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(0x18)) as u32) & 0x80) & 0xFF); fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x28), (esi));
                if fl_a == 0 { pc = 0x5DE269; continue; }
                pc = 0x5DE220;
                continue;
            }
            0x5DE220 => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x18)) | 0x200); self.m.w32(ebp.wrapping_sub(0x18), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 0;
                pc = 0x5DE269;
                continue;
            }
            0x5DE229 => {
                esi = self.m.r32(edi);
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                self.m.w32(ebp.wrapping_sub(0x2C), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DE236);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ea807(&mut r) { self.gen_bt.push(0x5DE236); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DDCCF, 0x5DE236);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DE60E; continue; }
                pc = 0x5DE23E;
                continue;
            }
            0x5DE23E => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(0x18)) as u32) & 0x20) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5DE24D; continue; }
                pc = 0x5DE244;
                continue;
            }
            0x5DE244 => {
                eax = (eax & !0xFFFF) | (((self.m.r16(ebp.wrapping_sub(0x34)) as u32)) & 0xFFFF);
                self.m.w16(esi, ((eax & 0xFFFF)) as u16);
                pc = 0x5DE252;
                continue;
            }
            0x5DE24D => {
                eax = self.m.r32(ebp.wrapping_sub(0x34));
                self.m.w32(esi, (eax));
                pc = 0x5DE252;
                continue;
            }
            0x5DE252 => {
                self.m.w32(ebp.wrapping_sub(0x68), (1));
                pc = 0x5DE5E5;
                continue;
            }
            0x5DE25E => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x18)) | 0x40); self.m.w32(ebp.wrapping_sub(0x18), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 0;
                pc = 0x5DE262;
                continue;
            }
            0x5DE262 => {
                self.m.w32(ebp.wrapping_sub(0x28), (0xA));
                pc = 0x5DE269;
                continue;
            }
            0x5DE269 => {
                ecx = self.m.r32(ebp.wrapping_sub(0x18));
                fl_a = (((ecx & 0xFFFF) & (ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if (fl_a as u16 as i16) >= 0 { pc = 0x5DE3B6; continue; }
                pc = 0x5DE275;
                continue;
            }
            0x5DE275 => {
                let addo = esi;
                edi = edi.wrapping_add(esi);
                fl_a = edi; fl_b = addo;
                eax = self.m.r32(edi.wrapping_sub(8));
                edx = self.m.r32(edi.wrapping_sub(4));
                pc = 0x5DE3EB;
                continue;
            }
            0x5DE282 => {
                if fl_a != fl_b { pc = 0x5DE292; continue; }
                pc = 0x5DE284;
                continue;
            }
            0x5DE284 => {
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = ((0x67) & 0xFF);
                if fl_a != fl_b { pc = 0x5DE2D1; continue; }
                pc = 0x5DE289;
                continue;
            }
            0x5DE289 => {
                self.m.w32(ebp.wrapping_sub(0x20), (1));
                pc = 0x5DE2D1;
                continue;
            }
            0x5DE292 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x20)); fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5DE29A; continue; }
                pc = 0x5DE297;
                continue;
            }
            0x5DE297 => {
                self.m.w32(ebp.wrapping_sub(0x20), (eax));
                pc = 0x5DE29A;
                continue;
            }
            0x5DE29A => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x20)); fl_b = 0xA3;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5DE2D1; continue; }
                pc = 0x5DE2A3;
                continue;
            }
            0x5DE2A3 => {
                esi = self.m.r32(ebp.wrapping_sub(0x20));
                let addo = 0x15D;
                esi = esi.wrapping_add(0x15D);
                fl_a = esi; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DE2B2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e032d(&mut r) { self.gen_bt.push(0x5DE2B2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DDCCF, 0x5DE2B2);
                fl_a = eax & eax; fl_b = 0;
                edx = (edx & !0xFF) | (((self.m.r8(ebp.wrapping_sub(0x19)) as u32)) & 0xFF);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp.wrapping_sub(0x60), (eax));
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x5DE2C9; continue; }
                pc = 0x5DE2BF;
                continue;
            }
            0x5DE2BF => {
                self.m.w32(ebp.wrapping_sub(0x24), (eax));
                self.m.w32(ebp.wrapping_sub(0x6C), (esi));
                ebx = eax;
                pc = 0x5DE2D0;
                continue;
            }
            0x5DE2C9 => {
                self.m.w32(ebp.wrapping_sub(0x20), (0xA3));
                pc = 0x5DE2D0;
                continue;
            }
            0x5DE2D0 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5DE2D1;
                continue;
            }
            0x5DE2D1 => {
                let addo = esi;
                edi = edi.wrapping_add(esi);
                fl_a = edi; fl_b = addo;
                eax = self.m.r32(edi.wrapping_sub(8));
                self.m.w32(ebp.wrapping_sub(0x80), (eax));
                eax = self.m.r32(edi.wrapping_sub(4));
                self.m.w32(ebp.wrapping_sub(0x7C), (eax));
                eax = ebp.wrapping_sub(0x5C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x74)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (((edx & 0xFF) as u8 as i8 as i32) as u32);
                { let v = self.m.r32(ebp.wrapping_sub(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(0x2C), (edi));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x6C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x80);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(0x696B70); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DE303);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcb59(&mut r) { self.gen_bt.push(0x5DE303); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DDCCF, 0x5DE303);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DE306);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DE306); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DDCCF, 0x5DE306);
                edi = self.m.r32(ebp.wrapping_sub(0x18));
                let addo = 0x1C;
                esp = esp.wrapping_add(0x1C);
                fl_a = esp; fl_b = addo;
                edi = edi & 0x80;
                fl_a = edi; fl_b = 0;
                if fl_a == 0 { pc = 0x5DE32F; continue; }
                pc = 0x5DE314;
                continue;
            }
            0x5DE314 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x20)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5DE32F; continue; }
                pc = 0x5DE31A;
                continue;
            }
            0x5DE31A => {
                eax = ebp.wrapping_sub(0x5C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(0x696B7C); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DE32A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcb59(&mut r) { self.gen_bt.push(0x5DE32A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DDCCF, 0x5DE32A);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DE32D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DE32D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DDCCF, 0x5DE32D);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5DE32F;
                continue;
            }
            0x5DE32F => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(0x19)) as u32)) & 0xFF); fl_b = ((0x67) & 0xFF);
                if fl_a != fl_b { pc = 0x5DE34E; continue; }
                pc = 0x5DE335;
                continue;
            }
            0x5DE335 => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x5DE34E; continue; }
                pc = 0x5DE339;
                continue;
            }
            0x5DE339 => {
                eax = ebp.wrapping_sub(0x5C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(0x696B78); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DE349);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcb59(&mut r) { self.gen_bt.push(0x5DE349); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DDCCF, 0x5DE349);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DE34C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DE34C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DDCCF, 0x5DE34C);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5DE34E;
                continue;
            }
            0x5DE34E => {
                fl_a = (((self.m.r8(ebx) as u32)) & 0xFF); fl_b = ((0x2D) & 0xFF);
                if fl_a != fl_b { pc = 0x5DE35E; continue; }
                pc = 0x5DE353;
                continue;
            }
            0x5DE353 => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x18)) | 0x100); self.m.w32(ebp.wrapping_sub(0x18), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 0;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x24), (ebx));
                pc = 0x5DE35E;
                continue;
            }
            0x5DE35E => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5DE1D8;
                continue;
            }
            0x5DE364 => {
                self.m.w32(ebp.wrapping_sub(0x20), (esi));
                pc = 0x5DE367;
                continue;
            }
            0x5DE367 => {
                self.m.w32(ebp.wrapping_sub(0x64), (ecx));
                pc = 0x5DE38D;
                continue;
            }
            0x5DE36C => {
                fl_a = eax; fl_b = 0x73;
                eax = eax.wrapping_sub(0x73);
                if fl_a == fl_b { pc = 0x5DE0EA; continue; }
                pc = 0x5DE375;
                continue;
            }
            0x5DE375 => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DE262; continue; }
                pc = 0x5DE37D;
                continue;
            }
            0x5DE37D => {
                fl_a = eax; fl_b = 3;
                eax = eax.wrapping_sub(3);
                if fl_a != fl_b { pc = 0x5DE4E0; continue; }
                pc = 0x5DE386;
                continue;
            }
            0x5DE386 => {
                self.m.w32(ebp.wrapping_sub(0x64), (0x27));
                pc = 0x5DE38D;
                continue;
            }
            0x5DE38D => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(0x18)) as u32) & 0x80) & 0xFF); fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x28), (0x10));
                if fl_a == 0 { pc = 0x5DE269; continue; }
                pc = 0x5DE39E;
                continue;
            }
            0x5DE39E => {
                eax = (eax & !0xFF) | (((self.m.r8(ebp.wrapping_sub(0x64)) as u32)) & 0xFF);
                let addo = ((0x51) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF).wrapping_add(0x51)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = addo;
                self.m.w8(ebp.wrapping_sub(0x38), (0x30) as u8);
                self.m.w8(ebp.wrapping_sub(0x37), ((eax & 0xFF)) as u8);
                self.m.w32(ebp.wrapping_sub(0x3C), (2));
                pc = 0x5DE269;
                continue;
            }
            0x5DE3B6 => {
                fl_a = (((ecx & 0xFFFF) & 0x1000) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5DE275; continue; }
                pc = 0x5DE3C1;
                continue;
            }
            0x5DE3C1 => {
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                fl_a = (((ecx & 0xFF) & 0x20) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5DE3DE; continue; }
                pc = 0x5DE3C9;
                continue;
            }
            0x5DE3C9 => {
                fl_a = (((ecx & 0xFF) & 0x40) & 0xFF); fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x2C), (edi));
                if fl_a == 0 { pc = 0x5DE3D7; continue; }
                pc = 0x5DE3D1;
                continue;
            }
            0x5DE3D1 => {
                eax = (((self.m.r16(edi.wrapping_sub(4)) as u32) as u16 as i16 as i32) as u32);
                pc = 0x5DE3DB;
                continue;
            }
            0x5DE3D7 => {
                eax = (self.m.r16(edi.wrapping_sub(4)) as u32);
                pc = 0x5DE3DB;
                continue;
            }
            0x5DE3DB => {
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                pc = 0x5DE3EE;
                continue;
            }
            0x5DE3DE => {
                fl_a = (((ecx & 0xFF) & 0x40) & 0xFF); fl_b = 0;
                eax = self.m.r32(edi.wrapping_sub(4));
                if fl_a == 0 { pc = 0x5DE3E9; continue; }
                pc = 0x5DE3E6;
                continue;
            }
            0x5DE3E6 => {
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                pc = 0x5DE3EB;
                continue;
            }
            0x5DE3E9 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DE3EB;
                continue;
            }
            0x5DE3EB => {
                self.m.w32(ebp.wrapping_sub(0x2C), (edi));
                pc = 0x5DE3EE;
                continue;
            }
            0x5DE3EE => {
                fl_a = (((ecx & 0xFF) & 0x40) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5DE40B; continue; }
                pc = 0x5DE3F3;
                continue;
            }
            0x5DE3F3 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x5DE40B; continue; }
                pc = 0x5DE3F7;
                continue;
            }
            0x5DE3F7 => {
                if (fl_a as i32) < 0 { pc = 0x5DE3FD; continue; }
                pc = 0x5DE3F9;
                continue;
            }
            0x5DE3F9 => {
                fl_a = eax & eax; fl_b = 0;
                if true { pc = 0x5DE40B; continue; }
                pc = 0x5DE3FD;
                continue;
            }
            0x5DE3FD => {
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                edx = edx.wrapping_add(0).wrapping_add((fl_a < fl_b) as u32);
                fl_a = 0; fl_b = edx;
                edx = 0u32.wrapping_sub(edx);
                { let v = (self.m.r32(ebp.wrapping_sub(0x18)) | 0x100); self.m.w32(ebp.wrapping_sub(0x18), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 0;
                pc = 0x5DE40B;
                continue;
            }
            0x5DE40B => {
                fl_a = (((self.m.r16(ebp.wrapping_sub(0x18)) as u32) & 0x9000) & 0xFFFF); fl_b = 0;
                ebx = edx;
                edi = eax;
                if fl_a != 0 { pc = 0x5DE419; continue; }
                pc = 0x5DE417;
                continue;
            }
            0x5DE417 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DE419;
                continue;
            }
            0x5DE419 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x20)); fl_b = 0;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5DE428; continue; }
                pc = 0x5DE41F;
                continue;
            }
            0x5DE41F => {
                self.m.w32(ebp.wrapping_sub(0x20), (1));
                pc = 0x5DE439;
                continue;
            }
            0x5DE428 => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x18)) & 0xFFFFFFF7); self.m.w32(ebp.wrapping_sub(0x18), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 0;
                eax = 0x200;
                fl_a = self.m.r32(ebp.wrapping_sub(0x20)); fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5DE439; continue; }
                pc = 0x5DE436;
                continue;
            }
            0x5DE436 => {
                self.m.w32(ebp.wrapping_sub(0x20), (eax));
                pc = 0x5DE439;
                continue;
            }
            0x5DE439 => {
                eax = edi;
                eax = eax | ebx;
                fl_a = eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5DE442; continue; }
                pc = 0x5DE43F;
                continue;
            }
            0x5DE43F => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x3C)) & eax); self.m.w32(ebp.wrapping_sub(0x3C), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x3C)); fl_b = 0;
                pc = 0x5DE442;
                continue;
            }
            0x5DE442 => {
                esi = ebp.wrapping_add(0x1EB);
                pc = 0x5DE448;
                continue;
            }
            0x5DE448 => {
                eax = self.m.r32(ebp.wrapping_sub(0x20));
                { let v = (self.m.r32(ebp.wrapping_sub(0x20)).wrapping_sub(1)); self.m.w32(ebp.wrapping_sub(0x20), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x20)); fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x5DE458; continue; }
                pc = 0x5DE452;
                continue;
            }
            0x5DE452 => {
                eax = edi;
                eax = eax | ebx;
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DE47C; continue; }
                pc = 0x5DE458;
                continue;
            }
            0x5DE458 => {
                eax = self.m.r32(ebp.wrapping_sub(0x28));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DE465);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e5280(&mut r) { self.gen_bt.push(0x5DE465); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DDCCF, 0x5DE465);
                let addo = 0x30;
                ecx = ecx.wrapping_add(0x30);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 0x39;
                self.m.w32(ebp.wrapping_sub(0x6C), (ebx));
                edi = eax;
                ebx = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5DE477; continue; }
                pc = 0x5DE474;
                continue;
            }
            0x5DE474 => {
                let addo = self.m.r32(ebp.wrapping_sub(0x64));
                ecx = ecx.wrapping_add(self.m.r32(ebp.wrapping_sub(0x64)));
                fl_a = ecx; fl_b = addo;
                pc = 0x5DE477;
                continue;
            }
            0x5DE477 => {
                self.m.w8(esi, ((ecx & 0xFF)) as u8);
                esi = esi.wrapping_sub(1);
                fl_a = esi; fl_b = 0;
                pc = 0x5DE448;
                continue;
            }
            0x5DE47C => {
                eax = ebp.wrapping_add(0x1EB);
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                fl_a = (((self.m.r16(ebp.wrapping_sub(0x18)) as u32) & 0x200) & 0xFFFF); fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x28), (eax));
                self.m.w32(ebp.wrapping_sub(0x24), (esi));
                if fl_a == 0 { pc = 0x5DE4E0; continue; }
                pc = 0x5DE493;
                continue;
            }
            0x5DE493 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DE49E; continue; }
                pc = 0x5DE497;
                continue;
            }
            0x5DE497 => {
                ecx = esi;
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = ((0x30) & 0xFF);
                if fl_a == fl_b { pc = 0x5DE4E0; continue; }
                pc = 0x5DE49E;
                continue;
            }
            0x5DE49E => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x24)).wrapping_sub(1)); self.m.w32(ebp.wrapping_sub(0x24), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x24)); fl_b = 0;
                ecx = self.m.r32(ebp.wrapping_sub(0x24));
                self.m.w8(ecx, (0x30) as u8);
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x5DE4DD;
                continue;
            }
            0x5DE4AA => {
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                fl_a = (((self.m.r16(eax) as u32)) & 0xFFFF); fl_b = ((0) & 0xFFFF);
                if fl_a == fl_b { pc = 0x5DE4B7; continue; }
                pc = 0x5DE4B1;
                continue;
            }
            0x5DE4B1 => {
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x5DE4B3;
                continue;
            }
            0x5DE4B3 => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5DE4AA; continue; }
                pc = 0x5DE4B7;
                continue;
            }
            0x5DE4B7 => {
                fl_a = eax; fl_b = self.m.r32(ebp.wrapping_sub(0x24));
                eax = eax.wrapping_sub(self.m.r32(ebp.wrapping_sub(0x24)));
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                pc = 0x5DE4DD;
                continue;
            }
            0x5DE4BE => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x5DE4CA; continue; }
                pc = 0x5DE4C2;
                continue;
            }
            0x5DE4C2 => {
                eax = self.m.r32(0x696530);
                self.m.w32(ebp.wrapping_sub(0x24), (eax));
                pc = 0x5DE4CA;
                continue;
            }
            0x5DE4CA => {
                eax = self.m.r32(ebp.wrapping_sub(0x24));
                pc = 0x5DE4D6;
                continue;
            }
            0x5DE4CF => {
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5DE4DA; continue; }
                pc = 0x5DE4D5;
                continue;
            }
            0x5DE4D5 => {
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x5DE4D6;
                continue;
            }
            0x5DE4D6 => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5DE4CF; continue; }
                pc = 0x5DE4DA;
                continue;
            }
            0x5DE4DA => {
                fl_a = eax; fl_b = self.m.r32(ebp.wrapping_sub(0x24));
                eax = eax.wrapping_sub(self.m.r32(ebp.wrapping_sub(0x24)));
                pc = 0x5DE4DD;
                continue;
            }
            0x5DE4DD => {
                self.m.w32(ebp.wrapping_sub(0x28), (eax));
                pc = 0x5DE4E0;
                continue;
            }
            0x5DE4E0 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x68)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5DE5E5; continue; }
                pc = 0x5DE4EA;
                continue;
            }
            0x5DE4EA => {
                eax = self.m.r32(ebp.wrapping_sub(0x18));
                fl_a = (((eax & 0xFF) & 0x40) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5DE516; continue; }
                pc = 0x5DE4F1;
                continue;
            }
            0x5DE4F1 => {
                fl_a = (((eax & 0xFFFF) & 0x100) & 0xFFFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5DE4FD; continue; }
                pc = 0x5DE4F7;
                continue;
            }
            0x5DE4F7 => {
                self.m.w8(ebp.wrapping_sub(0x38), (0x2D) as u8);
                pc = 0x5DE50F;
                continue;
            }
            0x5DE4FD => {
                fl_a = (((eax & 0xFF) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5DE507; continue; }
                pc = 0x5DE501;
                continue;
            }
            0x5DE501 => {
                self.m.w8(ebp.wrapping_sub(0x38), (0x2B) as u8);
                pc = 0x5DE50F;
                continue;
            }
            0x5DE507 => {
                fl_a = (((eax & 0xFF) & 2) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5DE516; continue; }
                pc = 0x5DE50B;
                continue;
            }
            0x5DE50B => {
                self.m.w8(ebp.wrapping_sub(0x38), (0x20) as u8);
                pc = 0x5DE50F;
                continue;
            }
            0x5DE50F => {
                self.m.w32(ebp.wrapping_sub(0x3C), (1));
                pc = 0x5DE516;
                continue;
            }
            0x5DE516 => {
                ebx = self.m.r32(ebp.wrapping_sub(0x40));
                fl_a = ebx; fl_b = self.m.r32(ebp.wrapping_sub(0x28));
                ebx = ebx.wrapping_sub(self.m.r32(ebp.wrapping_sub(0x28)));
                fl_a = ebx; fl_b = self.m.r32(ebp.wrapping_sub(0x3C));
                ebx = ebx.wrapping_sub(self.m.r32(ebp.wrapping_sub(0x3C)));
                fl_a = (((self.m.r8(ebp.wrapping_sub(0x18)) as u32) & 0xC) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5DE536; continue; }
                pc = 0x5DE525;
                continue;
            }
            0x5DE525 => {
                { let v = self.m.r32(ebp.wrapping_sub(0x30)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x34);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DE533);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ddcab(&mut r) { self.gen_bt.push(0x5DE533); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DDCCF, 0x5DE533);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x5DE536;
                continue;
            }
            0x5DE536 => {
                { let v = self.m.r32(ebp.wrapping_sub(0x3C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_sub(0x30));
                eax = ebp.wrapping_sub(0x34);
                ecx = ebp.wrapping_sub(0x38);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DE547);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dd195(&mut r) { self.gen_bt.push(0x5DE547); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DDCCF, 0x5DE547);
                fl_a = (((self.m.r8(ebp.wrapping_sub(0x18)) as u32) & 8) & 0xFF); fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x5DE563; continue; }
                pc = 0x5DE54E;
                continue;
            }
            0x5DE54E => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(0x18)) as u32) & 4) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5DE563; continue; }
                pc = 0x5DE554;
                continue;
            }
            0x5DE554 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x30; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x34);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DE560);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ddcab(&mut r) { self.gen_bt.push(0x5DE560); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DDCCF, 0x5DE560);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x5DE563;
                continue;
            }
            0x5DE563 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x44)); fl_b = 0;
                eax = self.m.r32(ebp.wrapping_sub(0x28));
                if fl_a == fl_b { pc = 0x5DE5BD; continue; }
                pc = 0x5DE56C;
                continue;
            }
            0x5DE56C => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5DE5BD; continue; }
                pc = 0x5DE570;
                continue;
            }
            0x5DE570 => {
                esi = self.m.r32(ebp.wrapping_sub(0x24));
                self.m.w32(ebp.wrapping_sub(0x6C), (eax));
                pc = 0x5DE576;
                continue;
            }
            0x5DE576 => {
                eax = (self.m.r16(esi) as u32);
                { let v = (self.m.r32(ebp.wrapping_sub(0x6C)).wrapping_sub(1)); self.m.w32(ebp.wrapping_sub(0x6C), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x6C)); fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_add(0x1EC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x78);
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DE591);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ea97c(&mut r) { self.gen_bt.push(0x5DE591); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DDCCF, 0x5DE591);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5DE5B7; continue; }
                pc = 0x5DE598;
                continue;
            }
            0x5DE598 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x78)); fl_b = eax;
                if fl_a == fl_b { pc = 0x5DE5B7; continue; }
                pc = 0x5DE59D;
                continue;
            }
            0x5DE59D => {
                { let v = self.m.r32(ebp.wrapping_sub(0x78)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x34);
                ecx = ebp.wrapping_add(0x1EC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DE5AE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dd195(&mut r) { self.gen_bt.push(0x5DE5AE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DDCCF, 0x5DE5AE);
                fl_a = self.m.r32(ebp.wrapping_sub(0x6C)); fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a != fl_b { pc = 0x5DE576; continue; }
                pc = 0x5DE5B5;
                continue;
            }
            0x5DE5B5 => {
                pc = 0x5DE5CA;
                continue;
            }
            0x5DE5B7 => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x34)) | 0xFFFFFFFF); self.m.w32(ebp.wrapping_sub(0x34), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x34)); fl_b = 0;
                pc = 0x5DE5CA;
                continue;
            }
            0x5DE5BD => {
                ecx = self.m.r32(ebp.wrapping_sub(0x24));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x34);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DE5C9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dd195(&mut r) { self.gen_bt.push(0x5DE5C9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DDCCF, 0x5DE5C9);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5DE5CA;
                continue;
            }
            0x5DE5CA => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x34)); fl_b = 0;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5DE5E5; continue; }
                pc = 0x5DE5D0;
                continue;
            }
            0x5DE5D0 => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(0x18)) as u32) & 4) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5DE5E5; continue; }
                pc = 0x5DE5D6;
                continue;
            }
            0x5DE5D6 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x34);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DE5E2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ddcab(&mut r) { self.gen_bt.push(0x5DE5E2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DDCCF, 0x5DE5E2);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x5DE5E5;
                continue;
            }
            0x5DE5E5 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x60)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5DE5F8; continue; }
                pc = 0x5DE5EB;
                continue;
            }
            0x5DE5EB => {
                { let v = self.m.r32(ebp.wrapping_sub(0x60)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DE5F3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5DE5F3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DDCCF, 0x5DE5F3);
                { let v = (self.m.r32(ebp.wrapping_sub(0x60)) & 0); self.m.w32(ebp.wrapping_sub(0x60), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x60)); fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5DE5F8;
                continue;
            }
            0x5DE5F8 => {
                ebx = self.m.r32(ebp.wrapping_sub(0x4C));
                eax = (eax & !0xFF) | (((self.m.r8(ebx) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(ebp.wrapping_sub(0x19), ((eax & 0xFF)) as u8);
                if fl_a == 0 { pc = 0x5DE625; continue; }
                pc = 0x5DE604;
                continue;
            }
            0x5DE604 => {
                edi = self.m.r32(ebp.wrapping_sub(0x2C));
                edx = (edx & !0xFF) | (((eax & 0xFF)) & 0xFF);
                pc = 0x5DDE2E;
                continue;
            }
            0x5DE60E => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DE613);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5DE613); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DDCCF, 0x5DE613);
                self.m.w32(eax, (0x16));
                eax = 0;
                fl_a = 0; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5DDD3F;
                continue;
            }
            0x5DE625 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_sub(0x48)); fl_b = esi;
                if fl_a == fl_b { pc = 0x5DE636; continue; }
                pc = 0x5DE62C;
                continue;
            }
            0x5DE62C => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x48)); fl_b = 7;
                if fl_a != fl_b { pc = 0x5DDD2F; continue; }
                pc = 0x5DE636;
                continue;
            }
            0x5DE636 => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(0x50)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5DE643; continue; }
                pc = 0x5DE63C;
                continue;
            }
            0x5DE63C => {
                eax = self.m.r32(ebp.wrapping_sub(0x54));
                { let v = (self.m.r32(eax.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(eax.wrapping_add(0x70), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5DE643;
                continue;
            }
            0x5DE643 => {
                eax = self.m.r32(ebp.wrapping_sub(0x34));
                pc = 0x5DE646;
                continue;
            }
            0x5DE646 => {
                ecx = self.m.r32(ebp.wrapping_add(0x1F4));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = ecx ^ ebp;
                fl_a = ecx; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DE656);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d956b(&mut r) { self.gen_bt.push(0x5DE656); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DDCCF, 0x5DE656);
                let addo = 0x1F8;
                ebp = ebp.wrapping_add(0x1F8);
                fl_a = ebp; fl_b = addo;
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5de88d (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5de88d(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5DE88D, 0);
        let mut pc = 0x5DE88Du32;
        loop {
            match pc {
            0x5DE88D => {
                { let v = 0xC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6816D0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DE899);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99ac(&mut r) { self.gen_bt.push(0x5DE899); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DE88D, 0x5DE899);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DE89E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcd75(&mut r) { self.gen_bt.push(0x5DE89E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DE88D, 0x5DE89E);
                edi = eax;
                eax = self.m.r32(0x696A64);
                fl_a = self.m.r32(edi.wrapping_add(0x70)) & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DE8C7; continue; }
                pc = 0x5DE8AA;
                continue;
            }
            0x5DE8AA => {
                fl_a = self.m.r32(edi.wrapping_add(0x6C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5DE8C7; continue; }
                pc = 0x5DE8B0;
                continue;
            }
            0x5DE8B0 => {
                esi = self.m.r32(edi.wrapping_add(0x68));
                pc = 0x5DE8B3;
                continue;
            }
            0x5DE8B3 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5DE8BF; continue; }
                pc = 0x5DE8B7;
                continue;
            }
            0x5DE8B7 => {
                { let v = 0x20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DE8BE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d22fd(&mut r) { self.gen_bt.push(0x5DE8BE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DE88D, 0x5DE8BE);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5DE8BF;
                continue;
            }
            0x5DE8BF => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DE8C6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99f1(&mut r) { self.gen_bt.push(0x5DE8C6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DE88D, 0x5DE8C6);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5DE8C7 => {
                { let v = 0xD; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DE8CE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db946(&mut r) { self.gen_bt.push(0x5DE8CE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DE88D, 0x5DE8CE);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                esi = self.m.r32(edi.wrapping_add(0x68));
                self.m.w32(ebp.wrapping_sub(0x1C), (esi));
                fl_a = esi; fl_b = self.m.r32(0x696968);
                if fl_a == fl_b { pc = 0x5DE917; continue; }
                pc = 0x5DE8E1;
                continue;
            }
            0x5DE8E1 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5DE8FF; continue; }
                pc = 0x5DE8E5;
                continue;
            }
            0x5DE8E5 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A198);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DE8EC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DE8EC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DE88D, 0x5DE8EC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5DE8FF; continue; }
                pc = 0x5DE8F0;
                continue;
            }
            0x5DE8F0 => {
                fl_a = esi; fl_b = 0x696540;
                if fl_a == fl_b { pc = 0x5DE8FF; continue; }
                pc = 0x5DE8F8;
                continue;
            }
            0x5DE8F8 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DE8FE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5DE8FE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DE88D, 0x5DE8FE);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5DE8FF;
                continue;
            }
            0x5DE8FF => {
                eax = self.m.r32(0x696968);
                self.m.w32(edi.wrapping_add(0x68), (eax));
                esi = self.m.r32(0x696968);
                self.m.w32(ebp.wrapping_sub(0x1C), (esi));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A1F8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DE917);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DE917); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DE88D, 0x5DE917);
                pc = 0x5DE917;
                continue;
            }
            0x5DE917 => {
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFE));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DE923);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5de928(&mut r) { self.gen_bt.push(0x5DE923); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DE88D, 0x5DE923);
                pc = 0x5DE8B3;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5de928 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5de928(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5DE928, 0);
        let mut pc = 0x5DE928u32;
        loop {
            match pc {
            0x5DE928 => {
                { let v = 0xD; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DE92F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db86e(&mut r) { self.gen_bt.push(0x5DE92F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DE928, 0x5DE92F);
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

    /// WA 0x5ded3c (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ded3c(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5DED3C, 0);
        let mut pc = 0x5DED3Cu32;
        loop {
            match pc {
            0x5DED3C => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x10));
                eax = self.m.r32(esi.wrapping_add(0xBC));
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = ebp;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x5DEDBF; continue; }
                pc = 0x5DED50;
                continue;
            }
            0x5DED50 => {
                fl_a = eax; fl_b = 0x695E04;
                if fl_a == fl_b { pc = 0x5DEDBF; continue; }
                pc = 0x5DED57;
                continue;
            }
            0x5DED57 => {
                eax = self.m.r32(esi.wrapping_add(0xB0));
                fl_a = eax; fl_b = ebp;
                if fl_a == fl_b { pc = 0x5DEDBF; continue; }
                pc = 0x5DED61;
                continue;
            }
            0x5DED61 => {
                fl_a = self.m.r32(eax); fl_b = ebp;
                if fl_a != fl_b { pc = 0x5DEDBF; continue; }
                pc = 0x5DED65;
                continue;
            }
            0x5DED65 => {
                eax = self.m.r32(esi.wrapping_add(0xB8));
                fl_a = eax; fl_b = ebp;
                if fl_a == fl_b { pc = 0x5DED86; continue; }
                pc = 0x5DED6F;
                continue;
            }
            0x5DED6F => {
                fl_a = self.m.r32(eax); fl_b = ebp;
                if fl_a != fl_b { pc = 0x5DED86; continue; }
                pc = 0x5DED73;
                continue;
            }
            0x5DED73 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DED79);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5DED79); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DED3C, 0x5DED79);
                { let v = self.m.r32(esi.wrapping_add(0xBC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DED84);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5eb1e4(&mut r) { self.gen_bt.push(0x5DED84); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DED3C, 0x5DED84);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5DED86;
                continue;
            }
            0x5DED86 => {
                eax = self.m.r32(esi.wrapping_add(0xB4));
                fl_a = eax; fl_b = ebp;
                if fl_a == fl_b { pc = 0x5DEDA7; continue; }
                pc = 0x5DED90;
                continue;
            }
            0x5DED90 => {
                fl_a = self.m.r32(eax); fl_b = ebp;
                if fl_a != fl_b { pc = 0x5DEDA7; continue; }
                pc = 0x5DED94;
                continue;
            }
            0x5DED94 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DED9A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5DED9A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DED3C, 0x5DED9A);
                { let v = self.m.r32(esi.wrapping_add(0xBC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DEDA5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5eafdc(&mut r) { self.gen_bt.push(0x5DEDA5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DED3C, 0x5DEDA5);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5DEDA7;
                continue;
            }
            0x5DEDA7 => {
                { let v = self.m.r32(esi.wrapping_add(0xB0)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DEDB2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5DEDB2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DED3C, 0x5DEDB2);
                { let v = self.m.r32(esi.wrapping_add(0xBC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DEDBD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5DEDBD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DED3C, 0x5DEDBD);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5DEDBF;
                continue;
            }
            0x5DEDBF => {
                eax = self.m.r32(esi.wrapping_add(0xC0));
                fl_a = eax; fl_b = ebp;
                if fl_a == fl_b { pc = 0x5DEE0D; continue; }
                pc = 0x5DEDC9;
                continue;
            }
            0x5DEDC9 => {
                fl_a = self.m.r32(eax); fl_b = ebp;
                if fl_a != fl_b { pc = 0x5DEE0D; continue; }
                pc = 0x5DEDCD;
                continue;
            }
            0x5DEDCD => {
                eax = self.m.r32(esi.wrapping_add(0xC4));
                fl_a = eax; fl_b = 0xFE;
                eax = eax.wrapping_sub(0xFE);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DEDDE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5DEDDE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DED3C, 0x5DEDDE);
                eax = self.m.r32(esi.wrapping_add(0xCC));
                edi = 0x80;
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DEDF1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5DEDF1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DED3C, 0x5DEDF1);
                eax = self.m.r32(esi.wrapping_add(0xD0));
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DEDFF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5DEDFF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DED3C, 0x5DEDFF);
                { let v = self.m.r32(esi.wrapping_add(0xC0)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DEE0A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5DEE0A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DED3C, 0x5DEE0A);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x5DEE0D;
                continue;
            }
            0x5DEE0D => {
                edi = esi.wrapping_add(0xD4);
                eax = self.m.r32(edi);
                fl_a = eax; fl_b = 0x6960C0;
                if fl_a == fl_b { pc = 0x5DEE33; continue; }
                pc = 0x5DEE1C;
                continue;
            }
            0x5DEE1C => {
                fl_a = self.m.r32(eax.wrapping_add(0xB4)); fl_b = ebp;
                if fl_a != fl_b { pc = 0x5DEE33; continue; }
                pc = 0x5DEE24;
                continue;
            }
            0x5DEE24 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DEE2A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5eadd9(&mut r) { self.gen_bt.push(0x5DEE2A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DED3C, 0x5DEE2A);
                { let v = self.m.r32(edi); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DEE31);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5DEE31); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DED3C, 0x5DEE31);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5DEE33;
                continue;
            }
            0x5DEE33 => {
                { let v = 6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi.wrapping_add(0x50);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5DEE39;
                continue;
            }
            0x5DEE39 => {
                fl_a = self.m.r32(edi.wrapping_sub(8)); fl_b = 0x696A68;
                if fl_a == fl_b { pc = 0x5DEE53; continue; }
                pc = 0x5DEE42;
                continue;
            }
            0x5DEE42 => {
                eax = self.m.r32(edi);
                fl_a = eax; fl_b = ebp;
                if fl_a == fl_b { pc = 0x5DEE53; continue; }
                pc = 0x5DEE48;
                continue;
            }
            0x5DEE48 => {
                fl_a = self.m.r32(eax); fl_b = ebp;
                if fl_a != fl_b { pc = 0x5DEE53; continue; }
                pc = 0x5DEE4C;
                continue;
            }
            0x5DEE4C => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DEE52);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5DEE52); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DED3C, 0x5DEE52);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5DEE53;
                continue;
            }
            0x5DEE53 => {
                fl_a = self.m.r32(edi.wrapping_sub(4)); fl_b = ebp;
                if fl_a == fl_b { pc = 0x5DEE6A; continue; }
                pc = 0x5DEE58;
                continue;
            }
            0x5DEE58 => {
                eax = self.m.r32(edi.wrapping_add(4));
                fl_a = eax; fl_b = ebp;
                if fl_a == fl_b { pc = 0x5DEE6A; continue; }
                pc = 0x5DEE5F;
                continue;
            }
            0x5DEE5F => {
                fl_a = self.m.r32(eax); fl_b = ebp;
                if fl_a != fl_b { pc = 0x5DEE6A; continue; }
                pc = 0x5DEE63;
                continue;
            }
            0x5DEE63 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DEE69);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5DEE69); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DED3C, 0x5DEE69);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5DEE6A;
                continue;
            }
            0x5DEE6A => {
                let addo = 0x10;
                edi = edi.wrapping_add(0x10);
                fl_a = edi; fl_b = addo;
                ebx = ebx.wrapping_sub(1);
                fl_a = ebx; fl_b = 0;
                if fl_a != 0 { pc = 0x5DEE39; continue; }
                pc = 0x5DEE70;
                continue;
            }
            0x5DEE70 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DEE76);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5DEE76); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DED3C, 0x5DEE76);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x5dee7c (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5dee7c(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5DEE7C, 0);
        let mut pc = 0x5DEE7Cu32;
        loop {
            match pc {
            0x5DEE7C => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(0x61A1F8);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DEE8D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DEE8D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DEE7C, 0x5DEE8D);
                eax = self.m.r32(esi.wrapping_add(0xB0));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DEE9A; continue; }
                pc = 0x5DEE97;
                continue;
            }
            0x5DEE97 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DEE9A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DEE9A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DEE7C, 0x5DEE9A);
                pc = 0x5DEE9A;
                continue;
            }
            0x5DEE9A => {
                eax = self.m.r32(esi.wrapping_add(0xB8));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DEEA7; continue; }
                pc = 0x5DEEA4;
                continue;
            }
            0x5DEEA4 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DEEA7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DEEA7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DEE7C, 0x5DEEA7);
                pc = 0x5DEEA7;
                continue;
            }
            0x5DEEA7 => {
                eax = self.m.r32(esi.wrapping_add(0xB4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DEEB4; continue; }
                pc = 0x5DEEB1;
                continue;
            }
            0x5DEEB1 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DEEB4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DEEB4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DEE7C, 0x5DEEB4);
                pc = 0x5DEEB4;
                continue;
            }
            0x5DEEB4 => {
                eax = self.m.r32(esi.wrapping_add(0xC0));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DEEC1; continue; }
                pc = 0x5DEEBE;
                continue;
            }
            0x5DEEBE => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DEEC1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DEEC1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DEE7C, 0x5DEEC1);
                pc = 0x5DEEC1;
                continue;
            }
            0x5DEEC1 => {
                { let v = 6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = esi.wrapping_add(0x50);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5DEEC7;
                continue;
            }
            0x5DEEC7 => {
                fl_a = self.m.r32(ebx.wrapping_sub(8)); fl_b = 0x696A68;
                if fl_a == fl_b { pc = 0x5DEED9; continue; }
                pc = 0x5DEED0;
                continue;
            }
            0x5DEED0 => {
                eax = self.m.r32(ebx);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DEED9; continue; }
                pc = 0x5DEED6;
                continue;
            }
            0x5DEED6 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DEED9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DEED9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DEE7C, 0x5DEED9);
                pc = 0x5DEED9;
                continue;
            }
            0x5DEED9 => {
                fl_a = self.m.r32(ebx.wrapping_sub(4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5DEEE9; continue; }
                pc = 0x5DEEDF;
                continue;
            }
            0x5DEEDF => {
                eax = self.m.r32(ebx.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DEEE9; continue; }
                pc = 0x5DEEE6;
                continue;
            }
            0x5DEEE6 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DEEE9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DEEE9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DEE7C, 0x5DEEE9);
                pc = 0x5DEEE9;
                continue;
            }
            0x5DEEE9 => {
                let addo = 0x10;
                ebx = ebx.wrapping_add(0x10);
                fl_a = ebx; fl_b = addo;
                ebp = ebp.wrapping_sub(1);
                fl_a = ebp; fl_b = 0;
                if fl_a != 0 { pc = 0x5DEEC7; continue; }
                pc = 0x5DEEEF;
                continue;
            }
            0x5DEEEF => {
                eax = self.m.r32(esi.wrapping_add(0xD4));
                let addo = 0xB4;
                eax = eax.wrapping_add(0xB4);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DEEFD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DEEFD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DEE7C, 0x5DEEFD);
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

    /// WA 0x5def02 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5def02(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5DEF02, 0);
        let mut pc = 0x5DEF02u32;
        loop {
            match pc {
            0x5DEF02 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(8));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5DEF8A; continue; }
                pc = 0x5DEF0B;
                continue;
            }
            0x5DEF0B => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(0x61A198);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DEF17);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DEF17); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DEF02, 0x5DEF17);
                eax = self.m.r32(esi.wrapping_add(0xB0));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DEF24; continue; }
                pc = 0x5DEF21;
                continue;
            }
            0x5DEF21 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DEF24);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DEF24); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DEF02, 0x5DEF24);
                pc = 0x5DEF24;
                continue;
            }
            0x5DEF24 => {
                eax = self.m.r32(esi.wrapping_add(0xB8));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DEF31; continue; }
                pc = 0x5DEF2E;
                continue;
            }
            0x5DEF2E => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DEF31);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DEF31); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DEF02, 0x5DEF31);
                pc = 0x5DEF31;
                continue;
            }
            0x5DEF31 => {
                eax = self.m.r32(esi.wrapping_add(0xB4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DEF3E; continue; }
                pc = 0x5DEF3B;
                continue;
            }
            0x5DEF3B => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DEF3E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DEF3E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DEF02, 0x5DEF3E);
                pc = 0x5DEF3E;
                continue;
            }
            0x5DEF3E => {
                eax = self.m.r32(esi.wrapping_add(0xC0));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DEF4B; continue; }
                pc = 0x5DEF48;
                continue;
            }
            0x5DEF48 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DEF4B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DEF4B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DEF02, 0x5DEF4B);
                pc = 0x5DEF4B;
                continue;
            }
            0x5DEF4B => {
                { let v = 6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = esi.wrapping_add(0x50);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5DEF51;
                continue;
            }
            0x5DEF51 => {
                fl_a = self.m.r32(ebx.wrapping_sub(8)); fl_b = 0x696A68;
                if fl_a == fl_b { pc = 0x5DEF63; continue; }
                pc = 0x5DEF5A;
                continue;
            }
            0x5DEF5A => {
                eax = self.m.r32(ebx);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DEF63; continue; }
                pc = 0x5DEF60;
                continue;
            }
            0x5DEF60 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DEF63);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DEF63); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DEF02, 0x5DEF63);
                pc = 0x5DEF63;
                continue;
            }
            0x5DEF63 => {
                fl_a = self.m.r32(ebx.wrapping_sub(4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5DEF73; continue; }
                pc = 0x5DEF69;
                continue;
            }
            0x5DEF69 => {
                eax = self.m.r32(ebx.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DEF73; continue; }
                pc = 0x5DEF70;
                continue;
            }
            0x5DEF70 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DEF73);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DEF73); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DEF02, 0x5DEF73);
                pc = 0x5DEF73;
                continue;
            }
            0x5DEF73 => {
                let addo = 0x10;
                ebx = ebx.wrapping_add(0x10);
                fl_a = ebx; fl_b = addo;
                ebp = ebp.wrapping_sub(1);
                fl_a = ebp; fl_b = 0;
                if fl_a != 0 { pc = 0x5DEF51; continue; }
                pc = 0x5DEF79;
                continue;
            }
            0x5DEF79 => {
                eax = self.m.r32(esi.wrapping_add(0xD4));
                let addo = 0xB4;
                eax = eax.wrapping_add(0xB4);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DEF87);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DEF87); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DEF02, 0x5DEF87);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5DEF8A;
                continue;
            }
            0x5DEF8A => {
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

    /// WA 0x5defb2 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5defb2(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5DEFB2, 0);
        let mut pc = 0x5DEFB2u32;
        loop {
            match pc {
            0x5DEFB2 => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x5DEFED; continue; }
                pc = 0x5DEFB6;
                continue;
            }
            0x5DEFB6 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DEFED; continue; }
                pc = 0x5DEFBA;
                continue;
            }
            0x5DEFBA => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(eax);
                fl_a = esi; fl_b = edi;
                if fl_a == fl_b { pc = 0x5DEFE9; continue; }
                pc = 0x5DEFC1;
                continue;
            }
            0x5DEFC1 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DEFC9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dee7c(&mut r) { self.gen_bt.push(0x5DEFC9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DEFB2, 0x5DEFC9);
                fl_a = esi & esi; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x5DEFE9; continue; }
                pc = 0x5DEFCE;
                continue;
            }
            0x5DEFCE => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DEFD4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5def02(&mut r) { self.gen_bt.push(0x5DEFD4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DEFB2, 0x5DEFD4);
                fl_a = self.m.r32(esi); fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a != fl_b { pc = 0x5DEFE9; continue; }
                pc = 0x5DEFDA;
                continue;
            }
            0x5DEFDA => {
                fl_a = esi; fl_b = 0x696A70;
                if fl_a == fl_b { pc = 0x5DEFE9; continue; }
                pc = 0x5DEFE2;
                continue;
            }
            0x5DEFE2 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DEFE8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ded3c(&mut r) { self.gen_bt.push(0x5DEFE8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DEFB2, 0x5DEFE8);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5DEFE9;
                continue;
            }
            0x5DEFE9 => {
                eax = edi;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5DEFED => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5deff0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5deff0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5DEFF0, 0);
        let mut pc = 0x5DEFF0u32;
        loop {
            match pc {
            0x5DEFF0 => {
                { let v = 0xC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x681710; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DEFFC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99ac(&mut r) { self.gen_bt.push(0x5DEFFC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DEFF0, 0x5DEFFC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DF001);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcd75(&mut r) { self.gen_bt.push(0x5DF001); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DEFF0, 0x5DF001);
                esi = eax;
                eax = self.m.r32(0x696A64);
                fl_a = self.m.r32(esi.wrapping_add(0x70)) & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DF02F; continue; }
                pc = 0x5DF00D;
                continue;
            }
            0x5DF00D => {
                fl_a = self.m.r32(esi.wrapping_add(0x6C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5DF02F; continue; }
                pc = 0x5DF013;
                continue;
            }
            0x5DF013 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DF018);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcd75(&mut r) { self.gen_bt.push(0x5DF018); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DEFF0, 0x5DF018);
                esi = self.m.r32(eax.wrapping_add(0x6C));
                pc = 0x5DF01B;
                continue;
            }
            0x5DF01B => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5DF027; continue; }
                pc = 0x5DF01F;
                continue;
            }
            0x5DF01F => {
                { let v = 0x20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DF026);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d22fd(&mut r) { self.gen_bt.push(0x5DF026); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DEFF0, 0x5DF026);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5DF027;
                continue;
            }
            0x5DF027 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DF02E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99f1(&mut r) { self.gen_bt.push(0x5DF02E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DEFF0, 0x5DF02E);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5DF02F => {
                { let v = 0xC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DF036);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db946(&mut r) { self.gen_bt.push(0x5DF036); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DEFF0, 0x5DF036);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                eax = esi.wrapping_add(0x6C);
                edi = self.m.r32(0x696B48);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DF049);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5defb2(&mut r) { self.gen_bt.push(0x5DF049); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DEFF0, 0x5DF049);
                self.m.w32(ebp.wrapping_sub(0x1C), (eax));
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFE));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DF058);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5df05a(&mut r) { self.gen_bt.push(0x5DF058); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DEFF0, 0x5DF058);
                pc = 0x5DF01B;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5df05a (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5df05a(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5DF05A, 0);
        let mut pc = 0x5DF05Au32;
        loop {
            match pc {
            0x5DF05A => {
                { let v = 0xC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DF061);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db86e(&mut r) { self.gen_bt.push(0x5DF061); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DF05A, 0x5DF061);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(ebp.wrapping_sub(0x1C));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5dfc9a (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5dfc9a(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5DFC9A, 0);
        let mut pc = 0x5DFC9Au32;
        loop {
            match pc {
            0x5DFC9A => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x14;
                esp = esp.wrapping_sub(0x14);
                eax = self.m.r32(0x696330);
                eax = eax ^ ebp;
                fl_a = eax; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(4), (eax));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(0x6B250C); fl_b = ebx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                if fl_a != fl_b { pc = 0x5DFCF1; continue; }
                pc = 0x5DFCB9;
                continue;
            }
            0x5DFCB9 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x61F55C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x100; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A268);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DFCD0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DFCD0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DFC9A, 0x5DFCD0);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DFCDC; continue; }
                pc = 0x5DFCD4;
                continue;
            }
            0x5DFCD4 => {
                self.m.w32(0x6B250C, (edi));
                pc = 0x5DFCF1;
                continue;
            }
            0x5DFCDC => {
                let tgt = self.m.r32(0x61A3DC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DFCE2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DFCE2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DFC9A, 0x5DFCE2);
                fl_a = eax; fl_b = 0x78;
                if fl_a != fl_b { pc = 0x5DFCF1; continue; }
                pc = 0x5DFCE7;
                continue;
            }
            0x5DFCE7 => {
                self.m.w32(0x6B250C, (2));
                pc = 0x5DFCF1;
                continue;
            }
            0x5DFCF1 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x14)); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5DFD18; continue; }
                pc = 0x5DFCF6;
                continue;
            }
            0x5DFCF6 => {
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                eax = self.m.r32(ebp.wrapping_add(0x10));
                pc = 0x5DFCFC;
                continue;
            }
            0x5DFCFC => {
                ecx = ecx.wrapping_sub(1);
                fl_a = ecx; fl_b = 0;
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5DFD09; continue; }
                pc = 0x5DFD01;
                continue;
            }
            0x5DFD01 => {
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                fl_a = ecx; fl_b = ebx;
                if fl_a != fl_b { pc = 0x5DFCFC; continue; }
                pc = 0x5DFD06;
                continue;
            }
            0x5DFD06 => {
                ecx = ecx | 0xFFFFFFFF;
                fl_a = ecx; fl_b = 0;
                pc = 0x5DFD09;
                continue;
            }
            0x5DFD09 => {
                eax = self.m.r32(ebp.wrapping_add(0x14));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = self.m.r32(ebp.wrapping_add(0x14));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5DFD15; continue; }
                pc = 0x5DFD14;
                continue;
            }
            0x5DFD14 => {
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x5DFD15;
                continue;
            }
            0x5DFD15 => {
                self.m.w32(ebp.wrapping_add(0x14), (eax));
                pc = 0x5DFD18;
                continue;
            }
            0x5DFD18 => {
                eax = self.m.r32(0x6B250C);
                fl_a = eax; fl_b = 2;
                if fl_a == fl_b { pc = 0x5DFED1; continue; }
                pc = 0x5DFD26;
                continue;
            }
            0x5DFD26 => {
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5DFED1; continue; }
                pc = 0x5DFD2E;
                continue;
            }
            0x5DFD2E => {
                fl_a = eax; fl_b = 1;
                if fl_a != fl_b { pc = 0x5DFF02; continue; }
                pc = 0x5DFD37;
                continue;
            }
            0x5DFD37 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x20)); fl_b = ebx;
                self.m.w32(ebp.wrapping_sub(8), (ebx));
                if fl_a != fl_b { pc = 0x5DFD47; continue; }
                pc = 0x5DFD3F;
                continue;
            }
            0x5DFD3F => {
                eax = self.m.r32(esi);
                eax = self.m.r32(eax.wrapping_add(4));
                self.m.w32(ebp.wrapping_add(0x20), (eax));
                pc = 0x5DFD47;
                continue;
            }
            0x5DFD47 => {
                esi = self.m.r32(0x61A3CC);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(0x24)); fl_b = ebx;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = eax.wrapping_mul(8).wrapping_add(1);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DFD6A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DFD6A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DFC9A, 0x5DFD6A);
                edi = eax;
                fl_a = edi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5DFF02; continue; }
                pc = 0x5DFD74;
                continue;
            }
            0x5DFD74 => {
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5DFDB9; continue; }
                pc = 0x5DFD76;
                continue;
            }
            0x5DFD76 => {
                { let v = 0xFFFFFFE0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 0;
                fl_a = 0; fl_b = 0;
                eax = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let n = ((edx as u64) << 32) | eax as u64; let d = edi as u64; if d == 0 { return Err(Gap::Insn(0x5DFD7B)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = eax; fl_b = 2;
                if fl_a < fl_b { pc = 0x5DFDB9; continue; }
                pc = 0x5DFD82;
                continue;
            }
            0x5DFD82 => {
                eax = edi.wrapping_add(edi.wrapping_mul(1)).wrapping_add(8);
                fl_a = eax; fl_b = 0x400;
                if fl_a > fl_b { pc = 0x5DFDA0; continue; }
                pc = 0x5DFD8D;
                continue;
            }
            0x5DFD8D => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DFD92);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9900(&mut r) { self.gen_bt.push(0x5DFD92); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DFC9A, 0x5DFD92);
                eax = esp;
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5DFDB4; continue; }
                pc = 0x5DFD98;
                continue;
            }
            0x5DFD98 => {
                self.m.w32(eax, (0xCCCC));
                pc = 0x5DFDB1;
                continue;
            }
            0x5DFDA0 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DFDA6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0f65(&mut r) { self.gen_bt.push(0x5DFDA6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DFC9A, 0x5DFDA6);
                fl_a = eax; fl_b = ebx;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == fl_b { pc = 0x5DFDB4; continue; }
                pc = 0x5DFDAB;
                continue;
            }
            0x5DFDAB => {
                self.m.w32(eax, (0xDDDD));
                pc = 0x5DFDB1;
                continue;
            }
            0x5DFDB1 => {
                let addo = 8;
                eax = eax.wrapping_add(8);
                fl_a = eax; fl_b = addo;
                pc = 0x5DFDB4;
                continue;
            }
            0x5DFDB4 => {
                self.m.w32(ebp.wrapping_sub(0xC), (eax));
                pc = 0x5DFDBC;
                continue;
            }
            0x5DFDB9 => {
                self.m.w32(ebp.wrapping_sub(0xC), (ebx));
                pc = 0x5DFDBC;
                continue;
            }
            0x5DFDBC => {
                fl_a = self.m.r32(ebp.wrapping_sub(0xC)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x5DFF02; continue; }
                pc = 0x5DFDC5;
                continue;
            }
            0x5DFDC5 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DFDD6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DFDD6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DFC9A, 0x5DFDD6);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DFEC0; continue; }
                pc = 0x5DFDDE;
                continue;
            }
            0x5DFDDE => {
                esi = self.m.r32(0x61A268);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DFDF2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DFDF2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DFC9A, 0x5DFDF2);
                ecx = eax;
                fl_a = ecx; fl_b = ebx;
                self.m.w32(ebp.wrapping_sub(8), (ecx));
                if fl_a == fl_b { pc = 0x5DFEC0; continue; }
                pc = 0x5DFDFF;
                continue;
            }
            0x5DFDFF => {
                fl_a = (((self.m.r16(ebp.wrapping_add(0xC)) as u32) & 0x400) & 0xFFFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5DFE30; continue; }
                pc = 0x5DFE07;
                continue;
            }
            0x5DFE07 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x1C)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x5DFEC0; continue; }
                pc = 0x5DFE10;
                continue;
            }
            0x5DFE10 => {
                fl_a = ecx; fl_b = self.m.r32(ebp.wrapping_add(0x1C));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5DFEC0; continue; }
                pc = 0x5DFE19;
                continue;
            }
            0x5DFE19 => {
                { let v = self.m.r32(ebp.wrapping_add(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DFE2B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DFE2B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DFC9A, 0x5DFE2B);
                pc = 0x5DFEC0;
                continue;
            }
            0x5DFE30 => {
                fl_a = ecx; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5DFE79; continue; }
                pc = 0x5DFE34;
                continue;
            }
            0x5DFE34 => {
                { let v = 0xFFFFFFE0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 0;
                fl_a = 0; fl_b = 0;
                eax = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let n = ((edx as u64) << 32) | eax as u64; let d = ecx as u64; if d == 0 { return Err(Gap::Insn(0x5DFE39)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = eax; fl_b = 2;
                if fl_a < fl_b { pc = 0x5DFE79; continue; }
                pc = 0x5DFE40;
                continue;
            }
            0x5DFE40 => {
                eax = ecx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(8);
                fl_a = eax; fl_b = 0x400;
                if fl_a > fl_b { pc = 0x5DFE61; continue; }
                pc = 0x5DFE4B;
                continue;
            }
            0x5DFE4B => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DFE50);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9900(&mut r) { self.gen_bt.push(0x5DFE50); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DFC9A, 0x5DFE50);
                esi = esp;
                fl_a = esi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5DFEC0; continue; }
                pc = 0x5DFE56;
                continue;
            }
            0x5DFE56 => {
                self.m.w32(esi, (0xCCCC));
                let addo = 8;
                esi = esi.wrapping_add(8);
                fl_a = esi; fl_b = addo;
                pc = 0x5DFE7B;
                continue;
            }
            0x5DFE61 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DFE67);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0f65(&mut r) { self.gen_bt.push(0x5DFE67); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DFC9A, 0x5DFE67);
                fl_a = eax; fl_b = ebx;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == fl_b { pc = 0x5DFE75; continue; }
                pc = 0x5DFE6C;
                continue;
            }
            0x5DFE6C => {
                self.m.w32(eax, (0xDDDD));
                let addo = 8;
                eax = eax.wrapping_add(8);
                fl_a = eax; fl_b = addo;
                pc = 0x5DFE75;
                continue;
            }
            0x5DFE75 => {
                esi = eax;
                pc = 0x5DFE7B;
                continue;
            }
            0x5DFE79 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DFE7B;
                continue;
            }
            0x5DFE7B => {
                fl_a = esi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5DFEC0; continue; }
                pc = 0x5DFE7F;
                continue;
            }
            0x5DFE7F => {
                { let v = self.m.r32(ebp.wrapping_sub(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A268);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DFE93);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DFE93); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DFC9A, 0x5DFE93);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5DFEB9; continue; }
                pc = 0x5DFE97;
                continue;
            }
            0x5DFE97 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x1C)); fl_b = ebx;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x5DFEA2; continue; }
                pc = 0x5DFE9E;
                continue;
            }
            0x5DFE9E => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5DFEA8;
                continue;
            }
            0x5DFEA2 => {
                { let v = self.m.r32(ebp.wrapping_add(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5DFEA8;
                continue;
            }
            0x5DFEA8 => {
                { let v = self.m.r32(ebp.wrapping_sub(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A3D8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DFEB6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DFEB6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DFC9A, 0x5DFEB6);
                self.m.w32(ebp.wrapping_sub(8), (eax));
                pc = 0x5DFEB9;
                continue;
            }
            0x5DFEB9 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DFEBF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d5a8a(&mut r) { self.gen_bt.push(0x5DFEBF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DFC9A, 0x5DFEBF);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5DFEC0;
                continue;
            }
            0x5DFEC0 => {
                { let v = self.m.r32(ebp.wrapping_sub(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DFEC8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d5a8a(&mut r) { self.gen_bt.push(0x5DFEC8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DFC9A, 0x5DFEC8);
                eax = self.m.r32(ebp.wrapping_sub(8));
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5E002A;
                continue;
            }
            0x5DFED1 => {
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = ebx;
                self.m.w32(ebp.wrapping_sub(0xC), (ebx));
                self.m.w32(ebp.wrapping_sub(0x10), (ebx));
                if fl_a != fl_b { pc = 0x5DFEE4; continue; }
                pc = 0x5DFEDC;
                continue;
            }
            0x5DFEDC => {
                eax = self.m.r32(esi);
                eax = self.m.r32(eax.wrapping_add(0x14));
                self.m.w32(ebp.wrapping_add(8), (eax));
                pc = 0x5DFEE4;
                continue;
            }
            0x5DFEE4 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x20)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5DFEF1; continue; }
                pc = 0x5DFEE9;
                continue;
            }
            0x5DFEE9 => {
                eax = self.m.r32(esi);
                eax = self.m.r32(eax.wrapping_add(4));
                self.m.w32(ebp.wrapping_add(0x20), (eax));
                pc = 0x5DFEF1;
                continue;
            }
            0x5DFEF1 => {
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DFEF9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ec070(&mut r) { self.gen_bt.push(0x5DFEF9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DFC9A, 0x5DFEF9);
                fl_a = eax; fl_b = 0xFFFFFFFF;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp.wrapping_sub(0x14), (eax));
                if fl_a != fl_b { pc = 0x5DFF09; continue; }
                pc = 0x5DFF02;
                continue;
            }
            0x5DFF02 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5E002A;
                continue;
            }
            0x5DFF09 => {
                fl_a = eax; fl_b = self.m.r32(ebp.wrapping_add(0x20));
                if fl_a == fl_b { pc = 0x5DFFED; continue; }
                pc = 0x5DFF12;
                continue;
            }
            0x5DFF12 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_add(0x14);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DFF24);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ec0b7(&mut r) { self.gen_bt.push(0x5DFF24); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DFC9A, 0x5DFF24);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = ebx;
                self.m.w32(ebp.wrapping_sub(0xC), (eax));
                if fl_a == fl_b { pc = 0x5DFF02; continue; }
                pc = 0x5DFF2E;
                continue;
            }
            0x5DFF2E => {
                esi = self.m.r32(0x61A264);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DFF42);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DFF42); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DFC9A, 0x5DFF42);
                fl_a = eax; fl_b = ebx;
                self.m.w32(ebp.wrapping_sub(8), (eax));
                if fl_a != fl_b { pc = 0x5DFF50; continue; }
                pc = 0x5DFF49;
                continue;
            }
            0x5DFF49 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5E0007;
                continue;
            }
            0x5DFF50 => {
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5DFF8F; continue; }
                pc = 0x5DFF52;
                continue;
            }
            0x5DFF52 => {
                fl_a = eax; fl_b = 0xFFFFFFE0;
                if fl_a > fl_b { pc = 0x5DFF8F; continue; }
                pc = 0x5DFF57;
                continue;
            }
            0x5DFF57 => {
                let addo = 8;
                eax = eax.wrapping_add(8);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x400;
                if fl_a > fl_b { pc = 0x5DFF77; continue; }
                pc = 0x5DFF61;
                continue;
            }
            0x5DFF61 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DFF66);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9900(&mut r) { self.gen_bt.push(0x5DFF66); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DFC9A, 0x5DFF66);
                edi = esp;
                fl_a = edi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5DFF49; continue; }
                pc = 0x5DFF6C;
                continue;
            }
            0x5DFF6C => {
                self.m.w32(edi, (0xCCCC));
                let addo = 8;
                edi = edi.wrapping_add(8);
                fl_a = edi; fl_b = addo;
                pc = 0x5DFF91;
                continue;
            }
            0x5DFF77 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DFF7D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0f65(&mut r) { self.gen_bt.push(0x5DFF7D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DFC9A, 0x5DFF7D);
                fl_a = eax; fl_b = ebx;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == fl_b { pc = 0x5DFF8B; continue; }
                pc = 0x5DFF82;
                continue;
            }
            0x5DFF82 => {
                self.m.w32(eax, (0xDDDD));
                let addo = 8;
                eax = eax.wrapping_add(8);
                fl_a = eax; fl_b = addo;
                pc = 0x5DFF8B;
                continue;
            }
            0x5DFF8B => {
                edi = eax;
                pc = 0x5DFF91;
                continue;
            }
            0x5DFF8F => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DFF91;
                continue;
            }
            0x5DFF91 => {
                fl_a = edi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5DFF49; continue; }
                pc = 0x5DFF95;
                continue;
            }
            0x5DFF95 => {
                { let v = self.m.r32(ebp.wrapping_sub(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DFF9F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5DFF9F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DFC9A, 0x5DFF9F);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = self.m.r32(ebp.wrapping_sub(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DFFB4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5DFFB4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DFC9A, 0x5DFFB4);
                fl_a = eax; fl_b = ebx;
                self.m.w32(ebp.wrapping_sub(8), (eax));
                if fl_a != fl_b { pc = 0x5DFFBF; continue; }
                pc = 0x5DFFBB;
                continue;
            }
            0x5DFFBB => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5DFFE4;
                continue;
            }
            0x5DFFBF => {
                { let v = self.m.r32(ebp.wrapping_add(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(8);
                { let v = self.m.r32(ebp.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DFFD5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ec0b7(&mut r) { self.gen_bt.push(0x5DFFD5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DFC9A, 0x5DFFD5);
                esi = eax;
                self.m.w32(ebp.wrapping_sub(0x10), (esi));
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                fl_a = 0; fl_b = esi;
                esi = 0u32.wrapping_sub(esi);
                esi = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                esi = esi & self.m.r32(ebp.wrapping_sub(8));
                fl_a = esi; fl_b = 0;
                pc = 0x5DFFE4;
                continue;
            }
            0x5DFFE4 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5DFFEA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d5a8a(&mut r) { self.gen_bt.push(0x5DFFEA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DFC9A, 0x5DFFEA);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5E0007;
                continue;
            }
            0x5DFFED => {
                { let v = self.m.r32(ebp.wrapping_add(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A264);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0005);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E0005); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DFC9A, 0x5E0005);
                esi = eax;
                pc = 0x5E0007;
                continue;
            }
            0x5E0007 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0xC)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x5E0015; continue; }
                pc = 0x5E000C;
                continue;
            }
            0x5E000C => {
                { let v = self.m.r32(ebp.wrapping_sub(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0014);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5E0014); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DFC9A, 0x5E0014);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5E0015;
                continue;
            }
            0x5E0015 => {
                eax = self.m.r32(ebp.wrapping_sub(0x10));
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5E0028; continue; }
                pc = 0x5E001C;
                continue;
            }
            0x5E001C => {
                fl_a = self.m.r32(ebp.wrapping_add(0x18)); fl_b = eax;
                if fl_a == fl_b { pc = 0x5E0028; continue; }
                pc = 0x5E0021;
                continue;
            }
            0x5E0021 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0027);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5E0027); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DFC9A, 0x5E0027);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5E0028;
                continue;
            }
            0x5E0028 => {
                eax = esi;
                pc = 0x5E002A;
                continue;
            }
            0x5E002A => {
                esp = ebp.wrapping_sub(0x20);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(ebp.wrapping_sub(4));
                ecx = ecx ^ ebp;
                fl_a = ecx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E003A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d956b(&mut r) { self.gen_bt.push(0x5E003A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5DFC9A, 0x5E003A);
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5dc530: the hand-written shim `sh_memmove`, below the caller's stack (it may enter
    /// transliterated code again)
    pub(in crate::wa) fn f_5dc530(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let sp_save = self.gen_sp;
        self.gen_sp = r.esp;
        let res = self.sh_memmove(r);
        self.gen_sp = sp_save;
        res
    }

    /// WA 0x5dccfe: the hand-written shim `sh_getptd_noexit`, below the caller's stack (it may enter
    /// transliterated code again)
    pub(in crate::wa) fn f_5dccfe(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let sp_save = self.gen_sp;
        self.gen_sp = r.esp;
        let res = self.sh_getptd_noexit(r);
        self.gen_sp = sp_save;
        res
    }

}
